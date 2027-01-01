"""Write original single-mark probes and controls. No reference pixels enter a score."""

import argparse
from pathlib import Path

ROUND, SMALL, LARGE = "round-hog", "small-round-hog", "large-round-hog"
FLAT, FINE = "flat-hog", "hairline"
SIENNA, BLACK, BLUE, WHITE = "burnt-sienna 1", "ivory-black 1", "ultramarine 1", "titanium-white 1"
WIDTH_MM = {ROUND: 12, SMALL: 4, LARGE: 36, FLAT: 12, FINE: 1.5}
SEEDS = (1, 17, 73)
CELLS_UM = (75, 150)
ARC_LOADS = (1.5, 9, 36, 165)


ENGINES = {"040": "0.4.0", "041": "0.4.1", "051": "0.5.1"}
LABELS = {
    "040": "Round · 0.4.0",
    "041": "Flat · 0.4.1",
    "051": "Clumped · 0.5.1",
    "tip20": "Reach ±20%",
    "tip36": "Reach ±36%",
    "tip60": "Reach ±60%",
    "wet10": "Lift 10%",
    "wet25": "Lift 25%",
    "wet50": "Lift 50%",
    "budget040": "Round trial",
    "budget041": "Flat trial",
    "gaps35": "Sparse 35%",
    "gaps55": "Sparse 55%",
    "gaps75": "Sparse 75%",
    "tip051-36": "Clumped + reach",
    "budget051": "Clumped trial",
    "skim02": "Skim at 2 µm",
    "skim08": "Skim at 8 µm",
    "skim20": "Skim at 20 µm",
}


def revision(version):
    if version in ("tip051-36", "budget051") or version.startswith("skim"):
        return "051"
    if version in ENGINES:
        return version
    return "040" if version in ("040", "budget040") else "041"


def included(version, name):
    if version.startswith("skim"):
        return name.startswith("arc-") or name in ("flick", "study-24-02")
    if version.startswith("budget"):
        return name in ("dab", "short", "drag", "stamp-240-3300") or name.startswith(
            ("nudge-", "pressure-")
        )
    if version.startswith("gaps"):
        return name.startswith(("study-21-", "strand-", "toned-"))
    if version.startswith("tip"):
        return name.startswith(("stamp-", "bare-", "pale-", "round-stamp"))
    if version.startswith("wet"):
        return name.startswith(("cross-", "study-22-06", "preloaded-22-06")) and name != "cross-late"
    return True


def mark(path, pigment, load_ul, pressure="0 1", tool=ROUND, start=0, brush=None):
    """The path is in meters. Plain SVG style is only a locator for score readers."""
    width = WIDTH_MM[tool] / 1000
    number = "" if brush is None else f' b:brush="{brush}"'
    return (
        f'  <path d="{path}"{number} fill="none" stroke="#606060" stroke-width="{width:g}" '
        f'stroke-linecap="round"\n    b:tool="{tool}" b:pigments="{pigment}" '
        f'b:load="{load_ul * 1e-9:.9g}" b:pressure="{pressure}" b:start="{start}"/>'
    )


def ground(pigment, y=0.012):
    return mark(f"M -0.02 {y} h 0.12", pigment, 800, tool=LARGE)


def crossing(pigment, load=65, wait=1, top=WHITE, tool=ROUND):
    # The stripe ends at x = 24 mm. Color in the 30..45 mm interval
    # cannot come from optical layering over that stripe.
    return [
        mark("M 0.018 -0.01 v 0.044", pigment, 230),
        mark("M 0.017 0.012 h 0.034", top, load, tool=tool, start=wait),
    ]


def histories():
    """Distinguish residual load on a numbered brush from pickup off the canvas."""
    # Change just one color at a time. A separate round lays the vertical stripe.
    for state, load in (("loaded", 65), ("empty", 0.001)):
        for name, prime, stripe, brush in [
            ("blue-blue", BLUE, BLUE, 1),
            ("blue-earth", BLUE, SIENNA, 1),
            ("earth-blue", SIENNA, BLUE, 1),
            ("fresh-blue", BLUE, BLUE, 2),
            ("fresh-earth", SIENNA, BLUE, 2),
        ]:
            yield (
                f"history-{state}-{name}",
                [
                    mark("M 0.003 0.012 h 0.005", prime, 65, tool=FLAT, brush=1),
                    mark("M 0.018 -0.01 v 0.044", stripe, 230, start=1, brush=1),
                    mark("M 0.017 0.012 h 0.034", WHITE, load, tool=FLAT, start=2, brush=brush),
                ],
            )


