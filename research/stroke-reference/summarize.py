"""Create a small, portable table of the measurements used in the research note."""

import argparse
import math
from pathlib import Path

import numpy as np
from morphology import LEVELS, PRESSES, PULLS
from profiles import DETAILS, HIGHLIGHT
from reference import DEFAULT_OUT, events, rows, write_csv
from scores import ARC_LOADS

DISTANCES = {
    "dab": 0,
    "nudge-1": 0.001,
    "nudge-75": 0.075,
    "short": 0.15,
    "nudge-600": 0.6,
    "nudge-1500": 1.5,
    "drag": 3,
    "nudge-6000": 6,
    "nudge-12000": 12,
}


def release_example(travel_mm, contact_mm):
    """Illustrative continuous budget at full pressure. No engine changes."""
    extra = max(2 * contact_mm - travel_mm, 0) ** 2 / (4 * contact_mm)
    return -180 * math.expm1(-(travel_mm + extra) / 150)


def summarize(out):
    folder = out / "metrics"
    shapes, engine, crosses, extensions = [
        rows(folder / f"{n}.csv") for n in ("morphology", "engine", "crossing", "extension")
    ]
    records = []
    arcs = rows(folder / "arc.csv")
    details = rows(folder / "details.csv")

    def add(family, version, case, view, level, field, group):
        vals = [float(r[field]) for r in group if r.get(field)]
        if not vals:
            return
        records.append(
            {
                "family": family,
                "version": version,
                "case": case,
                "view": view,
                "threshold": level,
                "measure": field,
                "valid": len(vals),
                "total": len(group),
                "minimum": min(vals),
                "median": np.median(vals),
                "maximum": max(vals),
            }
        )

    def select(version, name, view, level):
        return [
            r
            for r in shapes
            if r["version"] == version
            and r["id"] == name
            and r["view"] == view
            and float(r["threshold"]) == level
        ]

    probes = {r["id"]: r["probe"] for r in events()}
    for key in PRESSES + PULLS:
        press = key in PRESSES
        for level in LEVELS:
            for view in ("after", "check"):
                data = select("photo", key, view, level)
                for field in (
                    ("aspect", "edge_rms_pct")
                    if press
                    else ("width_pct", "split_pct", "split_over_prior_pct")
                ):
                    add("press" if press else "pull", "photo", key, view, level, field, data)
            if not press:
                for version in ("040", "041", "051", "gaps35", "gaps55", "gaps75"):
                    for field in ("width_pct", "split_pct"):
                        add(
                            "pull",
                            version,
                            key,
                            "standard",
                            level,
                            field,
                            select(version, probes[key], "standard", level),
                        )
    for version in ("photo", "040", "041", "051", "skim02", "skim08", "skim20"):
        views = ("after", "check") if version == "photo" else ("standard", "diffuse")
        for view in views:
            for level in LEVELS:
                for key in DETAILS:
                    group = [
                        r
                        for r in details
                        if r["id"] == key
                        and r["version"] == version
                        and r["view"] == view
                        and float(r["threshold"]) == level
                        and float(r["sigma"]) == 1
                    ]
                    add("detail", version, key, view, level, "p10_p90", group)
                controls = [f"arc-{s}-{v}" for s in ("level", "raised") for v in ARC_LOADS]
                for name in [HIGHLIGHT] if version == "photo" else ["light-arc", *controls]:
                    group = [
                        r
                        for r in arcs
                        if r["version"] == version
                        and r["view"] == view
                        and float(r["threshold"]) == level
                        and (r.get("score") or r["id"]) == name
                        and r.get("alignment") in ("", "aligned", None)
                    ]
                    for field in ("fill_pct", "depth_pct"):
                        add("arc", version, name, view, level, field, group)
    for version in (
        "040",
        "041",
        "051",
        "tip20",
        "tip36",
        "tip60",
        "tip051-36",
        "budget040",
        "budget041",
        "budget051",
    ):
        for name, view in [
            ("stamp-240-3300", "standard"),
            ("stamp-15-4200", "standard"),
            ("pale-240", "standard"),
            ("pale-240", "diffuse"),
            ("bare-240", "standard"),
            ("bare-240", "diffuse"),
        ]:
            for level in LEVELS:
                for field in ("edge_rms_pct", "aspect"):
                    add("press", version, name, view, level, field, select(version, name, view, level))
    for version in ("040", "041", "051", "wet10", "wet25", "wet50"):
        group = [r for r in crosses if r["version"] == version]
        for col in (
            "empty_downstream_mean",
            "loaded_downstream_mean",
            "positive_downstream_max",
            "delayed_max",
            "delayed_film_changed",
        ):
            add("transfer", version, "cross", "standard", "", col, group)
        if version == "051":
            for state in ("loaded", "empty"):
                for label in ("same_brush", "fresh_brush", "same_history"):
                    for stat in ("max", "mean"):
                        add(
                            "transfer", version, "history", "standard", "", f"{state}_{label}_{stat}", group
                        )
        for name in ("cross-blue-empty", "cross-blue-loaded"):
            group = [r for r in engine if r["version"] == version and r["id"] == name]
            for col in ("net_ul", "decreasing_cells", "lifted_ul", "carried_ul", "balance_error_ul"):
                add("transfer", version, name, "state", "", col, group)
    for level in ("150", "170", "190"):
        data = [r for r in extensions if r["id"] == "22-06" and r["cutoff"] == level]
        add("transfer", "photo", "22-06", "after + check", level, "extension_px", data)
    for version, contact in [("040", 12), ("041", 3), ("051", 3)]:
        for name, travel in DISTANCES.items():
            data = [r for r in engine if r["version"] == version and r["id"] == name]
            add("release", version, name, "state", "", "net_ul", data)
            trial = [r for r in engine if r["version"] == "budget" + version and r["id"] == name]
            add("release", "budget" + version, name, "state", "", "net_ul", trial)
            add(
                "release",
                version,
                name,
                "analytic trial",
                "",
                "trial_ul",
                [{"trial_ul": release_example(travel, contact)}],
            )
        for p in (0, 0.01, 0.1, 1):
            name = f"pressure-{p:g}"
            data = [r for r in engine if r["version"] == version and r["id"] == name]
            add("release", version, name, "state", "", "width_mm", data)
    write_csv(folder / "summary.csv", records)
    print(f"{len(records)} summaries")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out", nargs="?", type=Path, default=DEFAULT_OUT)
    summarize(parser.parse_args().out)
