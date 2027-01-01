"""Compose still-image review sheets. The four native crops remain untouched."""

from functools import lru_cache

import cv2
import numpy as np
from PIL import Image, ImageDraw, ImageFont
from reference import SLOTS, case_path, films, light_pair, metadata, read_image

PAPER, INK, SUBTLE = "#f6f4ee", "#1a2528", "#516061"
RULE, GREEN, RUST = "#d4d5cd", "#0e6658", "#994a30"
SCOPE = {"single": "Single pass", "return": "Return pass", "sequence": "Sequence"}
WIDTH = 1280
MARGIN = 36


@lru_cache
def font(size, bold=False):
    for regular, heavy in [
        ("segoeui.ttf", "segoeuib.ttf"),
        ("DejaVuSans.ttf", "DejaVuSans-Bold.ttf"),
        (
            "/System/Library/Fonts/Supplemental/Arial.ttf",
            "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
        ),
    ]:
        try:
            return ImageFont.truetype(heavy if bold else regular, size)
        except OSError:
            continue
    return ImageFont.load_default(size=size)


def label(d, pos, text, size=19, color=INK, bold=False, right=False):
    d.text(pos, text, font=font(size, bold), fill=color, anchor="rm" if right else "lm")


def line(d, y):
    d.line((MARGIN, y, WIDTH - MARGIN, y), fill=RULE, width=2)


def sheet(height, eyebrow, heading, right):
    canvas = Image.new("RGB", (WIDTH, height), PAPER)
    d = ImageDraw.Draw(canvas)
    label(d, (MARGIN, 29), eyebrow, 17, GREEN, True)
    label(d, (MARGIN, 68), heading, 31, INK, True)
    label(d, (WIDTH - MARGIN, 68), right, 19, SUBTLE, False, True)
    line(d, 100)
    return canvas, d


