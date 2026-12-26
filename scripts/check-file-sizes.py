#!/usr/bin/env python3
"""No Rust file passes 1,500 lines: one that would is split instead."""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LIMIT = 1500


def main() -> int:
    listed = subprocess.run(
        ["git", "ls-files", "-z", "--", "*.rs"], cwd=ROOT, check=True, capture_output=True
    ).stdout.decode()
    files = [name for name in listed.split("\0") if name and (ROOT / name).is_file()]
    over = 0
    for name in files:
        lines = len((ROOT / name).read_bytes().splitlines())
        if lines > LIMIT:
            print(f"check-file-sizes: {name}: {lines} lines, over {LIMIT}; split it", file=sys.stderr)
            over += 1
    if not over:
        print(f"check-file-sizes: {len(files)} Rust files, none over {LIMIT} lines")
    return 1 if over else 0


if __name__ == "__main__":
    sys.exit(main())
