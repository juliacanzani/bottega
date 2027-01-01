"""Build the local PNG deck, JSONL review queues and offline gallery."""

import argparse
import json
import math
import re
import shutil
from pathlib import Path

from cards import SCOPE, analogues, clock, comparison, medium, photo_sheet
from reference import (
    DEFAULT_OUT,
    HERE,
    SLOTS,
    case_path,
    events,
    metadata,
    rows,
    sources,
    write_csv,
)
from scores import revision

PROMPT = (
    "Inspect the four frames in order. Locate what changed between Before and After. "
    "Check whether it persists in Check, and whether shadows, earlier marks or camera motion "
    "could account for it. Describe the start, end, edges, gaps, surviving paint and any "
    "uncertainty. Do not infer force, volume, a chemical process or real time from the footage."
)
COMPARE = (
    "For each row compare Before and After. Which visible features agree with the reference? "
    "Which differ? Cite the part of the mark that supports each conclusion. Distinguish "
    "differences of path, tool, support and lighting from evidence about paint transfer. "
    "Treat the change map as a display aid. Each row has its own scale."
)


def source_link(source, seconds):
    if "youtube.com/watch?" in source["url"]:
        return source["url"] + f"&t={math.floor(seconds)}s"
    return source["url"]


def jsonl(path, records):
    with path.open("w", encoding="utf-8") as fp:
        for row in records:
            print(json.dumps(row, ensure_ascii=False, allow_nan=False), file=fp)


def local_findings(out):
    """Keep the offline note self-contained. Code references stay in the source tree."""
    report = (HERE / "README.md").read_text(encoding="utf-8")

    def relink(match):
        label, target = match.groups()
        if target.startswith("https://"):
            return match[0]
        if target == "summary.csv":
            target = "metrics/summary.csv"
        elif target in ("METHODS.md", "readings.csv", "sources.csv", "events.csv"):
            pass
        else:
            return label + " (`" + target.removeprefix("../../") + "`)"
        return f"[{label}]({target})"

    report = re.sub(r"\[([^\]]+)\]\(([^)]+)\)", relink, report)
    # Local figure links are only valid in a generated gallery.
    report = re.sub(
        r"`(index\.html|(?:evidence|comparisons|cards)/[\w-]+\.png)`",
        r"[\1](\1)",
        report,
    )
    (out / "FINDINGS.md").write_text(report, encoding="utf-8")
    shutil.copyfile(HERE / "METHODS.md", out / "METHODS.md")


def build(out, photos_only=False):
    catalog = sources()
    for folder in ["cards", "comparisons"]:
        (out / folder).mkdir(parents=True, exist_ok=True)
    stability = {r["id"]: r for r in rows(out / "metrics" / "stability.csv")}
    readings = {r["id"]: r for r in rows(HERE / "readings.csv")}
    records, review, comparisons, clips = [], [], [], []
    for row in events():
        key = row["id"]
        src = catalog[row["source"]]
        photo_sheet(out, row, src)
        options = [] if photos_only else analogues(out, row)
        card = f"cards/{key}.png"
        target = f"comparisons/{key}.png" if options else None
        if options:
            comparison(out, row, src, options)
            comparisons.append({"id": key, "images": [card, target], "question": COMPARE})
        review.append({"id": key, "images": [card], "question": PROMPT})
        source = source_link(src, row["before_s"])
        contact = source_link(src, row["contact_s"])
        clips.append(
            {
                "id": key,
                "medium": medium(row, src),
                "gesture": row["gesture"],
                "measurement": row["measurement"],
                "scope": row["scope"],
                "creator": src["creator"],
                "start": clock(row["before_s"]),
                "contact": clock(row["contact_s"]),
                "after": clock(row["after_s"]),
                "end": clock(row["check_s"]),
                "start_url": source,
                "contact_url": contact,
                "after_url": source_link(src, row["after_s"]),
                "card": card,
            }
        )
        sims = []
        for version, name, role in options:
            folder = case_path(out, version, name)
            meta = metadata(folder)
            score = out / "scores" / revision(version) / f"{folder.name}.svg"
            if not score.is_file():
                raise FileNotFoundError(score)
            sims.append(
                {
                    "role": role,
                    "variant": version,
                    "score": score.relative_to(out).as_posix(),
                    "tool": meta["tool"],
                    "seed": meta["seed"],
                    "cell_um": round(meta["cell_m"] * 1e6),
                    "load_ul": round(meta["loaded_m3"] * 1e9, 5),
                    "folder": folder.relative_to(out).as_posix(),
                }
            )
        qa = stability[key]
        ratio = float(qa["check_p995"]) / max(1, float(qa["change_p995"]))
        records.append(
            dict(
                **row,
                medium=medium(row, src),
                scope_name=SCOPE[row["scope"]],
                artist=src["creator"],
                title=src["title"],
                source_url=src["url"],
                start_url=source,
                contact_url=contact,
                contact_time=clock(row["contact_s"]),
                frames={s: f"pairs/{key}/{s}.png" for s in SLOTS},
                card=card,
                comparison=target,
                reading=readings[key] if target else None,
                simulations=sims,
                check_ratio=round(ratio, 3),
                inspect_motion=ratio >= 0.4,
            )
        )
    jsonl(out / "dataset.jsonl", records)
    jsonl(out / "observe.jsonl", review)
    jsonl(out / "compare.jsonl", comparisons)
    write_csv(out / "clips.csv", clips)
    for filename in ("sources.csv", "channels.csv", "events.csv", "readings.csv"):
        shutil.copyfile(HERE / filename, out / filename)
    data = json.dumps(records, ensure_ascii=False, allow_nan=False).replace("<", r"\u003c")
    template = (HERE / "gallery.html").read_text(encoding="utf-8")
    direct = "".join(
        f'<a href="evidence/{file}.png">{label}</a>'
        for file, label in [
            ("press", "Tips"),
            ("tracks", "Tracks"),
            ("transfer", "Transfer"),
            ("release", "Release"),
            ("details", "Fine lines"),
            ("arc", "Ridges"),
            ("gaps", "Gaps"),
            ("history", "Brush history"),
            ("skim", "Skimming"),
        ]
        if (out / "evidence" / f"{file}.png").exists()
    )
    full = (
        not photos_only
        and (out / "evidence" / "history.png").exists()
        and (out / "metrics" / "summary.csv").exists()
    )
    if full:
        local_findings(out)
    template = template.replace("__REPORT__", '<a href="FINDINGS.md">Findings</a>' if full else "")
    template = template.replace("__PLATES__", direct)
    (out / "index.html").write_text(template.replace("__EVENTS__", data), encoding="utf-8")
    viewing = (HERE / "VIEWING.md.in").read_text(encoding="utf-8")
    if full:
        viewing += "\nSee the [findings](FINDINGS.md) for the priorities and [methods](METHODS.md) for measurement details. Code paths refer to the Bottega repository.\n"
    if photos_only:
        viewing = viewing.split("2. Give it the same card")[0].replace(
            "Click **Compare** for the same region beside approximate engine gestures. ", ""
        )
        viewing += "\nThis build contains the four-frame deck only. [Clip times](clips.csv) and [notes](dataset.jsonl) accompany it.\n"
    (out / "README.md").write_text(viewing, encoding="utf-8")
    print(f"{len(records)} photo cards, {len(comparisons)} comparison sheets in {out}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out", nargs="?", type=Path, default=DEFAULT_OUT)
    parser.add_argument("--photos-only", action="store_true", help="Omit score comparisons")
    args = parser.parse_args()
    build(args.out, args.photos_only)