def paste(canvas, array, x, y, w, h):
    """Fit the image into the box with no stretch, recoloring or annotation."""
    src = Image.fromarray(cv2.cvtColor(array, cv2.COLOR_BGR2RGB) if array.ndim == 3 else array)
    scale = min(w / src.width, h / src.height)
    target = (max(1, round(scale * src.width)), max(1, round(scale * src.height)))
    resized = src.resize(target, Image.Resampling.LANCZOS if scale < 1 else Image.Resampling.BICUBIC)
    canvas.paste(resized, (x + (w - target[0]) // 2, y + (h - target[1]) // 2))


def clock(seconds):
    total = round(seconds * 1000)
    return f"{total // 3600000:02d}:{total // 60000 % 60:02d}:{total // 1000 % 60:02d}.{total % 1000:03d}"


def medium(event, src):
    if event["id"] in ("22-23", "22-24", "22-25", "32-02"):
        return "Oil / palette knife"
    if event["id"] in ("22-02", "22-03", "22-17", "22-18"):
        return "White ground / oil demo"
    if event["source"] == 30:
        return "Paint type unknown"
    return src["medium"]


def photo_sheet(out, event, src):
    key, w, h = event["id"], event["w"], event["h"]
    cols = 4 if h > w * 1.6 else 1 if w > h * 3.0 else 2
    gutter = 18
    tw = (WIDTH - MARGIN * 2 - (cols - 1) * gutter) // cols
    th = min({1: 310, 2: 490, 4: 835}[cols], round(tw * h / w))
    row_h = th + 60
    height = 109 + row_h * (4 // cols) + 54
    canvas, d = sheet(
        height, f"BOTTEGA     /     OBSERVATION     /     {key}", medium(event, src), SCOPE[event["scope"]]
    )
    for i, slot in enumerate(SLOTS):
        x = MARGIN + (i % cols) * (tw + gutter)
        y = 109 + (i // cols) * row_h
        title = ["Before", "Contact", "After", "Check"][i]
        label(d, (x, y + 21), f"{i + 1}   {title}", 19, GREEN if i == 2 else INK, True)
        label(d, (x + tw, y + 21), clock(event[f"{slot}_s"]), 17, SUBTLE, right=True)
        frame = read_image(out / "pairs" / key / f"{slot}.png")
        if frame.shape[:2] != (h, w):
            raise ValueError(f"Wrong size for {key}/{slot}")
        paste(canvas, frame, x, y + 43, tw, th)
    line(d, height - 54)
    label(
        d,
        (MARGIN, height - 28),
        f"Source {event['source']:02d}    /    {src['creator'].removesuffix(' 🎨')}",
        17,
        SUBTLE,
    )
    label(
        d,
        (WIDTH - MARGIN, height - 28),
        f"Same {w} × {h} px region    /    Check is a later frame",
        17,
        SUBTLE,
        right=True,
    )
    canvas.save(out / "cards" / f"{key}.png")


def difference(before, after):
    """A display aid, independent of the signed morphology measurements."""
    delta = after.astype("float32") - before.astype("float32")
    plane = np.abs(delta - np.median(delta, axis=(0, 1))).max(axis=2)
    white = max(8, np.percentile(plane, 99.5))
    return np.uint8(np.clip(plane * (255 / white), 0, 255)), round(white)


def analogues(out, event):
    """Chosen score and comparison roles, in display order."""
    key, score = event["id"], event["probe"]
    if event["domain"] != "oil" or event["scope"] != "single":
        return []
    options = [("040", score, "Checkout baseline")]
    path = case_path(out, "041", score)
    if path.exists() and metadata(path)["tool"] != metadata(case_path(out, "040", score))["tool"]:
        options.append(("041", score, "Tool comparison"))
    if case_path(out, "051", score).exists():
        options.append(("051", score, "Clumped grooves"))
    if key in ("22-02", "22-03"):
        for version in ("tip051-36", "tip36"):
            if case_path(out, version, score).exists():
                options.append((version, score, "Experimental reach ±36%"))
                break
    if event["measurement"] == "pull" and case_path(out, "gaps55", score).exists():
        options.append(("gaps55", score, "Experimental gaps"))
    if key == "23-18" and case_path(out, "skim02", score).exists():
        options.append(("skim02", score, "Experimental skim"))
    if key == "22-06":
        if case_path(out, "wet25", score).exists():
            options.append(("wet25", score, "Experimental pickup"))
        version = "041" if path.exists() else "040"
        options.append((version, "preloaded-22-06", "Deliberately preloaded"))
    return options


def engine_pair(path):
    meta = metadata(path)
    before, after = light_pair(path)
    b, a = films(path, meta)
    ys, xs = np.where(a > b)
    if len(xs) == 0 or "22-06" in path.name or "22-21" in path.name:
        return before, after
    w, h = np.ptp(xs) + 1, np.ptp(ys) + 1
    margin = max(12, round(0.12 * max(w, h)))
    y = slice(max(0, ys.min() - margin), ys.max() + 1 + margin)
    x = slice(max(0, xs.min() - margin), xs.max() + 1 + margin)
    return before[y, x], after[y, x]


def comparison(out, event, src, options):
    key = event["id"]
    frames = [
        (
            "Reference",
            f"{src['creator']}    /    {clock(event['after_s'])}",
            light_pair(out / "pairs" / key),
        )
    ]
    for version, name, role in options:
        path = case_path(out, version, name)
        meta = metadata(path)
        detail = f"v{meta['engine']}    /    {meta['tool']}    /    {meta['loaded_m3'] * 1e9:g} µL"
        frames.append((role, detail, engine_pair(path)))
    wh = (WIDTH - 2 * MARGIN - 32) // 3
    row_h = 245
    height = 150 + len(frames) * row_h + 84
    canvas, d = sheet(
        height,
        f"BOTTEGA     /     COMPARISON     /     {key}",
        event["gesture"],
        "Independent scale per row",
    )
    for j, head in enumerate(("Before", "After", "Absolute change")):
        label(d, (MARGIN + j * (wh + 16), 125), head, 19, INK, True)
    for i, (name, detail, (b, a)) in enumerate(frames):
        y = 150 + i * row_h
        line(d, y)
        delta, level = difference(b, a)
        label(d, (MARGIN, y + 23), name, 18, GREEN if i == 0 else RUST, True)
        label(d, (MARGIN + wh + 16, y + 23), detail, 17, SUBTLE)
        label(d, (WIDTH - MARGIN, y + 23), f"0 – {level} codes", 16, SUBTLE, right=True)
        for j, im in enumerate((b, a, delta)):
            paste(canvas, im, MARGIN + j * (wh + 16), y + 46, wh, row_h - 60)
    line(d, height - 84)
    label(
        d,
        (MARGIN, height - 55),
        "Compare shape within each row. Brush size, load, surface and lighting in the video are uncertain.",
        18,
        INK,
    )
    label(
        d,
        (MARGIN, height - 26),
        "Change shows the strongest channel after a global shift correction. White is the row's upper display limit.",
        17,
        SUBTLE,
    )
    canvas.save(out / "comparisons" / f"{key}.png")
