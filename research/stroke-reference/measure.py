"""Measure the reference stills, exact engine state and rendered controls separately."""

import argparse
from pathlib import Path

import cv2
import numpy as np
from morphology import (
    LEVELS,
    PRESSES,
    PULLS,
    change,
    oriented,
    press_stats,
    pull_profile,
    pull_stats,
)
from profiles import profiles
from reference import (
    DEFAULT_OUT,
    case_path,
    events,
    films,
    light_pair,
    metadata,
    read_image,
    write_csv,
)
from scores import CELLS_UM, ENGINES, LABELS, SEEDS, included, probes, revision

cv2.setNumThreads(1)


def extension(ident, endpoint, before, after):
    """Right edge of dark paint. Same threshold in both images, in mean sRGB codes."""
    images = [im.astype("float32").mean(axis=2) for im in (before, after)]
    for cutoff in (150, 170, 190):
        edges = []
        for plane in images:
            # Reject isolated specks without erasing a thin tip.
            visible = np.flatnonzero(np.count_nonzero(plane < cutoff, axis=0) >= 3)
            edges.append(int(visible[-1]) if len(visible) else -1)
        yield {
            "id": ident,
            "endpoint": endpoint,
            "cutoff": cutoff,
            "before_px": edges[0],
            "after_px": edges[1],
            "extension_px": edges[1] - edges[0],
        }


def shape_rows(base, plane, family, before=None):
    try:
        if family == "press":
            aligned, span = oriented(plane)
        else:
            aligned, span, prior = pull_profile(plane, before)
    except ValueError as exc:
        for level in LEVELS:
            yield dict(**base, family=family, threshold=level, status=str(exc))
        return
    for level in LEVELS:
        row = dict(**base, family=family, threshold=level, span_px=span)
        try:
            stats = press_stats(aligned, level) if family == "press" else pull_stats(aligned, level, prior)
            yield dict(**row, status="ok", **stats)
        except ValueError as exc:
            # Fragmentation itself can be informative. Retain failures and denominators.
            yield dict(**row, status=str(exc))


def drift(after, check):
    def highpass(im):
        g = im.astype("float32").mean(axis=2)
        return g - cv2.GaussianBlur(g, (0, 0), 7)

    (dx, dy), response = cv2.phaseCorrelate(highpass(after), highpass(check))
    return {"dx_px": dx, "dy_px": dy, "response": response}


def references(out, shapes, edges):
    stability = []
    for event in events():
        key = event["id"]
        path = out / "pairs" / key
        before, after = light_pair(path)
        check = read_image(path / "check.png")
        stability.append(
            dict(
                id=key,
                **drift(after, check),
                change_p995=np.percentile(np.abs(change(before, after)), 99.5),
                check_p995=np.percentile(np.abs(change(after, check)), 99.5),
            )
        )
        for endpoint, image in (("after", after), ("check", check)):
            if key in PRESSES or key in PULLS:
                shapes.extend(
                    shape_rows(
                        {"version": "photo", "id": key, "view": endpoint},
                        change(before, image),
                        "press" if key in PRESSES else "pull",
                        before,
                    )
                )
            if key == "22-06":
                edges.extend(extension(key, endpoint, before, image))
    write_csv(out / "metrics" / "stability.csv", stability)


def engine_case(out, version, name, seed, cell, shapes, edges):
    here = case_path(out, version, name, seed, cell)
    meta = metadata(here)
    cell_m = cell / 1e6
    if (
        meta["seed"] != seed
        or not np.isclose(meta["cell_m"], cell_m)
        or meta["engine"] != ENGINES[revision(version)]
    ):
        raise ValueError(f"Mismatched case metadata in {here}")
    before, after = films(here, meta)
    for label, film in (("before", before), ("after", after)):
        if not np.isfinite(film).all() or not np.all(film >= 0):
            raise ValueError(f"Invalid thickness in {here}")
        volume = film.sum(dtype=np.float64) * cell_m**2
        if not np.isclose(volume, meta[label + "_m3"], rtol=2e-6, atol=1e-17):
            raise ValueError(f"Volume mismatch in {here}")
    delta = after.astype(np.float64) - before
    base = {"version": version, "id": name, "seed": seed, "cell_um": cell}
    deposited = (meta["after_m3"] - meta["before_m3"]) * 1e9
    record = dict(
        **base,
        tool=meta["tool"],
        load_ul=meta["loaded_m3"] * 1e9,
        net_ul=deposited,
        min_change_um=float(delta.min() * 1e6),
        max_change_um=float(delta.max() * 1e6),
        decreasing_cells=int(np.count_nonzero(delta < -1e-10)),
    )
    if version.startswith("wet"):
        left = (meta["carried_m3"] + meta["original_left_m3"]) * 1e9
        record.update(
            lifted_ul=meta["lifted_m3"] * 1e9,
            carried_ul=meta["carried_m3"] * 1e9,
            balance_error_ul=deposited + left - record["load_ul"],
        )
    if name.startswith("pressure-"):
        band = delta[:, round(20000 / cell) : round(35000 / cell)]
        record["width_mm"] = float(np.median((band > 0).sum(axis=0)) * cell / 1000)
    if name.startswith(("stamp-", "bare-", "pale-", "round-stamp")):
        family = "press"
    elif name.startswith(("strand-", "toned-", "pull-")) or name.removeprefix("study-") in PULLS:
        family = "pull"
    else:
        family = None
    if family:
        for view, suffix in [("standard", ""), ("diffuse", "-diffuse")]:
            b, a = light_pair(here, suffix)
            d = change(b, a)
            shapes.extend(shape_rows(dict(**base, view=view), d, family))
        # The sign convention for pulls in the photos is dark on light.
        shapes.extend(
            shape_rows(
                dict(**base, view="thickness"),
                (delta if family == "press" else -delta).astype("float32"),
                family,
            )
        )
    if (
        name
        in ("cross-blue-empty", "cross-blue-loaded", "cross-preloaded", "study-22-06", "preloaded-22-06")
        and seed == 1
        and cell == 75
    ):
        edges.extend(extension(f"{version}/{name}", "standard", *light_pair(here)))
    return record


