"""Diagnostic PNGs for the full benchmark. Display the evidence behind each numerical test."""

import argparse
from pathlib import Path

import numpy as np
from cards import (
    GREEN,
    INK,
    MARGIN,
    RULE,
    RUST,
    SUBTLE,
    WIDTH,
    engine_pair,
    label,
    line,
    paste,
    sheet,
)
from morphology import PRESSES, PULLS, change, oriented, pull_profile
from profiles import (
    ARC,
    DETAILS,
    HIGHLIGHT,
    align_highlight,
    along_axis,
    contrast_profile,
)
from reference import DEFAULT_OUT, case_path, events, light_pair, metadata, rows
from scores import CELLS_UM, LABELS, SEEDS

RIGHT = WIDTH - MARGIN


def gray(field):
    return np.clip(field * 255, 0, 255).astype("uint8")


def metric(records, version, name, column, view="standard"):
    values = [
        float(r[column])
        for r in records
        if r["id"] == name
        and r["version"] == version
        and r["view"] == view
        and r["status"] == "ok"
        and float(r["threshold"]) == 0.35
    ]
    if not values:
        raise ValueError((version, name, view, column))
    return np.median(values)


def press(out, shapes):
    im, draw = sheet(1056, "01     /     CONTACT", "How far do individual tips reach?", "Normalized change")
    label(
        draw,
        (MARGIN, 131),
        "Two white impressions from one session. Compare their silhouette with the same short gesture from each tool.",
        19,
    )
    entries = [("photo", k, f"Reference    /    {k}") for k in PRESSES]
    entries += [(v, "stamp-240-3300", LABELS[v]) for v in ("040", "041", "051", "tip36", "tip051-36")]
    # Display the two measured references above the five tool settings.
    for i, (version, name, title) in enumerate(entries):
        photo = version == "photo"
        path = out / "pairs" / name if photo else case_path(out, version, name)
        a, _ = oriented(change(*light_pair(path)))
        view = "after" if photo else "standard"
        rms = metric(shapes, version, name, "edge_rms_pct", view)
        aspect = metric(shapes, version, name, "aspect", view)
        if i < 2:
            x, y, w, h = MARGIN + i * 615, 166, 590, 270
        else:
            x, y, w, h = MARGIN + (i - 2) * 244, 578, 229, 220
        label(draw, (x, y + 10), title, 20, GREEN if photo else RUST, True)
        crop = a[48:144, 14:178] if photo else a[15:177, 12:180]
        paste(im, gray(crop), x, y + 36, w, h)
        label(draw, (x, y + h + 62), f"Edge RMS   {rms:.2f}%", 19, INK, True)
        label(draw, (x, y + h + 90), f"Aspect       {aspect:.2f} ×", 18, SUBTLE)
    line(draw, 547)
    line(draw, 937)
    label(
        draw,
        (MARGIN, 961),
        "Edge RMS measures short-scale deviations along the central edges, as a percentage of mark width.",
        18,
    )
    label(
        draw,
        (MARGIN, 995),
        "The images show seed 1 at 75 µm. Engine values are medians over three seeds and two cell sizes at 35% contrast.",
        17,
        SUBTLE,
    )
    label(
        draw,
        (MARGIN, 1022),
        "The simulated strokes use 240 µL and 3.3 mm travel on a gray ground. Contrast is normalized separately for each mark.",
        17,
        SUBTLE,
    )
    im.save(out / "evidence" / "press.png")


def tracks(out, shapes):
    im, draw = sheet(
        1120, "02     /     CONTACT", "Separate tracks inside a single pull", "Darkening on a toned ground"
    )
    label(draw, (MARGIN, 136), "Event", 18, GREEN, True)
    label(draw, (148, 136), "Panel     /     Chuck Black", 18, GREEN, True)
    label(draw, (584, 136), "Bottega 0.4.0     /     small round", 18, RUST, True)
    label(draw, (1025, 136), "Split length", 18, INK, True)
    catalog = {row["id"]: row for row in events()}
    for i, key in enumerate(PULLS):
        score = catalog[key]["probe"]
        y = 162 + i * 117
        line(draw, y)
        label(draw, (MARGIN, y + 58), key, 19, INK, True)
        for j, path in enumerate((out / "pairs" / key, case_path(out, "040", score))):
            field, _, _ = pull_profile(change(*light_pair(path)))
            paste(im, gray(field[76:125]), 148 + j * 436, y + 9, 405, 100)
        split = metric(shapes, "photo", key, "split_pct", "after")
        simulated = metric(shapes, "040", score, "split_pct")
        label(draw, (1025, y + 41), f"{split:.1f}%   /   {simulated:.1f}%", 20, INK, True)
        label(draw, (1025, y + 73), "Reference / model", 16, SUBTLE)
    line(draw, 986)
    label(
        draw,
        (MARGIN, 1013),
        "Read 21-03 with care. An earlier painted line crosses most of its apparent gaps. Look at 21-22 and 21-23 first.",
        18,
    )
    label(
        draw,
        (MARGIN, 1048),
        "Each strip shows the difference across a normalized 200 px span. Percentages use the central 80% at the 35% threshold.",
        17,
        SUBTLE,
    )
    label(
        draw,
        (MARGIN, 1080),
        "Thumbnails show seed 1 at 75 µm. Model values are medians over six runs. The last two rows reuse existing templates.",
        17,
        SUBTLE,
    )
    im.save(out / "evidence" / "tracks.png")


