#!/usr/bin/env python3
"""Time the Cargo build lanes used for local iteration.

The broad workspace lanes are intentionally separate from the fast package
lanes: comparing their wall-clock cost is the point. Results are appended as
JSON lines so runs with different jobs, incremental settings, target dirs or
system-library environment variables can be compared without digging through
shell history.
"""

from __future__ import annotations

import argparse
import collections
import json
import os
import pathlib
import resource
import subprocess
import sys
import time
from typing import Any

ROOT = pathlib.Path(__file__).resolve().parents[1]

PROFILES: dict[str, list[str]] = {
    "workspace-all-targets": ["check", "--workspace", "--exclude", "fuzzgen", "--all-targets", "--locked"],
    "workspace-libs": ["check", "--workspace", "--exclude", "fuzzgen", "--lib", "--locked"],
    "main": ["check", "-p", "main_main", "--locked"],
    "main-fast": [
        "check",
        "-p",
        "main_main",
        "--no-default-features",
        "--features",
        "main_main/pagepool-global",
        "--locked",
    ],
    "clippy-main-fast": [
        "clippy",
        "-p",
        "main_main",
        "--no-default-features",
        "--features",
        "main_main/pagepool-global",
        "--locked",
        "--",
        "-D",
        "warnings",
    ],
}


def crate_profile(name: str, crate: str) -> list[str]:
    if name == "crate-lib":
        return ["check", "-p", crate, "--lib", "--locked"]
    if name == "crate-all-targets":
        return ["check", "-p", crate, "--all-targets", "--locked"]
    raise KeyError(name)


def cargo_metadata() -> dict[str, Any]:
    out = subprocess.check_output(
        ["cargo", "metadata", "--no-deps", "--format-version", "1", "--locked"],
        cwd=ROOT,
        text=True,
    )
    return json.loads(out)


def print_inventory() -> None:
    metadata = cargo_metadata()
    kinds: collections.Counter[str] = collections.Counter()
    for package in metadata["packages"]:
        for target in package["targets"]:
            for kind in target["kind"]:
                kinds[kind] += 1
    print(f"workspace packages: {len(metadata['packages'])}")
    print("target kinds: " + ", ".join(f"{kind}={count}" for kind, count in sorted(kinds.items())))


def run_profile(name: str, argv: list[str], env: dict[str, str], output: pathlib.Path, dry_run: bool) -> int:
    command = ["cargo", *argv]
    print(f"== {name}: {' '.join(command)}")
    if dry_run:
        return 0

    start = time.monotonic()
    proc = subprocess.run(command, cwd=ROOT, env=env)
    elapsed = time.monotonic() - start
    rss_kib = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss

    record = {
        "profile": name,
        "argv": command,
        "elapsed_seconds": round(elapsed, 3),
        "returncode": proc.returncode,
        "child_max_rss_kib": rss_kib,
        "jobs": env.get("CARGO_BUILD_JOBS"),
        "incremental": env.get("CARGO_INCREMENTAL"),
        "target_dir": env.get("CARGO_TARGET_DIR"),
    }
    output.parent.mkdir(parents=True, exist_ok=True)
    with output.open("a") as f:
        f.write(json.dumps(record, sort_keys=True) + "\n")
    print(f"== {name}: {elapsed:.3f}s rc={proc.returncode} child_max_rss={rss_kib}KiB")
    return proc.returncode


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--inventory", action="store_true", help="print static workspace target counts and exit")
    parser.add_argument("--list", action="store_true", help="list available named profiles and exit")
    parser.add_argument("--run", action="append", metavar="PROFILE", help="run a named profile; repeatable")
    parser.add_argument("--crate", help="crate used by crate-lib and crate-all-targets")
    parser.add_argument("--jobs", type=int, help="set CARGO_BUILD_JOBS for the measured commands")
    parser.add_argument("--incremental", choices=("0", "1"), help="set CARGO_INCREMENTAL for the measured commands")
    parser.add_argument("--target-dir", help="set CARGO_TARGET_DIR for the measured commands")
    parser.add_argument(
        "--output",
        default="target/dev-build-matrix.jsonl",
        help="JSONL result file (default: target/dev-build-matrix.jsonl)",
    )
    parser.add_argument("--dry-run", action="store_true", help="print commands without running them")
    args = parser.parse_args()

    if args.inventory:
        print_inventory()
    if args.list:
        for name in sorted([*PROFILES, "crate-lib", "crate-all-targets"]):
            print(name)
        if not args.run:
            return 0
    if args.inventory and not args.run:
        return 0

    names = args.run or (["crate-lib", "crate-all-targets"] if args.crate else ["main-fast"])
    env = os.environ.copy()
    if args.jobs is not None:
        env["CARGO_BUILD_JOBS"] = str(args.jobs)
    if args.incremental is not None:
        env["CARGO_INCREMENTAL"] = args.incremental
    if args.target_dir is not None:
        env["CARGO_TARGET_DIR"] = str((ROOT / args.target_dir).resolve())

    output = (ROOT / args.output).resolve()
    rc = 0
    for name in names:
        if name in PROFILES:
            argv = PROFILES[name]
        elif args.crate and name in {"crate-lib", "crate-all-targets"}:
            argv = crate_profile(name, args.crate)
        else:
            print(f"error: unknown or unavailable profile {name!r}", file=sys.stderr)
            return 2
        rc = max(rc, run_profile(name, argv, env, output, args.dry_run))
    return rc


if __name__ == "__main__":
    raise SystemExit(main())
