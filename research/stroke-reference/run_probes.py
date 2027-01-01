"""Rebuild captures with pinned engines in temporary archives, leaving the checkout alone."""

import argparse
import io
import json
import os
import shutil
import subprocess
import tarfile
import tempfile
from pathlib import Path

from scores import LABELS, included, revision, write_scores

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
COMMITS = {
    "040": "bf8aba70088307927fc686ffd906a8312f528b94",
    "041": "4e8b6d55399c06c72568a2df83d72a48bd70a4c1",
    "051": "947271580f6bc5fdb1ff03d07d2d8834474ef2a6",
}
EXAMPLE = Path("crates/cli/examples/stroke_probe.rs")
DEMOS = {
    "budget051": ("dab", "short", "drag"),
    "tip051-36": ("stamp-240-3300", "round-stamp"),
    "skim02": ("arc-raised-36", "arc-level-36"),
    "wet25": ("cross-blue-loaded", "cross-earth-loaded"),
    "gaps55": ("study-21-21", "study-21-22"),
}


def check_history(versions):
    for label in sorted({revision(v) for v in versions}):
        commit = COMMITS[label]
        result = subprocess.run(["git", "cat-file", "-e", f"{commit}^{{commit}}"], cwd=ROOT, check=False)
        if result.returncode:
            raise SystemExit(
                f"Missing Bottega commit {commit}. Run from a clone with the main branch history."
            )


def prepare(root, version):
    """Extract only sources and configs. No network or changes to tracked files."""
    commit = COMMITS[revision(version)]
    snapshot = subprocess.check_output(
        ["git", "archive", commit, "Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "configs", "crates"],
        cwd=ROOT,
    )
    with tarfile.open(fileobj=io.BytesIO(snapshot)) as archive:
        archive.extractall(root, filter="data")
    (root / EXAMPLE).parent.mkdir(parents=True, exist_ok=True)
    (root / EXAMPLE).write_text(
        (ROOT / EXAMPLE).read_text(encoding="utf-8"), encoding="utf-8", newline="\n"
    )
    if version in COMMITS:
        return
    if version.startswith("budget"):
        patch, original = ("release-051.patch" if version == "budget051" else "release.patch"), None
    elif version.startswith("skim"):
        patch, original = "skim.patch", "SCALE_UM: u32 = 20"
    elif version.startswith("gaps"):
        patch, original = "gaps.patch", "GAP_RANGE: f64 = 0.55"
    elif version.startswith("tip"):
        patch, original = "tip-reach.patch", "TIP_RANGE: f64 = 0.36"
    else:
        patch, original = "wet-transfer.patch", "LIFT: f64 = 0.25"
    delta = (HERE / patch).read_text(encoding="utf-8")
    if original:
        if delta.count(original) != 1:
            raise ValueError(f"Missing or ambiguous experiment constant in {patch}")
        delta = delta.replace(original, original[:-2] + version[-2:])
    elif version == "budget040":
        delta = delta.replace("contact_length(tool, pressure)", "2.0 * radius")
    subprocess.run(["git", "apply", "--no-index", "-"], input=delta.encode("utf-8"), check=True, cwd=root)


def check_patches():
    """Apply every variant to its pinned source. No compiler or GPU needed."""
    check_history(LABELS)
    for version in LABELS:
        if version not in COMMITS:
            with tempfile.TemporaryDirectory(prefix="bottega-check-") as tmp:
                prepare(Path(tmp), version)
            print(f"{version} applies to {COMMITS[revision(version)][:7]}")


def run(out, versions, cases=None):
    check_history(versions)
    out = out.resolve()
    env = os.environ.copy()
    env.setdefault("RAYON_NUM_THREADS", "6")
    env.setdefault("CARGO_BUILD_JOBS", "6")
    with tempfile.TemporaryDirectory(prefix="bottega-strokes-") as tmp:
        temp = Path(tmp)
        scores = {}
        for label in sorted({revision(v) for v in versions}):
            scores[label] = write_scores(
                out / "scores" / label, extended=label != "040", numbered=label == "051", cases=cases
            )
        for version in versions:
            root, subset = temp / version, temp / f"scores-{version}"
            root.mkdir()
            subset.mkdir()
            prepare(root, version)
            for score, name in scores[revision(version)].items():
                if included(version, name):
                    shutil.copyfile(score, subset / score.name)
            # Archives retain their Git timestamps. Cargo can silently reuse a patched
            # engine when the same release is restored with older timestamps. Never
            # share a build directory between variants, even at identical versions.
            print(f"{version}  {LABELS[version]}", flush=True)
            with tempfile.TemporaryDirectory(dir=temp, prefix="target-") as target:
                subprocess.run(
                    [
                        "cargo",
                        "run",
                        "--quiet",
                        "--release",
                        "--locked",
                        "--target-dir",
                        target,
                        "-p",
                        "bottega",
                        "--example",
                        "stroke_probe",
                        "--",
                        "configs",
                        str(subset),
                        str(out / "renders" / version),
                    ],
                    cwd=root,
                    env=env,
                    check=True,
                )


def demo(out, version):
    """Compare the same small set of scores on the original engine and one trial."""
    versions = (revision(version), version)
    cases = DEMOS[version]
    run(out, versions, cases)
    print(f"Net change (microliters)     {versions[0]:>12}  {version:>12}")
    for name in cases:
        volumes = []
        for variant in versions:
            sample = out / "renders" / variant / f"{name}-s1-c75" / "sample.json"
            data = json.loads(sample.read_text(encoding="utf-8"))
            volumes.append((data["after_m3"] - data["before_m3"]) * 1e9)
        print(f"{name:28} {volumes[0]:12.5f}  {volumes[1]:12.5f}")
    print(f"Compare after.png and after-diffuse.png in {(out / 'renders').resolve()}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out", nargs="?", type=Path)
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--versions", choices=list(LABELS), nargs="+", default=list(LABELS))
    group.add_argument("--check", action="store_true", help="Check patch application without rendering")
    group.add_argument("--demo", choices=list(DEMOS), help="Render a small paired test with its baseline")
    args = parser.parse_args()
    if args.check:
        check_patches()
    elif args.demo:
        demo(args.out or ROOT / "out" / f"demo-{args.demo}", args.demo)
    else:
        run(args.out or ROOT / "out" / "stroke-reference", args.versions)
