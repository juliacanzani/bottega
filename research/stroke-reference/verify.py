"""Audit the local gallery and measurements. Optionally package the image-only portion."""

import argparse
import json
import re
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile

from PIL import Image
from reference import DEFAULT_OUT, HERE, SLOTS, events, rows, sources


def jsonl(path):
    return [json.loads(line) for line in path.read_text(encoding="utf-8").splitlines()]


def require(test, message):
    if not test:
        raise ValueError(message)


def check_images(out, records):
    """Every displayed file must decode and every score link must be usable."""
    for record in records:
        key = record["id"]
        for image in [record["card"], record["comparison"], *record["frames"].values()]:
            if image is None:
                continue
            with Image.open(out / image) as src:
                src.load()
                require(src.format == "PNG", image)
                if image.startswith("pairs/"):
                    require(src.size == (record["w"], record["h"]), image)
                else:
                    require(src.width == 1280, image)
        require(
            len({(out / p).read_bytes() for p in record["frames"].values()}) >= 3,
            f"Insufficient distinct frames for {key}",
        )
        for sim in record["simulations"]:
            require((out / sim["score"]).is_file(), sim["score"])
            for f in ("before.png", "after.png", "before-diffuse.png", "after-diffuse.png", "sample.json"):
                require((out / sim["folder"] / f).is_file(), sim["folder"])


def verify(out):
    catalog = sources()
    records = jsonl(out / "dataset.jsonl")
    gallery = (out / "index.html").read_text(encoding="utf-8")
    data = re.search(r'<script id="records" type="application/json">(.*?)</script>', gallery, re.DOTALL)
    require(data and json.loads(data[1]) == records, "Gallery index differs from dataset")
    for href in re.findall(r'href="([^"]+)"', gallery):
        require((out / href).is_file(), f"Broken gallery link {href}")
    ids = [r["id"] for r in records]
    require(len(ids) == len(set(ids)), "Duplicate record")
    require(ids == [r["id"] for r in events()], "Stale or missing records")
    for name in ("events.csv", "channels.csv", "sources.csv", "readings.csv"):
        require((HERE / name).read_bytes() == (out / name).read_bytes(), f"Stale {name}")
    for source in [rows(out / "clips.csv"), jsonl(out / "observe.jsonl")]:
        require([r["id"] for r in source] == ids, "Index order or coverage mismatch")
    pairs = [r["id"] for r in records if r["comparison"]]
    require([r["id"] for r in jsonl(out / "compare.jsonl")] == pairs, "Comparison queue incomplete")
    readings = {r["id"]: r for r in rows(out / "readings.csv")}
    for record in records:
        require(record["source"] in catalog, record["id"])
        want = readings.get(record["id"]) if record["comparison"] else None
        require(record["reading"] == want, f"Comparison notes differ for {record['id']}")
        for slot in SLOTS:
            require(record["frames"][slot] == f"pairs/{record['id']}/{slot}.png", record["id"])
        if record["comparison"]:
            require(record["domain"] == "oil" and record["scope"] == "single", record["id"])
    for doc in out.glob("*.md"):
        for target in re.findall(r"\]\(([^)]+)\)", doc.read_text(encoding="utf-8")):
            if target.startswith("https://"):
                continue
            require((out / target).exists(), f"Broken reference in {doc.name}: {target}")
    for queue, fields in (("observe", ["card"]), ("compare", ["card", "comparison"])):
        lookup = {r["id"]: r for r in records}
        for prompt in jsonl(out / f"{queue}.jsonl"):
            record = lookup[prompt["id"]]
            require(prompt["images"] == [record[f] for f in fields], f"Mismatched deck {queue}")
    check_images(out, records)
    print(f"Validated {len(ids)} observations, {4 * len(ids)} source crops and {len(pairs)} comparisons")
    return records


