#!/usr/bin/env python3
"""Reject new private copies of test-suite registration/isolation machinery."""
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parent.parent
SHARED = Path("crates/_support/test_registry/src/lib.rs")
NEEDLES = {
    "fn standalone_reason(": "registration policy",
    "fn process_module_stems(": "PROCESS_MODULES parser",
    "fn pub_statics(": "process-wide statics scanner",
}
bad = []
for p in ROOT.glob("crates/**/*.rs"):
    rel = p.relative_to(ROOT)
    if rel == SHARED or "postgres-18.6-reference" in rel.parts:
        continue
    try:
        text = p.read_text()
    except UnicodeDecodeError:
        continue
    if (
        rel.name == "registered.rs"
        and rel.parent.name == "tests"
        and "test_registry" not in text
    ):
        bad.append(f"{rel}: registration guard does not use test_registry")
    for needle, what in NEEDLES.items():
        if needle in text:
            bad.append(f"{rel}: private copy of {what}; use test_registry")
if bad:
    print("test registration DRY check failed:", file=sys.stderr)
    print("\n".join(bad), file=sys.stderr)
    sys.exit(1)
print("test registration DRY check ok")
