"""Image-space measurements for the few stationary-camera families with clean contrast."""

import cv2
import numpy as np

LEVELS = (0.25, 0.35, 0.45)
PRESSES = ("22-02", "22-03")
PULLS = ("21-02", "21-03", "21-04", "21-21", "21-22", "21-23", "21-24")


def change(before, after):
    """Signed change of mean sRGB code values. Suppress a uniform exposure shift."""
    plane = (after.astype(np.float32) - before.astype(np.float32)).mean(axis=2)
    return plane - np.median(plane)


def blur(plane):
    return cv2.GaussianBlur(plane, (0, 0), 0.7)


def largest(mask):
    n, labels, stats, _ = cv2.connectedComponentsWithStats(mask.astype("uint8"))
    if n <= 1:
        raise ValueError("no connected foreground")
    return labels == (1 + np.argmax(stats[1:, cv2.CC_STAT_AREA]))


def oriented(plane):
    """Align the primary axis of the bright press and normalize its length to 120 px."""
    smooth = blur(plane)
    peak = float(np.percentile(smooth, 99.5))
    if peak <= 0:
        raise ValueError("no lightening")
    y, x = np.where(largest(smooth >= 0.35 * peak))
    xy = np.column_stack([x, y])
    # Principal axis of the footprint body at the central threshold.
    axis = np.linalg.eigh(np.cov(xy.T))[1][:, -1]
    basis = np.array([axis, [-axis[1], axis[0]]])
    uv = xy @ basis.T
    lo, hi = np.percentile(uv, [0.5, 99.5], axis=0)
    span = hi[0] - lo[0]
    if span < 32:
        raise ValueError("stamp too small")
    scale = 120 / span
    center = (lo + hi) / 2
    matrix = np.column_stack([scale * basis, 95.5 - scale * center])
    aligned = cv2.warpAffine(smooth / peak, matrix, (192, 192))
    return blur(aligned), span


def press_stats(aligned, threshold):
    """Middle 60% only. Measure local irregularity after removing slow curvature."""
    mask = largest(aligned >= threshold)
    y, x = np.where(mask)
    width, depth = np.diff(np.percentile(np.column_stack([x, y]), [0.5, 99.5], axis=0), axis=0)[0]
    residuals = []
    for field, foreground in [(aligned, mask), (aligned[::-1], mask[::-1])]:
        cols = np.arange(52, 140)
        if not np.all(foreground[:, cols].any(axis=0)):
            raise ValueError("broken stamp body")
        inside = np.argmax(foreground[:, cols], axis=0)
        # Subpixel level crossing between the first inside and last outside sample.
        low, high = field[inside - 1, cols], field[inside, cols]
        edge = inside - (high - threshold) / (high - low)
        baseline = np.convolve(edge, np.ones(17) / 17, mode="valid")
        residuals.extend(edge[8:-8] - baseline)
    return {
        "aspect": float(width / depth),
        "edge_rms_pct": float(100 * np.sqrt(np.mean(np.square(residuals))) / 120),
    }


def pull_profile(plane, before=None):
    """For near-horizontal dark marks only. Keep internal gaps in the width profile."""
    # Locate the body with all substantial components to avoid deleting detached hairs.
    plane = blur(-plane)
    peak = float(np.percentile(plane, 99.5))
    if peak <= 0:
        raise ValueError("no darkening")
    mask = (plane > 0.35 * peak).astype("uint8")
    _, labels, stats, _ = cv2.connectedComponentsWithStats(mask)
    selected = stats[:, cv2.CC_STAT_AREA] >= max(5, mask.sum() * 0.005)
    selected[0] = False
    y, x = np.where(selected[labels])
    left, right = np.percentile(x, [0.5, 99.5])
    if right - left < 48:
        raise ValueError("pull too small")
    scale = 200 / (right - left)
    # Keep aspect ratio and account for unobserved canvas outside the image as zero.
    matrix = np.array([[scale, 0, -left * scale], [0, scale, 100 - scale * np.median(y)]])

    def resample(image):
        return blur(cv2.warpAffine(image / peak, matrix, (201, 201)))

    prior = None
    if before is not None:
        # Only valid for the nearly uniform light panel behind these pulls.
        # Count apparent gaps coinciding with old paint separately.
        old = before.astype("float32").mean(axis=2)
        prior = resample(blur(np.median(old) - old))
    return resample(plane), right - left, prior


def pull_stats(field, threshold, prior=None):
    # Ignore the ends. Require a valley and both sides of the split for at least
    # three adjacent columns. One isolated texture pixel is insufficient.
    body = field[:, 20:181] >= threshold
    runs = np.count_nonzero(body[1:] & ~body[:-1], axis=0)
    split = cv2.morphologyEx((runs > 1).astype("uint8")[None, :], cv2.MORPH_OPEN, np.ones((1, 3), "uint8"))
    thick = body.any(axis=0)
    span = 201 - body.argmax(axis=0) - body[::-1].argmax(axis=0)
    stats = {
        "split_pct": float(100 * split.mean()),
        "visible_pct": float(100 * thick.mean()),
        "width_pct": float(np.median(span[thick]) / 2),
    }
    if prior is not None:
        inside = np.maximum.accumulate(body, axis=0) & np.maximum.accumulate(body[::-1], axis=0)[::-1]
        old_in_gap = (inside & ~body & (prior[:, 20:181] >= threshold)).any(axis=0)
        stats["split_over_prior_pct"] = float(100 * (old_in_gap & (split[0] > 0)).mean())
    return stats