def transport(out, crossings):
    im, d = sheet(1150, "03     /     TRANSFER", "Where did the dark color come from?", "Reference 22-06")
    photos = out / "pairs" / "22-06"
    b, a = light_pair(photos)
    for i, (title, frame) in enumerate((("Before", b), ("After", a))):
        x = MARGIN + i * 300
        label(d, (x, 137), title, 19, GREEN, True)
        paste(im, frame, x, 162, 276, 232)
    label(d, (665, 176), "What the camera establishes", 23, GREEN, True)
    for i, s in enumerate(
        (
            "The dark edge moves 101–119 pixels to the right.",
            "The later check gives the same range.",
            "The brush could already have contained dark paint.",
            "The footage alone cannot identify pickup.",
        )
    ):
        label(d, (665, 224 + i * 36), s, 19)
    line(d, 419)
    label(
        d,
        (MARGIN, 451),
        "Controlled test    /    Change only the stripe under a nearly empty brush",
        21,
        INK,
        True,
    )
    for i, title in enumerate(("Ultramarine", "Burnt sienna", "Difference beyond stripe")):
        label(d, (MARGIN + i * 412, 495), title, 18, SUBTLE, True)
    for i, version in enumerate(("041", "wet25")):
        y = 520 + i * 251
        stock = version == "041"
        for j, paint in enumerate(("blue", "earth")):
            _, frame = light_pair(case_path(out, version, f"cross-{paint}-empty"))
            paste(im, frame, MARGIN + j * 412, y, 390, 156)
        selected = [float(r["empty_downstream_mean"]) for r in crossings if r["version"] == version]
        label(d, (864, y + 47), f"{np.median(selected):.1f} / 255", 34, GREEN if stock else RUST, True)
        label(d, (864, y + 91), "Mean absolute channel difference", 18, SUBTLE)
        label(d, (864, y + 121), "Median of six trials", 17, SUBTLE)
        label(
            d,
            (MARGIN, y + 185),
            "Flat brush    /    0.4.1"
            if stock
            else "Experimental pickup    /    25% of the exposed film at full pressure",
            19,
            INK,
            True,
        )
    line(d, 1002)
    label(
        d,
        (MARGIN, 1035),
        "The stripe ends at 24 mm. Only pixels from 30 to 45 mm count. Each crossing brush starts with 0.001 µL of white.",
        18,
    )
    label(
        d,
        (MARGIN, 1073),
        "The experiment uses a single mixed reservoir. Its square cutoff and uniform track are still visible.",
        18,
        SUBTLE,
    )
    label(
        d,
        (MARGIN, 1106),
        "The before and after photos record one outward sweep. The engine strips isolate transport under a different geometry.",
        17,
        SUBTLE,
    )
    im.save(out / "evidence" / "transfer.png")