def stamp(tool, load, travel_mm):
    start = (12 - travel_mm / 2) / 1000
    return [
        ground("ivory-black 1, titanium-white 20"),
        mark(f"M 0.03 {start:g} v {travel_mm / 1000:g}", WHITE, load, tool=tool, start=1),
    ]


def strand(load, start=0):
    return [
        mark(
            "M 0.008 0.013 Q 0.025 0.011 0.052 0.012",
            SIENNA,
            load,
            "0 0.1, 0.32 0.97, 0.9 0.52, 1 0",
            SMALL,
            start,
        )
    ]


def analogues(tool, detail):
    """Coarse gesture reconstructions. Path coordinates, load and lighting are estimates."""
    warm = ground("burnt-sienna 5, yellow-ochre 3, titanium-white 16")
    umber = "burnt-umber 1"
    blue_gray = "ultramarine 2, ivory-black 1, titanium-white 0.4"
    first = mark(
        "M 0.006 0.010 Q 0.026 0.008 0.050 0.009", SIENNA, 1.8, "0 0, 0.25 0.40, 0.7 0.3, 1 0", SMALL, 1
    )
    yield "study-21-02", [warm, first]
    yield (
        "study-21-03",
        [
            warm,
            first,
            mark(
                "M 0.014 0.016 Q 0.035 0.011 0.051 0.009",
                SIENNA,
                4,
                "0 0.02, 0.3 0.61, 0.6 0.57, 1 0",
                SMALL,
                2,
            ),
        ],
    )
    yield (
        "study-21-04",
        [
            warm,
            mark(
                "M 0.009 0.016 Q 0.029 0.010 0.051 0.009",
                SIENNA,
                3,
                "0 0, 0.28 0.32, 0.90 0.45, 1 0.12",
                SMALL,
                1,
            ),
        ],
    )
    for number, length in [(21, 0.019), (22, 0.035)]:
        yield (
            f"study-21-{number}",
            [
                warm,
                mark(
                    f"M 0.013 0.010 l {length:g} 0.003",
                    SIENNA,
                    3,
                    "0 0.78, 0.29 0.97, 0.55 0.52, 1 0",
                    SMALL,
                    1,
                ),
            ],
        )
    yield "study-22-17", [ground("ivory-black 1, titanium-white 200"), stamp(tool, 240, 8)[1]]
    yield (
        "study-22-18",
        [
            ground("ivory-black 1, titanium-white 200"),
            stamp(tool, 240, 3.3)[1],
            mark("M 0.033 0.012 v 0.005", WHITE, 200, tool=tool, start=2),
        ],
    )
    # Two explanations for dark color beyond the original edge. One starts
    # almost empty, the other starts deliberately loaded with the original hue.
    bank = mark("M -0.003 0.004 L 0.012 0.009", blue_gray, 280)
    path = "M 0.009 0.008 Q 0.024 0.014 0.044 0.017"
    pressure = "0 0.72, 0.42 0.8, 0.83 0.46, 1 0"
    sweep = mark(path, blue_gray, 30, pressure, tool, 1)
    yield "study-22-06", [bank, mark(path, WHITE, 0.001, pressure, tool, 1)]
    yield "preloaded-22-06", [bank, sweep]
    yield (
        "study-22-21",
        [
            bank,
            sweep,
            mark("M 0.012 0.009 Q 0.028 0.017 0.047 0.018", WHITE, 12, "0 0.52, 0.5 0.78, 1 0.03", tool, 2),
        ],
    )
    yield (
        "study-24-02",
        [
            mark("M 0.016 0.004 l 0.022 0.016", umber, 2, "0 0.7, 1 0", detail),
        ],
    )
    yield (
        "study-24-03",
        [
            mark("M 0.025 0.012 h 0.011", umber, 1.5, "0 0.1, 0.5 0.7, 1 0", SMALL),
        ],
    )
    # The ridged rock is an important confounder in the filmed highlight.
    # Match the final mark number, hence its seed, on both gray grounds.
    gray = "ivory-black 1, titanium-white 7"
    pale = "ivory-black 1, titanium-white 20"
    for surface, base_load in (("level", 0.001), ("raised", 165)):
        prior = mark(
            "M 0.012 0.019 Q 0.020 0.008 0.042 0.009",
            gray,
            base_load,
            "0 0.7, 0.25 1, 0.83 0.84, 1 0.3",
            ROUND,
            1,
        )
        for volume in ARC_LOADS:
            yield (
                f"arc-{surface}-{volume}",
                [
                    ground(gray),
                    prior,
                    mark(
                        "M 0.014 0.018 Q 0.019 0.006 0.04 0.008",
                        pale,
                        volume,
                        "0 0.56, 0.3 1, 0.83 0.79, 1 0.1",
                        tool,
                        2,
                    ),
                ],
            )