def cross_tests(out, version, seed, cell):
    def case(name):
        return case_path(out, version, "cross-" + name, seed, cell)

    def image(name):
        return read_image(case(name) / "after.png").astype(np.int16)

    def film(name):
        here = case(name)
        return films(here, metadata(here))[1]

    def diff(a, b):
        return np.abs(image(a) - image(b))

    # Column centers between 30 and 45 mm, at least 6 mm beyond the stripe.
    downstream = slice(round(30000 / cell), round(45000 / cell))
    loaded = diff("blue-loaded", "earth-loaded")
    empty = diff("blue-empty", "earth-empty")
    result = {
        "version": version,
        "seed": seed,
        "cell_um": cell,
        "upstream_max": int(loaded[:, : round(24000 / cell)].max()),
        "loaded_downstream_max": int(loaded[:, downstream].max()),
        "loaded_downstream_mean": float(loaded[:, downstream].mean()),
        "empty_downstream_max": int(empty[:, downstream].max()),
        "empty_downstream_mean": float(empty[:, downstream].mean()),
        "positive_downstream_max": int(diff("blue-loaded", "preloaded")[:, downstream].max()),
    }
    if not version.startswith("wet"):
        result.update(
            delayed_max=int(diff("blue-loaded", "late").max()),
            delayed_film_changed=int(np.count_nonzero(film("blue-loaded") != film("late"))),
        )
    if version == "051":
        # The preconditioning stroke and the stripe both end upstream.
        for state in ("loaded", "empty"):

            def read_history(case, load=state):
                path = case_path(out, version, f"history-{load}-{case}", seed, cell)
                return read_image(path / "after.png").astype(np.int16)[:, downstream]

            for comparison, first, second in [
                ("same_brush", "blue-blue", "earth-blue"),
                ("fresh_brush", "fresh-blue", "fresh-earth"),
                ("same_history", "blue-blue", "blue-earth"),
            ]:
                delta = np.abs(read_history(first) - read_history(second))
                result[f"{state}_{comparison}_max"] = int(delta.max())
                result[f"{state}_{comparison}_mean"] = float(delta.mean())
    return result


def measure(out, versions, photos=True):
    shapes, edges, cases, crossings = [], [], [], []
    if photos:
        references(out, shapes, edges)
    profiles(out, versions, photos)
    for version in versions:
        for name, seed, cell, _ in probes(
            extended=revision(version) != "040", numbered=revision(version) == "051"
        ):
            if not included(version, name):
                continue
            cases.append(engine_case(out, version, name, seed, cell, shapes, edges))
        if included(version, "cross-blue-empty"):
            for seed in SEEDS:
                for cell in CELLS_UM:
                    crossings.append(cross_tests(out, version, seed, cell))
    folder = out / "metrics"
    for filename, records in [
        ("engine", cases),
        ("morphology", shapes),
        ("extension", edges),
        ("crossing", crossings),
    ]:
        if records:
            write_csv(folder / f"{filename}.csv", records)
    print(f"{len(cases)} scores, {len(crossings)} crossing controls, {len(shapes)} shape measurements")
    print(f"{sum(r['status'] != 'ok' for r in shapes)} unmeasurable shape/threshold combinations retained")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out", nargs="?", type=Path, default=DEFAULT_OUT)
    parser.add_argument("--versions", nargs="*", choices=list(LABELS))
    parser.add_argument("--no-photos", action="store_true", help="Measure only simulated marks")
    args = parser.parse_args()
    selected = (
        args.versions
        if args.versions is not None
        else [v for v in LABELS if (args.out / "renders" / v).is_dir()]
    )
    measure(args.out, selected, not args.no_photos)