def release(out):
    im, d = sheet(
        1148, "04     /     RELEASE", "A dab and a tiny movement", "180 µL load    /    Full pressure"
    )
    for i, t in enumerate(("Stationary", "0.15 mm travel", "3 mm travel")):
        label(d, (MARGIN + i * 411, 132), t, 21, INK, True)
    for i, (version, title) in enumerate(
        [
            ("040", "Round   /   0.4.0"),
            ("budget040", "Round   /   continuous release trial"),
            ("051", "Flat   /   0.5.1"),
            ("budget051", "Flat   /   continuous release trial"),
        ]
    ):
        y = 157 + i * 217
        label(d, (MARGIN, y + 10), title, 18, GREEN if i % 2 == 0 else RUST, True)
        for j, name in enumerate(("dab", "short", "drag")):
            path = case_path(out, version, name)
            _, frame = light_pair(path)
            meta = metadata(path)
            amount = (meta["after_m3"] - meta["before_m3"]) * 1e9
            x = MARGIN + j * 411
            paste(im, frame[44:276, 95:700], x, y + 30, 384, 142)
            label(d, (x, y + 189), f"{amount:.3f} µL deposited", 18, INK, True)
        line(d, y + 206)
    label(
        d,
        (MARGIN, 1048),
        "Both 12 mm brushes lose most of a stationary dab’s paint when moved one 150 µm cell. The trials smooth this transition.",
        18,
    )
    label(
        d,
        (MARGIN, 1085),
        "The trials also raise the volume at 3 mm. All the 36 mm pulls keep their original color and thickness.",
        17,
        SUBTLE,
    )
    label(
        d,
        (MARGIN, 1117),
        "This tests continuity. The video does not establish a target volume. Images show seed 1 at 75 µm.",
        17,
        SUBTLE,
    )
    im.save(out / "evidence" / "release.png")


def gaps(out, shapes):
    im, d = sheet(
        1032, "05     /     CONTACT", "A split that helps one pull hurts another", "Same 3 µL starting load"
    )
    keys = ("21-22", "21-21")
    for index, key in enumerate(keys):
        x = MARGIN + index * 615
        name = "study-" + key
        label(
            d, (x, 135), f"{key}   /   " + ("Longer pull" if index == 0 else "Shorter pull"), 21, INK, True
        )
        for i, version in enumerate(("photo", "051", "gaps55")):
            photo = version == "photo"
            path = out / "pairs" / key if photo else case_path(out, version, name)
            field, _, _ = pull_profile(change(*light_pair(path)))
            value = metric(
                shapes, version, key if photo else name, "split_pct", "after" if photo else "standard"
            )
            y = 168 + i * 229
            title = {
                "photo": "Filmed change",
                "051": "0.5.1   /   Small round",
                "gaps55": "Groove cutoff trial   /   0.4.1",
            }[version]
            label(d, (x, y + 12), title, 18, RUST if i == 2 else GREEN, True)
            label(d, (x + 590, y + 12), f"{value:.1f}% split", 18, INK, True, True)
            paste(im, gray(field[68:133]), x, y + 36, 590, 175)
    line(d, 859)
    label(
        d,
        (MARGIN, 893),
        "The original 0.4.0 and 0.4.1 controls also score zero in both cases. The gap rule overshoots on the shorter gesture.",
        18,
    )
    label(
        d,
        (MARGIN, 931),
        "The experimental rows show seed 1 at 75 µm. Labels give the median across six runs at the 35% threshold.",
        18,
        SUBTLE,
    )
    label(
        d,
        (MARGIN, 965),
        "The threshold can miss thin tails. Inspect the original images to see where strands separate within the mark.",
        18,
        SUBTLE,
    )
    label(
        d,
        (MARGIN, 1000),
        "Both photographs come from Chuck Black’s toned panel. The starting load is known only for the engine examples.",
        17,
        SUBTLE,
    )
    im.save(out / "evidence" / "gaps.png")


def detail_plate(out):
    data = rows(out / "metrics" / "details.csv")
    im, d = sheet(1094, "06     /     FINE LINES", "Contrast along a line", "Central 80% of each mark")
    for col, (key, score) in enumerate(DETAILS.items()):
        x = MARGIN + col * 616
        label(
            d,
            (x, 139),
            key + "    /    " + ("Pale highlight" if key == "21-12" else "Brown diagonal"),
            22,
            INK,
            True,
        )
        for i, (version, title) in enumerate(
            [
                ("photo", "Filmed change"),
                ("040", "0.4.0   /   Small round"),
                ("051", "0.5.1   /   Hairline"),
            ]
        ):
            y = 177 + i * 255
            photo = version == "photo"
            pairs = (
                [out / "pairs" / key]
                if photo
                else [case_path(out, version, score, s, c) for s in SEEDS for c in CELLS_UM]
            )
            fields = [along_axis(change(*light_pair(p)) * (1 if key == "21-12" else -1))[0] for p in pairs]
            trace = np.median([contrast_profile(f)[0] for f in fields], axis=0)
            value = np.median(
                [
                    float(r["p10_p90"])
                    for r in data
                    if r["version"] == version
                    and r["id"] == key
                    and r["view"] == ("after" if photo else "standard")
                    and float(r["threshold"]) == 0.35
                    and float(r["sigma"]) == 1
                ]
            )
            color = GREEN if photo else RUST
            label(d, (x, y + 10), title, 18, color, True)
            label(d, (x + 591, y + 10), f"Weak / strong   {value:.2f}", 18, INK, True, True)
            paste(im, gray(fields[0][77:124]), x, y + 34, 591, 116)
            for y0 in [y + 169, y + 227]:
                d.line((x, y0, x + 590, y0), fill=RULE, width=1)
            d.line(
                [
                    (x + j * 590 / (len(trace) - 1), y + 227 - 58 * min(1.2, max(0, v)))
                    for j, v in enumerate(trace)
                ],
                fill=color,
                width=3,
            )
    line(d, 952)
    label(
        d,
        (MARGIN, 982),
        "Each line follows the strongest local change from left to right. A dip means part of the stroke is fainter.",
        18,
    )
    label(
        d,
        (MARGIN, 1019),
        "Weak / strong compares the 10th and 90th percentiles. Width, paint loading, shading and focus can all affect this ratio.",
        17,
        SUBTLE,
    )
    label(
        d,
        (MARGIN, 1054),
        "Strips show seed 1 at 75 µm. Curves and values summarize six runs. The highlight starts at the crop boundary.",
        17,
        SUBTLE,
    )
    im.save(out / "evidence" / "details.png")


