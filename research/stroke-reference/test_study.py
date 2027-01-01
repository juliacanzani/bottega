"""Tests require no external footage, network, renderer or stored reference images."""

import contextlib
import io
import itertools
import math
import tempfile
import unittest
import xml.etree.ElementTree as xml
from pathlib import Path

import av
import cv2
import numpy as np
from extract import extract
from measure import extension, shape_rows
from morphology import (
    PRESSES,
    PULLS,
    change,
    oriented,
    press_stats,
    pull_profile,
    pull_stats,
)
from profiles import ARC, DETAILS, HIGHLIGHT, along_axis, arc_stats, contrast_profile
from reference import HERE, SLOTS, events, rows, sources
from run_probes import DEMOS
from scores import LABELS, included, probes, revision, write_scores
from summarize import release_example


class Catalog(unittest.TestCase):
    def test_provenance(self):
        catalog = sources()
        self.assertEqual(set(catalog), set(range(1, 35)))
        self.assertEqual(len(rows(HERE / "channels.csv")), 11)
        observations = events()
        selected = [e["id"] for e in observations if e["domain"] == "oil" and e["scope"] == "single"]
        self.assertEqual([r["id"] for r in rows(HERE / "readings.csv")], selected)
        self.assertEqual(len({e["id"] for e in observations}), len(observations))
        for row in observations:
            self.assertRegex(row["id"], rf"^{row['source']:02d}-\d\d$")
            src = catalog[row["source"]]
            self.assertTrue(src["url"].startswith("https://"))
            self.assertEqual(src["review"], "selected frames")
            t = [row[f"{name}_s"] for name in SLOTS]
            self.assertTrue(0 <= min(t) and all(b > a for a, b in itertools.pairwise(t)))
            if src["duration_s"]:
                self.assertLess(t[-1], float(src["duration_s"]))
            for position, size in (("x", "w"), ("y", "h")):
                self.assertGreater(row[size], 0)
                self.assertGreaterEqual(row[position], 0)
                self.assertLessEqual(row[position] + row[size], row["frame_" + size])
            if row["measurement"]:
                self.assertEqual((row["domain"], row["scope"]), ("oil", "single"))
        for kind, cases in (
            ("press", PRESSES),
            ("pull", PULLS),
            ("extension", ["22-06"]),
            ("detail", DETAILS),
            ("arc", [HIGHLIGHT]),
        ):
            self.assertEqual({r["id"] for r in observations if r["measurement"] == kind}, set(cases))
        links = {r["id"]: r["probe"] for r in observations}
        for key, name in {**DETAILS, HIGHLIGHT: ARC}.items():
            self.assertEqual(links[key], name)

    def test_score_links(self):
        for advanced, numbered in [(False, False), (True, False), (True, True)]:
            cases = {(n, s, c) for n, s, c, _ in probes(advanced, numbered)}
            for row in events():
                if row["probe"]:
                    self.assertIn((row["probe"], 1, 75), cases)
            with tempfile.TemporaryDirectory() as tmp, contextlib.redirect_stdout(io.StringIO()):
                path = Path(tmp)
                write_scores(path, advanced, numbered)
                self.assertEqual(len(list(path.glob("*.svg"))), len(cases))
                for case in path.glob("*.svg"):
                    self.assertNotIn(b"\r", case.read_bytes())
                    marks = list(xml.parse(case).getroot())
                    self.assertGreater(len(marks), 0)
                    for m in marks:
                        self.assertEqual(
                            "{urn:bottega:painting:1}brush" in m.attrib, case.name.startswith("history-")
                        )
            if advanced:
                for variant in LABELS:
                    if variant.startswith(("tip", "wet", "budget", "gaps", "skim")):
                        self.assertTrue(any(included(variant, k) for k, _, _ in cases))

    def test_demo_pairs(self):
        for trial, cases in DEMOS.items():
            base = revision(trial)
            with tempfile.TemporaryDirectory() as tmp, contextlib.redirect_stdout(io.StringIO()):
                root = Path(tmp)
                options = {"extended": base != "040", "numbered": base == "051"}
                demo = write_scores(root / "demo", **options, cases=cases)
                full = write_scores(root / "full", **options)
                self.assertEqual(set(demo.values()), set(cases))
                self.assertEqual(len(demo), len(cases))
                for path, name in demo.items():
                    self.assertTrue(included(trial, name))
                    original = root / "full" / f"{name}-s1-c75.svg"
                    self.assertEqual(full[original], name)
                    self.assertEqual(original.read_bytes(), path.read_bytes())

    def test_local_extraction(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            video = root / "timing.mkv"
            with av.open(str(video), "w") as output:
                stream = output.add_stream("ffv1", rate=25)
                stream.cctx.width, stream.cctx.height, stream.cctx.pix_fmt = 64, 48, "bgr0"
                for i in range(12):
                    frame = np.full((48, 64, 3), i * 10, np.uint8)
                    frame[:6] = 255
                    for packet in stream.encode(av.VideoFrame.from_ndarray(frame, format="bgr24")):
                        output.mux(packet)
                for packet in stream.encode():
                    output.mux(packet)
            idx = (0, 3, 8, 10)
            event = dict(
                id="sample",
                frame_w=64,
                frame_h=48,
                x=5,
                y=9,
                w=32,
                h=23,
                **{f"{slot}_s": i / 25 + 0.001 for slot, i in zip(SLOTS, idx)},
            )
            with contextlib.redirect_stdout(io.StringIO()):
                extract(video, [event], root)
            for slot, i in zip(SLOTS, idx):
                image = cv2.imread(str(root / "pairs" / "sample" / f"{slot}.png"))
                self.assertEqual(image.shape, (23, 32, 3))
                self.assertTrue(np.all(image == i * 10))
            with self.assertRaises(FileExistsError):
                extract(video, [event], root)


class Measurements(unittest.TestCase):
    def test_profiles(self):
        a = np.zeros((201, 201), np.float32)
        a[86:115, 20:181] = 1
        field, _, _ = along_axis(a)
        self.assertEqual(arc_stats(field, 0.35)["fill_pct"], 100)
        self.assertAlmostEqual(contrast_profile(field)[1], 1, places=4)
        a[97:104, :] = 0
        self.assertLess(arc_stats(along_axis(a)[0], 0.35)["fill_pct"], 85)
        a[:, 70:118] *= 0.25
        self.assertAlmostEqual(contrast_profile(along_axis(a)[0])[1], 0.25, delta=0.02)
        self.assertAlmostEqual(contrast_profile(along_axis(a.T.copy())[0])[1], 0.25, delta=0.02)
        with self.assertRaises(ValueError):
            along_axis(np.zeros_like(a))

    def test_press(self):
        a = np.zeros((256, 256), np.float32)
        a[90:166, 50:206] = 1
        perfect = press_stats(oriented(a)[0], 0.35)
        self.assertLess(perfect["edge_rms_pct"], 0.01)
        self.assertAlmostEqual(perfect["aspect"], 2, delta=0.1)
        for x in range(50, 206, 9):
            a[80:90, x : x + 4] = 1
        rough = press_stats(oriented(a)[0], 0.35)
        self.assertGreater(rough["edge_rms_pct"], 1)
        rotated = press_stats(oriented(np.rot90(a).copy())[0], 0.35)
        self.assertAlmostEqual(rough["edge_rms_pct"], rotated["edge_rms_pct"], delta=0.03)

    def test_two_tracks_and_prior(self):
        field = np.zeros((201, 201), np.float32)
        field[85:91] = 1
        self.assertEqual(pull_stats(field, 0.35)["split_pct"], 0)
        field[100:106] = 1
        stats = pull_stats(field, 0.35, np.zeros_like(field))
        self.assertEqual(stats["split_pct"], 100)
        self.assertEqual(stats["split_over_prior_pct"], 0)
        prior = np.zeros_like(field)
        prior[95:98] = 1
        self.assertEqual(pull_stats(field, 0.35, prior)["split_over_prior_pct"], 100)
        field[100:106, 2:] = 0
        field[100:106, 44:46] = 1
        self.assertEqual(pull_stats(field, 0.35)["split_pct"], 0)

    def test_exposure_and_blank(self):
        image = np.full((100, 200, 3), 125, np.uint8)
        d = change(image, image + 9)
        self.assertTrue((d == 0).all())
        for fn in (oriented, pull_profile):
            with self.assertRaises(ValueError):
                fn(d)
        self.assertTrue(all(r["status"] != "ok" for r in shape_rows({}, d, "press")))

    def test_extension(self):
        before = np.full((32, 64, 3), 220, np.uint8)
        before[10:15, :14] = 30
        after = before.copy()
        after[10:15, 14:35] = 50
        after[0, -1] = 0
        data = list(extension("test", "after", before, after))
        self.assertEqual([r["extension_px"] for r in data], [21] * 3)

    def test_budget_example(self):
        for contact in (12, 3):
            values = [release_example(x, contact) for x in (0, 0.001, 0.15, 3, 6, 12, 24, 60)]
            self.assertAlmostEqual(values[0], -180 * math.expm1(-contact / 150))
            self.assertLess(abs(values[0] - values[1]), 1e-6)
            self.assertTrue(all(a <= b for a, b in itertools.pairwise(values)))
            self.assertAlmostEqual(values[-1], -180 * math.expm1(-60 / 150))
            self.assertLess(max(values), 180)


if __name__ == "__main__":
    unittest.main()
