#!/usr/bin/env python3
"""Build the Rust checker when its source changed, then run it with the same arguments."""

import os
import shutil
import subprocess
import sys
from pathlib import Path


def main() -> int:
    """Build the checker if needed and replace this process with it.

    Parameters: none; arguments come from the command line.
    Returns: an error status; a successful start does not return.
    """
    print(f"arguments={sys.argv[1:]}", file=sys.stderr)
    root = Path(__file__).resolve().parent.parent
    binary = root / "target/release/check-scorecards"
    sources = [root / "Cargo.toml", root / "Cargo.lock", *(root / "src").rglob("*.rs")]
    if not binary.is_file() or binary.stat().st_mtime < max(path.stat().st_mtime for path in sources):
        if shutil.which("cargo") is None:
            print("error: Rust is needed to build the checker. Install it from https://rustup.rs/", file=sys.stderr)
            return 1
        build = subprocess.run(
            ["cargo", "build", "--release", "--locked", "--quiet", "--target-dir", str(root / "target")],
            cwd=root, stdout=sys.stderr, check=False,
        )
        if build.returncode:
            print(build.returncode, file=sys.stderr)
            return 1
        os.utime(binary)
    os.execve(binary, [str(binary), *sys.argv[1:]], {**os.environ, "SEO_PROJECT_ROOT": str(root)})


if __name__ == "__main__":
    raise SystemExit(main())