def arc_plate(out):
    data = rows(out / "metrics" / "arc.csv")
    im, d = sheet(1140, "07     /     HIGHLIGHT", "Which channels survive a new layer?", "Reference 23-18")
    entries = [
        ("photo", None, "Andrew Tischler   /   Filmed arc"),
        ("040", ARC, "Round   /   36 µL"),
        ("051", ARC, "Clumped flat   /   36 µL"),
        ("051", "arc-raised-1.5", "Clumped flat   /   1.5 µL"),
    ]
    for col, t in enumerate(["Before", "After", "Visible lightening", "Fill"]):
        label(d, ([MARGIN, 365, 694, 1023][col], 136), t, 18, GREEN, True)
    for i, (version, name, title) in enumerate(entries):
        y = 159 + i * 202
        photo = version == "photo"
        if photo:
            b, a = light_pair(out / "pairs" / HIGHLIGHT)
            b, _ = align_highlight(b, a)
            before, after = b, a
        else:
            path = case_path(out, version, name)
            b, a = light_pair(path)
            before, after = engine_pair(path)
        field, _, _ = along_axis(change(b, a))
        group = [
            r
            for r in data
            if r["version"] == version
            and r["view"] == ("after" if photo else "standard")
            and r.get("alignment") in ("", "aligned")
            and (r.get("score") or None) == name
            and float(r["threshold"]) == 0.35
        ]
        fill = np.median([float(r["fill_pct"]) for r in group])
        depth = np.median([float(r["depth_pct"]) for r in group])
        line(d, y)
        label(d, (MARGIN, y + 21), title, 18, GREEN if photo else RUST, True)
        for j, f in enumerate((before, after, gray(field[39:162]))):
            paste(im, f, MARGIN + 329 * j, y + 43, 303, 145)
        label(d, (1023, y + 81), f"{fill:.1f}%", 32, INK, True)
        label(d, (1023, y + 132), f"Depth   {depth:.1f}%", 17, SUBTLE)
    line(d, 970)
    label(
        d,
        (MARGIN, 1002),
        "Fill measures how much of the space between the outer light tracks visibly brightens, using the middle 60% of the arc.",
        18,
    )
    label(
        d,
        (MARGIN, 1040),
        "The earlier relief and lighting can preserve channels. The gray controls start over a separate 165 µL underpainting.",
        17,
        SUBTLE,
    )
    label(
        d,
        (MARGIN, 1074),
        "Photo alignment uses the margins. Depth is relative to span. Grayscale views align the long axis and normalize contrast.",
        17,
        SUBTLE,
    )
    label(
        d,
        (MARGIN, 1106),
        "Images show seed 1 at 75 µm. Values give the median of three seeds and two grid sizes at the 35% threshold.",
        17,
        SUBTLE,
    )
    im.save(out / "evidence" / "arc.png")


