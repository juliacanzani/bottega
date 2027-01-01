"""Blocked light and local contrast in three additional single strokes."""

import cv2
import numpy as np
from morphology import LEVELS, blur, change
from reference import case_path, light_pair, read_image, write_csv
from scores import ARC_LOADS, CELLS_UM, SEEDS

DETAILS = {"21-12": "flick", "24-02": "study-24-02"}
HIGHLIGHT = "23-18"
ARC = "arc-raised-36"
SOFTEN = (0.55, 1.0, 1.5)


def align_highlight(before, endpoint):
    """This mask is specific to the untouched margins of the 23-18 crop."""
    if before.shape[:2] != (156, 242):
        raise ValueError("The highlight ROI changed. Recheck the margin mask.")
    y, x = np.indices(before.shape[:2])
    mask = (x < 55) | (y < 23) | ((x > 160) & (y > 116))
    b, a = [cv2.cvtColor(frame, cv2.COLOR_BGR2GRAY) for frame in (before, endpoint)]
    points = cv2.goodFeaturesToTrack(b, 120, 0.03, 5, mask=mask.astype("uint8"))
    if points is None:
        raise ValueError("No stable features in the highlight margins")
    dest, ok, _ = cv2.calcOpticalFlowPyrLK(b, a, points, None, winSize=(13, 13), maxLevel=1)
    diffs = (dest - points)[ok.astype(bool)]
    if len(diffs) < 10:
        raise ValueError("Insufficient tracks in the highlight margins")
    dx, dy = np.median(diffs, axis=0)
    corrected = translate(before, dx, dy)
    stats = {
        "tracks": len(diffs),
        "dx_px": dx,
        "dy_px": dy,
        "margin_p995_before": np.percentile(np.abs(change(before, endpoint)[mask]), 99.5),
        "margin_p995_aligned": np.percentile(np.abs(change(corrected, endpoint)[mask]), 99.5),
    }
    return corrected, stats


def translate(image, dx, dy):
    transform = np.float32([[1, 0, dx], [0, 1, dy]])
    return cv2.warpAffine(image, transform, image.shape[:2][::-1], borderMode=cv2.BORDER_REPLICATE)


def along_axis(plane, level=0.35):
    """Preserve detached marks that contribute at least 2% of the initial mask."""
    smooth = blur(plane)
    peak = float(np.percentile(smooth, 99.5))
    if peak <= 0:
        raise ValueError("No positive change in the chosen direction")
    mask = (smooth > level * peak).astype("uint8")
    _, labels, stats, _ = cv2.connectedComponentsWithStats(mask)
    good = stats[:, cv2.CC_STAT_AREA] >= max(5, mask.sum() * 0.02)
    good[0] = False
    y, x = np.where(good[labels])
    if x.size < 5:
        raise ValueError("No visible mark")
    xy = np.column_stack([x, y])
    axis = np.linalg.eigh(np.cov(xy.T))[1][:, -1]
    if axis[0] < 0:
        axis = -axis
    basis = np.array([axis, [-axis[1], axis[0]]])
    lo, hi = np.percentile(xy @ basis.T, [0.5, 99.5], axis=0)
    span = hi[0] - lo[0]
    if span < 40:
        raise ValueError("Mark too small for this measurement")
    center = np.array([lo[0], (lo[1] + hi[1]) / 2])
    scale = 200 / span
    matrix = np.column_stack([scale * basis, [0, 100] - scale * center])
    aligned = cv2.warpAffine(smooth / peak, matrix, (201, 201))
    return blur(aligned), span, peak


def contrast_profile(aligned, sigma=1.0):
    small = cv2.resize(aligned, (101, 101), interpolation=cv2.INTER_AREA)
    field = cv2.GaussianBlur(small, (0, 0), sigma)
    profile = field[20:81, 10:91].max(axis=0)
    low, high = np.percentile(profile, [10, 90])
    if high <= 0:
        raise ValueError("Cannot normalize a blank profile")
    return profile / high, low / high


def arc_stats(field, level):
    mask = field[:, 40:161] >= level
    visible = mask.any(axis=0)
    if not visible.any():
        raise ValueError("The arc is missing")
    mask = mask[:, visible]
    depth = 201 - mask.argmax(axis=0) - mask[::-1].argmax(axis=0)
    return {
        "fill_pct": 100 * np.median(mask.sum(axis=0) / depth),
        "visible_pct": 100 * np.mean(visible),
        "depth_pct": np.median(depth) / 2,
    }


def detail_records(base, b, a):
    d = change(b, a) * (-1 if base["id"] == "24-02" else 1)
    for level in LEVELS:
        field, span, peak = along_axis(d, level)
        for sigma in SOFTEN:
            _, ratio = contrast_profile(field, sigma)
            yield dict(**base, threshold=level, sigma=sigma, span_px=span, peak=peak, p10_p90=ratio)


def arc_records(base, b, a):
    field, span, peak = along_axis(change(b, a))
    for level in LEVELS:
        yield dict(**base, threshold=level, span_px=span, peak=peak, **arc_stats(field, level))


def profiles(out, versions, photos):
    details, arcs, registration = [], [], []
    if photos:
        for key in (*DETAILS, HIGHLIGHT):
            here = out / "pairs" / key
            b = read_image(here / "before.png")
            for endpoint in ("after", "check"):
                a = read_image(here / f"{endpoint}.png")
                base = {"version": "photo", "id": key, "view": endpoint}
                if key in DETAILS:
                    details.extend(detail_records(base, b, a))
                else:
                    corrected, stats = align_highlight(b, a)
                    registration.append(dict(**base, **stats))
                    arcs.extend(arc_records(dict(**base, alignment="aligned"), corrected, a))
                    arcs.extend(arc_records(dict(**base, alignment="raw"), b, a))
                    for dx in (-1, 1):
                        for dy in (-1, 1):
                            shifted = translate(b, stats["dx_px"] + dx, stats["dy_px"] + dy)
                            arcs.extend(
                                arc_records(dict(**base, alignment=f"offset {dx} {dy}"), shifted, a)
                            )
    for version in versions:
        if version not in ("040", "041", "051") and not version.startswith("skim"):
            continue
        for seed in SEEDS:
            for cell in CELLS_UM:
                base = {"version": version, "seed": seed, "cell_um": cell}
                for key, name in DETAILS.items():
                    b, a = light_pair(case_path(out, version, name, seed, cell))
                    details.extend(detail_records(dict(**base, id=key, score=name, view="standard"), b, a))
                controls = [f"arc-{s}-{v}" for s in ("level", "raised") for v in ARC_LOADS]
                if not version.startswith("skim"):
                    controls.append("light-arc")
                for name in controls:
                    for view, suffix in (("standard", ""), ("diffuse", "-diffuse")):
                        b, a = light_pair(case_path(out, version, name, seed, cell), suffix)
                        arcs.extend(arc_records(dict(**base, id=HIGHLIGHT, score=name, view=view), b, a))
    for filename, records in [("details", details), ("arc", arcs), ("registration", registration)]:
        if records:
            write_csv(out / "metrics" / f"{filename}.csv", records)
