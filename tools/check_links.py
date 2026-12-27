#!/usr/bin/env python3
"""檢查 repo 內 Markdown 的本地連結是否存在（不檢查 http 連結與錨點）。"""

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def main() -> int:
    listed = subprocess.run(
        ["git", "ls-files", "-co", "--exclude-standard", "*.md"],
        cwd=ROOT, capture_output=True, text=True, check=True,
    ).stdout.split("\n")
    total, bad = 0, []
    for rel in filter(None, listed):
        path = ROOT / rel
        if not path.exists():
            continue
        for link in re.findall(r"\]\(([^)\s]+)\)", path.read_text(encoding="utf-8")):
            if link.startswith(("http://", "https://", "#", "mailto:")):
                continue
            total += 1
            if link.startswith("file:") or not (path.parent / link.split("#")[0]).exists():
                bad.append(f"{rel}: {link}")
    for b in bad:
        print(f"  - 失效連結 {b}", file=sys.stderr)
    print(f"[{'FAILED' if bad else 'PASS'}] 本地連結 {total} 個，失效 {len(bad)} 個")
    return 1 if bad or total == 0 else 0


if __name__ == "__main__":
    raise SystemExit(main())