def history_plate(out, crossings):
    im, d = sheet(
        1046,
        "08     /     NUMBERED BRUSHES",
        "Which earlier color matters?",
        "0.5.1    /    65 µL white pass",
    )
    tests = [
        ("same_brush", "blue-blue", "earth-blue", "Change the first color loaded on this flat brush"),
        ("fresh_brush", "fresh-blue", "fresh-earth", "Change the first color, then use a fresh flat brush"),
        (
            "same_history",
            "blue-blue",
            "blue-earth",
            "Keep the first color, change the stripe under this brush",
        ),
    ]
    for i, (slug, first, second, title) in enumerate(tests):
        y = 129 + i * 254
        label(d, (MARGIN, y + 14), title, 20, INK, True)
        for j, case in enumerate((first, second)):
            path = case_path(out, "051", "history-loaded-" + case)
            _, after = light_pair(path)
            x = MARGIN + 432 * j
            paste(im, after, x, y + 48, 409, 164)
            # Identify the part measured in the rendered field.
            d.line((x + 205, y + 222, x + 307, y + 222), fill=GREEN, width=4)
        mean = np.median([float(r[f"loaded_{slug}_mean"]) for r in crossings if r["version"] == "051"])
        label(d, (919, y + 96), f"{mean:.1f} / 255", 32, GREEN if mean else SUBTLE, True)
        label(d, (919, y + 141), "Downstream difference", 17, SUBTLE)
        line(d, y + 242)
    label(
        d,
        (MARGIN, 922),
        "The first flat paints the small swatch. A round paints the stripe. A flat then travels from the stripe to the right.",
        18,
    )
    label(
        d,
        (MARGIN, 962),
        "Green bars mark the 30–45 mm interval. The stripe ends at 24 mm. Images show seed 1 at 75 µm.",
        17,
        SUBTLE,
    )
    label(
        d,
        (MARGIN, 998),
        "Values are medians over six runs of the mean absolute channel difference in that interval.",
        17,
        SUBTLE,
    )
    im.save(out / "evidence" / "history.png")


def skim_plate(out):
    """Compare contrast generated by the material and by lighting its relief."""
    data = rows(out / "metrics" / "arc.csv")
    im, d = sheet(
        1126,
        "09     /     SURFACE CONTACT",
        "A highlight can match for the wrong reason",
        "0.5.1    /    Raised ground",
    )
    for i, t in enumerate(["Gallery view", "Change under gallery light", "Change under diffuse light"]):
        label(d, (MARGIN + i * 409, 134), t, 19, GREEN, True)
    for i, (version, score, title) in enumerate(
        [
            ("051", ARC, "Original flat   /   36 µL"),
            ("skim02", ARC, "Skim   /   36 µL"),
            ("skim02", "arc-raised-165", "Skim   /   165 µL"),
            ("skim02", "arc-raised-1.5", "Skim   /   1.5 µL"),
        ]
    ):
        y = 158 + i * 202
        path = case_path(out, version, score)
        line(d, y)
        label(d, (MARGIN, y + 23), title, 19, INK, True)
        paste(im, engine_pair(path)[1], MARGIN, y + 46, 388, 143)
        for j, (view, suffix) in enumerate([("standard", ""), ("diffuse", "-diffuse")]):
            aligned, _, _ = along_axis(change(*light_pair(path, suffix)))
            values = [
                float(r["fill_pct"])
                for r in data
                if r["view"] == view
                and r["version"] == version
                and r["score"] == score
                and float(r["threshold"]) == 0.35
            ]
            x = MARGIN + (j + 1) * 409
            label(
                d,
                (x, y + 23),
                f"{np.median(values):.1f}%   visible fill",
                18,
                RUST if i == 2 else INK,
                True,
            )
            paste(im, gray(aligned[42:159]), x, y + 46, 388, 143)
    line(d, 971)
    label(
        d,
        (MARGIN, 1001),
        "The skim trial favors the high points of the old paint. One heavy pass looks close to the filmed 58% fill, but only when lit.",
        18,
    )
    label(
        d,
        (MARGIN, 1040),
        "All skim rows use a 2 µm transition scale. Ridge lighting and reflections are disabled in the right column.",
        17,
        SUBTLE,
    )
    label(
        d,
        (MARGIN, 1077),
        "Gray images have separate contrast scales. Images show seed 1 at 75 µm. Each value is the median of six runs.",
        17,
        SUBTLE,
    )
    im.save(out / "evidence" / "skim.png")


def plates(out):
    (out / "evidence").mkdir(exist_ok=True)
    shapes = rows(out / "metrics" / "morphology.csv")
    press(out, shapes)
    tracks(out, shapes)
    transport(out, rows(out / "metrics" / "crossing.csv"))
    release(out)
    gaps(out, shapes)
    detail_plate(out)
    arc_plate(out)
    history_plate(out, rows(out / "metrics" / "crossing.csv"))
    skim_plate(out)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out", nargs="?", type=Path, default=DEFAULT_OUT)
    plates(parser.parse_args().out)
