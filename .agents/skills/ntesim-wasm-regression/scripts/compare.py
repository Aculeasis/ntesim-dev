"""Build two release engines and compare full Studio Team list runs on Linux/WSL."""
from itertools import zip_longest
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile

ROOT = Path.cwd()
CACHE = ROOT / "cache/wasm-regression"


def resolve(ref):
    if ref == "WORKTREE":
        return ref
    return subprocess.check_output(
        ["git", "rev-parse", "--verify", "--end-of-options", ref + "^{commit}"],
        text=True,
    ).strip()


def build(source, destination):
    subprocess.run(
        [sys.executable, "tools/cargo.py", "build", "-p", "ntesim-wasm",
         "--release", "--target", "wasm32-unknown-unknown", "--locked", "--offline"],
        cwd=source, check=True,
    )
    shutil.copytree(source / "target/wasm-bindgen", destination)


def prepare(ref, destination):
    if ref == "WORKTREE":
        build(ROOT, destination)
        return
    # Export only build inputs. Keep each revision's target and generated glue isolated.
    with (tempfile.TemporaryDirectory(dir=CACHE) as temp,
          tempfile.TemporaryDirectory(dir=ROOT / "target") as target):
        source = Path(temp)
        with tempfile.TemporaryFile(dir=CACHE) as archive:
            subprocess.run(
                ["git", "archive", ref, ".cargo", "Cargo.toml", "Cargo.lock",
                 "rust-toolchain.toml", "crates", "presets", "tools"],
                stdout=archive, check=True,
            )
            archive.seek(0)
            with tarfile.open(fileobj=archive) as files:
                files.extractall(source, filter="data")
        (source / "target").symlink_to(target)
        (source / "cache").mkdir()
        for name in ("cargo", "rustup", "wasm-bindgen", "wasm-opt"):
            shared = ROOT / "cache" / name
            if shared.is_dir():
                (source / "cache" / name).symlink_to(shared)
        build(source, destination)


def main(points):
    if not points or "0" in points:
        return
    if len(points) > 2:
        raise SystemExit("Expected [START] END")
    if len(points) == 1:
        points = ["WORKTREE", *points]
    refs = dict(zip("AB", map(resolve, points), strict=True))
    sys.path.insert(0, str(ROOT / "tools"))
    from throughput import topology

    allowed = sorted(os.sched_getaffinity(0))
    cores = topology(allowed).get("selected_logical_cpus_by_core")
    if not cores:
        raise SystemExit("Cannot determine CPU topology")
    cpus = [cpu for layer in zip_longest(*cores) for cpu in layer if cpu is not None]
    CACHE.mkdir(parents=True, exist_ok=True)
    (ROOT / "target").mkdir(exist_ok=True)
    output = Path(tempfile.mkdtemp(dir=CACHE))
    print(output, refs, f"{len(cores)} physical cores", flush=True)
    (output / "refs.json").write_text(json.dumps(refs) + "\n")
    for side, ref in refs.items():
        prepare(ref, output / side)
    # Only the measurement process inherits all caller CPUs. Builds use tools/cargo.py.
    subprocess.run(
        ["node", Path(__file__).with_name("measure.mjs"), output, *map(str, cpus)], check=True,
    )


if __name__ == "__main__":
    main(sys.argv[1:])
