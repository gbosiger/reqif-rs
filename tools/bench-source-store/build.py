#!/usr/bin/env python3
import json
from pathlib import Path
import subprocess
import sys


scratch = Path(__file__).resolve().parent
repo = Path(sys.argv[1]).resolve()
target = Path(sys.argv[2]).resolve() if len(sys.argv) > 2 else repo / "target"
binary = Path(sys.argv[3]).resolve() if len(sys.argv) > 3 else scratch / "bench"
crates = {"reqif_core", "reqif_toml", "reqif_yaml", "reqif_md", "reqif_rust", "reqif_xml"}
build = subprocess.run(
    ["cargo", "build", "--release", "--locked", "--offline", "-p", "cargo-req",
     "--target-dir", target, "--message-format=json"],
    cwd=repo, stdout=subprocess.PIPE, text=True, check=True,
)
extern = {}
for line in build.stdout.splitlines():
    artifact = json.loads(line)
    if artifact["reason"] != "compiler-artifact":
        continue
    name = artifact["target"]["name"]
    if name in crates:
        extern[name] = next(Path(file) for file in artifact["filenames"] if file.endswith(".rlib"))
assert extern.keys() == crates
args = []
for name, path in extern.items():
    args.extend(["--extern", f"{name}={path}", "-L", f"dependency={path.parent}"])
subprocess.run(
    ["rustc", "--edition=2024", "-C", "opt-level=3", *args, scratch / "bench.rs",
     "-o", binary],
    cwd=repo, check=True,
)