def controls(tool):
    # Controlled pairs share a seed, footprint, pressure and paint volume.
    for color, pigment in [("blue", BLUE), ("earth", SIENNA)]:
        for state, load in [("empty", 0.001), ("loaded", 65)]:
            yield f"cross-{color}-{state}", crossing(pigment, load, tool=tool)
    yield "cross-late", crossing(BLUE, wait=604800, tool=tool)
    yield "cross-preloaded", crossing(BLUE, top=BLUE, tool=tool)
    for name, distance in [("dab", 0), ("short", 0.00015), ("drag", 0.003)]:
        yield name, [mark(f"M 0.027 0.012 h {distance}", SIENNA, 180, tool=tool)]
    for um in (1, 75, 600, 1500, 6000, 12000):
        yield f"nudge-{um}", [mark(f"M 0.027 0.012 h {um / 1e6:g}", SIENNA, 180, tool=tool)]
    for pressure in (1, 0.1, 0.01, 0):
        yield (
            f"pressure-{pressure:g}",
            [mark("M 0.009 0.012 h 0.036", SIENNA, 180, f"0 {pressure:g}", tool)],
        )
    for load in (15, 60, 240):
        yield f"stamp-{load}", stamp(tool, load, 2.4)
        for um in (3300, 4200):
            yield f"stamp-{load}-{um}", stamp(tool, load, um / 1000)
        yield f"pull-{load}", [mark("M 0.009 0.012 h 0.042", SIENNA, load, tool=tool)]
    for load in (0.3, 1, 3, 9, 48):
        yield f"strand-{load}", strand(load)
        # Approximate the warm ground's value and contrast. It remains oil on
        # the simulated primed canvas. The real panel differs.
        yield (
            f"toned-{load}",
            [
                ground("burnt-sienna 5, yellow-ochre 3, titanium-white 16"),
                *strand(load, start=1),
            ],
        )
    # Check whether relief shading is being mistaken for gaps in the contact.
    for load in (60, 240):
        white = stamp(tool, load, 3.3)[1]
        yield f"pale-{load}", [ground("ivory-black 1, titanium-white 200"), white]
        yield f"bare-{load}", [white]
    if tool == FLAT:
        # Overlap control. Attribute differences to the tool only after checking
        # that the same round brush still gives the same image.
        yield "round-stamp", stamp(ROUND, 240, 2.4)


