"""Recreate selected photo quartets from a local, untrimmed source. No network access."""

import argparse
from pathlib import Path

import av
import cv2
from reference import DEFAULT_OUT, SLOTS, events


def nearest(container, stream, targets):
    start = (stream.start_time or 0) * float(stream.time_base)
    step = 1 / float(stream.average_rate) if stream.average_rate else 1 / 24
    prev = cur = None
    decoder = None
    for time in sorted(set(targets)):
        if cur is None or time - (cur.time - start) > 4:
            # Seek a little earlier. Just before a keyframe, the best sample
            # can belong to the preceding group of pictures.
            container.seek(int((max(0, time - 2 * step) + start) * 1e6), backward=True)
            decoder = container.decode(stream)
            prev = cur = None
        while cur is None or cur.time - start < time:
            frame = next(decoder, None)
            if frame is None:
                break
            if frame.time is not None:
                prev, cur = cur, frame
        frames = [f for f in (prev, cur) if f is not None]
        if not frames:
            raise ValueError(f"No frames around {time}s")
        closest = min(frames, key=lambda f: abs(f.time - start - time))
        actual = closest.time - start
        if abs(actual - time) > step * 0.55 + 1e-5:
            raise ValueError(f"Requested {time}s, nearest frame at {actual}s. Check the edit.")
        yield time, actual, closest.to_ndarray(format="bgr24")


def extract(video, selected, out):
    if not video.is_file():
        raise FileNotFoundError(video)
    targets = {}
    for event in selected:
        for slot in SLOTS:
            target = out / "pairs" / event["id"] / f"{slot}.png"
            if target.exists():
                raise FileExistsError(f"Use a fresh output folder. Already present: {target}")
            targets.setdefault(event[f"{slot}_s"], []).append((target, event))
    with av.open(str(video)) as src:
        stream = src.streams.video[0]
        for time, actual, original in nearest(src, stream, targets):
            for path, row in targets[time]:
                w, h = row["frame_w"], row["frame_h"]
                oh, ow = original.shape[:2]
                if ow * h != oh * w or ow < w:
                    raise ValueError(f"Use a matching aspect ratio and at least {w}x{h}")
                image = original
                if (w, h) != (ow, oh):
                    image = cv2.resize(original, (w, h), interpolation=cv2.INTER_AREA)
                x, y = row["x"], row["y"]
                crop = image[y : y + row["h"], x : x + row["w"]]
                path.parent.mkdir(parents=True, exist_ok=True)
                if not cv2.imwrite(str(path), crop, [cv2.IMWRITE_PNG_COMPRESSION, 6]):
                    raise OSError(path)
                print(f"{path} at {actual:.6f}s")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=int, help="source number from sources.csv")
    parser.add_argument("video", type=Path)
    parser.add_argument("--out", type=Path, default=DEFAULT_OUT)
    parser.add_argument("--ids", nargs="+", help="only these event IDs")
    args = parser.parse_args()
    selected = [r for r in events() if r["source"] == args.source and (not args.ids or r["id"] in args.ids)]
    if not selected or (args.ids and len(selected) != len(set(args.ids))):
        parser.error("No matching events or mismatched source/ID")
    extract(args.video, selected, args.out)