def check_study(out):
    """Verify the pinned benchmark and experimental controls in the full local study."""
    import math
    from tempfile import TemporaryDirectory

    from reference import case_path
    from scores import (
        CELLS_UM,
        ENGINES,
        LABELS,
        SEEDS,
        included,
        probes,
        revision,
        write_scores,
    )
    from summarize import DISTANCES, release_example

    by_key = {
        (r["version"], r["id"], int(r["seed"]), int(r["cell_um"])): r
        for r in rows(out / "metrics" / "engine.csv")
    }
    expected = set()
    for version in LABELS:
        base = revision(version)
        for name, s, c, _ in probes(base != "040", base == "051"):
            if included(version, name):
                expected.add((version, name, s, c))
    require(expected == set(by_key), "Incomplete or stale engine measurements")
    with TemporaryDirectory() as tmp:
        for base in ENGINES:
            target = Path(tmp) / base
            write_scores(target, base != "040", base == "051")
            for f in target.glob("*.svg"):
                require(
                    f.read_bytes() == (out / "scores" / base / f.name).read_bytes(), f"Stale input {f.name}"
                )

    def identical(a, b, fields):
        for field in fields:
            require(
                (a / field).read_bytes() == (b / field).read_bytes(),
                f"Control mismatch: {a.name} vs {b.name} / {field}",
            )

    start = ("before.png", "before-diffuse.png", "before.f32le")
    finish = ("after.png", "after-diffuse.png", "after.f32le")
    for (version, name, seed, cell), record in by_key.items():
        base = revision(version)
        here = case_path(out, version, name, seed, cell)
        original = case_path(out, base, name, seed, cell)
        if version in ENGINES and name in DISTANCES:
            travel = DISTANCES[name] or (12 if base == "040" else 3)
            expected_ul = -180 * math.expm1(-travel / 150)
            require(
                abs(float(record["net_ul"]) - expected_ul) < 1e-6, f"Unexpected baseline volume in {here}"
            )
        if version.startswith(("gaps", "tip", "budget", "skim")):
            identical(here, original, start)
        if version.startswith(("gaps", "tip", "skim")):
            original_amount = float(by_key[base, name, seed, cell]["net_ul"])
            require(abs(float(record["net_ul"]) - original_amount) < 1e-6, f"Release changed: {here}")
        if version.startswith("gaps") and name in ("toned-48", "strand-48"):
            identical(here, original, finish)
        if version.startswith("wet"):
            require(abs(float(record["balance_error_ul"])) < 1e-6, f"Transfer imbalance in {here}")
        if version.startswith("budget"):
            if name == "dab" or name.startswith("pressure-"):
                identical(here, original, finish)
            if name in DISTANCES:
                trial = release_example(DISTANCES[name], 12 if base == "040" else 3)
                require(abs(float(record["net_ul"]) - trial) < 1e-6, f"Unexpected volume in {here}")
        if version == "041" and name == "round-stamp":
            identical(here, case_path(out, "040", "stamp-240", seed, cell), start + finish)

    controls = rows(out / "metrics" / "crossing.csv")
    require(len(controls) == 6 * len(SEEDS) * len(CELLS_UM), "Crossing controls missing")
    for row in controls:
        if row["version"] in ENGINES:
            for field in (
                "empty_downstream_max",
                "loaded_downstream_max",
                "delayed_max",
                "delayed_film_changed",
            ):
                require(int(row[field]) == 0, field)
            require(int(row["positive_downstream_max"]) > 0, "No signal when preloaded")
        if row["version"] == "051":
            for state in ("loaded", "empty"):
                require(int(row[f"{state}_same_brush_max"]) > 0, "Numbered brush history missing")
                for condition in ("fresh_brush", "same_history"):
                    require(int(row[f"{state}_{condition}_max"]) == 0, "Unexpected color carry")
    print(
        f"Checked {len(by_key)} renders, {len(controls)} crossing tests, score bytes and controlled changes"
    )


def pack(out, path, records):
    """Explicit inclusion list. Never include scratch captures, source video or thickness dumps."""
    files = {
        out / f
        for f in (
            "index.html",
            "README.md",
            "dataset.jsonl",
            "observe.jsonl",
            "compare.jsonl",
            "events.csv",
            "clips.csv",
            "sources.csv",
            "channels.csv",
            "readings.csv",
        )
    }
    for document in ("FINDINGS.md", "METHODS.md"):
        if (out / document).is_file():
            files.add(out / document)
    for row in records:
        files.update(out / image for image in row["frames"].values())
        files.add(out / row["card"])
        if row["comparison"]:
            files.add(out / row["comparison"])
        for sim in row["simulations"]:
            files.add(out / sim["score"])
            folder = out / sim["folder"]
            files.update(
                folder / f
                for f in (
                    "before.png",
                    "after.png",
                    "before-diffuse.png",
                    "after-diffuse.png",
                    "sample.json",
                )
            )
    files.update((out / "scores").glob("*/*.svg"))
    files.update((out / "metrics").glob("*.csv"))
    files.update((out / "evidence").glob("*.png"))
    with ZipFile(path, "w", compression=ZIP_DEFLATED, compresslevel=4) as archive:
        for file in sorted(files):
            archive.write(file, "stroke-reference/" + file.relative_to(out).as_posix())
    with ZipFile(path) as archive:
        require(archive.testzip() is None, "Damaged archive")
        require(len(archive.namelist()) == len(files), "Incomplete archive")
    print(f"Checked {len(files)} files in {path} ({path.stat().st_size / 2**20:.1f} MiB)")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out", nargs="?", type=Path, default=DEFAULT_OUT)
    parser.add_argument("--zip", type=Path, help="Also write a compact, local review bundle")
    parser.add_argument("--full", action="store_true", help="Check pinned simulations and controls")
    args = parser.parse_args()
    observations = verify(args.out)
    if args.full:
        check_study(args.out)
    if args.zip:
        pack(args.out, args.zip, observations)
