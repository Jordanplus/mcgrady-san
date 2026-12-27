#!/usr/bin/env python3
"""將 /Users/mcgradymac/Gemini/Image-gen/outputs/mcgrady-san 產出同步至 game/assets/。"""

from __future__ import annotations

import argparse
import shutil
import sys
from pathlib import Path

DEFAULT_SOURCE = Path("/Users/mcgradymac/Gemini/Image-gen/outputs/mcgrady-san")
DEFAULT_DEST = Path(__file__).resolve().parent.parent / "game" / "assets"
VALID_CATEGORIES = ("portraits", "events", "treasures")
VALID_EXTS = {".png", ".jpg", ".jpeg", ".webp"}


def main() -> int:
    parser = argparse.ArgumentParser(description="同步 Image-gen 產出之寫實美術資產至 Godot 專案")
    parser.add_argument("--source", type=Path, default=DEFAULT_SOURCE, help="Image-gen 輸出目錄")
    parser.add_argument("--dest", type=Path, default=DEFAULT_DEST, help="Godot game/assets 目錄")
    parser.add_argument("--dry-run", action="store_true", help="僅預覽將同步的檔案，不實際複製")
    args = parser.parse_args()

    if not args.source.exists():
        print(f"[INFO] 來源目錄尚未建立：{args.source}")
        print("[INFO] 請先依 docs/ART_PIPELINE.md 於 Image-gen 執行生圖後再同步。")
        return 0

    copied = 0
    for category in VALID_CATEGORIES:
        src_cat = args.source / category
        if not src_cat.exists():
            continue
        dst_cat = args.dest / category
        for src_file in sorted(src_cat.iterdir()):
            if not src_file.is_file() or src_file.suffix.lower() not in VALID_EXTS:
                continue
            dst_file = dst_cat / src_file.name
            if args.dry_run:
                print(f"[DRY-RUN] {src_file} -> {dst_file}")
            else:
                dst_cat.mkdir(parents=True, exist_ok=True)
                shutil.copy2(src_file, dst_file)
                print(f"[COPIED] {src_file} -> {dst_file}")
            copied += 1

    action = "預計同步" if args.dry_run else "已同步"
    print(f"[DONE] {action} {copied} 個美術資產檔。")
    return 0


if __name__ == "__main__":
    sys.exit(main())