def gestures(tool, detail):
    """Standardized examples by gesture family, never tracings of the subject."""
    ground_dark = ground("ultramarine 1, burnt-umber 1")
    yield "touch", [mark("M 0.029 0.012 h 0.002", SIENNA, 90, "0 0.8", tool)]
    yield (
        "arc",
        [
            mark(
                "M 0.011 0.017 Q 0.019 0.003 0.045 0.008",
                BLACK,
                135,
                "0 0.4, 0.3 1, 0.85 0.8, 1 0.15",
                tool,
            )
        ],
    )
    yield (
        "ridge",
        [
            mark(
                "M 0.008 0.014 Q 0.03 0.014 0.052 0.009",
                SIENNA,
                48,
                "0 0.1, 0.18 1, 0.72 0.65, 1 0.05",
                SMALL,
            )
        ],
    )
    yield "split", strand(9)
    yield (
        "flick",
        [
            ground_dark,
            mark("M 0.007 0.019 Q 0.037 0.017 0.044 0.004", WHITE, 34, "0 0.48, 0.2 0.75, 1 0", detail, 1),
        ],
    )
    yield (
        "glaze",
        [
            ground_dark,
            mark(
                "M 0.008 0.015 L 0.052 0.011",
                "ultramarine 1, titanium-white 4",
                24,
                "0 0.2, 0.2 0.75, 0.75 0.55, 1 0.04",
                tool,
                1,
            ),
        ],
    )
    yield (
        "light-arc",
        [
            ground_dark,
            mark(
                "M 0.014 0.018 Q 0.019 0.006 0.04 0.008",
                WHITE,
                165,
                "0 0.56, 0.3 1, 0.83 0.79, 1 0.1",
                tool,
                1,
            ),
        ],
    )
    yield (
        "leaf",
        [
            mark(
                "M 0.011 0.014 Q 0.025 0.01 0.041 0.011",
                BLACK,
                240,
                "0 0, 0.16 0.08, 0.75 0.8, 0.96 0.87, 1 0",
                tool,
            )
        ],
    )
    yield (
        "snow",
        [
            ground_dark,
            mark("M 0.026 0.012 l 0.004 -0.002", WHITE, 100, "0 0.87", tool, 1),
        ],
    )
    yield (
        "petal",
        [
            ground("phthalo-blue 1, yellow-ochre 2"),
            mark(
                "M 0.031 0.015 l -0.004 -0.006", "cadmium-red 1", 230, "0 0.36, 0.55 0.95, 1 0.68", tool, 1
            ),
        ],
    )
    yield (
        "broken",
        [
            ground(SIENNA),
            mark(
                "M 0.009 0.012 h 0.042",
                "cadmium-yellow 1, titanium-white 1",
                27,
                "0 1, 0.5 0.75, 1 0.08",
                tool,
                1,
            ),
        ],
    )
    yield "line", [mark("M 0.006 0.012 h 0.048", BLUE, 35, "0 0.85, 0.88 0.8, 1 0.01", detail)]


def probes(extended=False, numbered=False):
    extended = extended or numbered
    tool, detail = (FLAT, FINE) if extended else (ROUND, SMALL)
    for seed in SEEDS:
        for cell in CELLS_UM:
            if numbered:
                for name, marks in histories():
                    yield name, seed, cell, marks
            for name, marks in controls(tool):
                yield name, seed, cell, marks
            for name, marks in analogues(tool, detail):
                yield name, seed, cell, marks
    for name, marks in gestures(tool, detail):
        if name in ("flick", "light-arc"):
            for seed in SEEDS:
                for cell in CELLS_UM:
                    yield name, seed, cell, marks
        else:
            yield name, 1, 75, marks


def write_scores(out, extended=False, numbered=False, cases=None):
    extended = extended or numbered
    version = "0.5.1" if numbered else "0.4.1" if extended else "0.4.0"
    out.mkdir(parents=True, exist_ok=True)
    written = {}
    for name, seed, cell, marks in probes(extended, numbered):
        if cases is not None and ((seed, cell) != (1, 75) or name not in cases):
            continue
        path = out / f"{name}-s{seed}-c{cell}.svg"
        if path in written:
            raise ValueError(f"duplicate case {path}")
        written[path] = name
        header = (
            '<svg xmlns="http://www.w3.org/2000/svg" xmlns:b="urn:bottega:painting:1" '
            'viewBox="0 0 0.06 0.024"\n'
            f'  b:engine="{version}" b:support="primed-canvas" b:medium="oil" '
            f'b:seed="{seed}" b:constraints="on" b:cell="{cell * 1e-6:.6g}">'
        )
        path.write_text("\n".join([header, *marks, "</svg>", ""]), encoding="utf-8", newline="\n")
    extra = set(out.glob("*.svg")) - written.keys()
    if extra:
        raise ValueError(f"unrelated SVG files in {out}, use a dedicated folder")
    print(f"Wrote {len(written)} scores for {version} to {out}")
    return written


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out", type=Path)
    parser.add_argument("--extended", action="store_true", help="Use the 0.4.1 flat and hairline tools")
    parser.add_argument("--numbered", action="store_true", help="0.5.1 including brush history controls")
    args = parser.parse_args()
    write_scores(args.out, args.extended, args.numbered)
