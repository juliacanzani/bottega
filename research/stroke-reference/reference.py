"""The study's file formats. Photo files stay in a local folder outside the source tree."""

import csv
import json
from pathlib import Path

import cv2
import numpy as np

HERE = Path(__file__).resolve().parent
DEFAULT_OUT = HERE.parents[1] / "out" / "stroke-reference"
SLOTS = ("before", "contact", "after", "check")


def rows(path):
    with path.open(encoding="utf-8", newline="") as file:
        return list(csv.DictReader(file))


def sources():
    return {int(row["source"]): row for row in rows(HERE / "sources.csv")}


def events():
    result = rows(HERE / "events.csv")
    for row in result:
        for col in ("source", "frame_w", "frame_h", "x", "y", "w", "h"):
            row[col] = int(row[col])
        for slot in SLOTS:
            row[f"{slot}_s"] = float(row[f"{slot}_s"])
    return result


def write_csv(path, records):
    columns = list(dict.fromkeys(key for record in records for key in record))
    path.parent.mkdir(exist_ok=True, parents=True)
    with path.open("w", encoding="utf-8", newline="") as file:
        writer = csv.DictWriter(file, fieldnames=columns, lineterminator="\n")
        writer.writeheader()
        for row in records:
            writer.writerow(
                {
                    k: round(float(v), 8) if isinstance(v, (float, np.floating)) else v
                    for k, v in row.items()
                }
            )


def read_image(path):
    image = cv2.imread(str(path), cv2.IMREAD_COLOR)
    if image is None:
        raise FileNotFoundError(path)
    return image


def case_path(out, version, name, seed=1, cell=75):
    return out / "renders" / version / f"{name}-s{seed}-c{cell}"


def metadata(path):
    return json.loads((path / "sample.json").read_text(encoding="utf-8"))


def light_pair(path, suffix=""):
    return tuple(read_image(path / f"{state}{suffix}.png") for state in ("before", "after"))


def films(path, meta):
    shape = (meta["rows"], meta["columns"])
    return tuple(
        np.fromfile(path / f"{state}.f32le", dtype="<f4").reshape(shape) for state in ("before", "after")
    )
