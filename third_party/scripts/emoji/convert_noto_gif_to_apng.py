#!/usr/bin/env python3
# Copyright (c) 2026 CapStudio Contributors
# Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
# See LICENSE in the repository root for details.
"""
CapStudio Noto GIF to APNG Batch Converter
==========================================
Converts Google Noto Animated GIF emojis to lossless Animated PNG (APNG) format
using multi-threaded FFmpeg processes.

Prerequisites:
    FFmpeg must be installed and available on PATH.

Usage:
    python convert_noto_gif_to_apng.py [--source-dir DIR] [--target-dir DIR] [--workers N] [--force]
"""

import argparse
import os
import shutil
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor

def parse_args():
    script_dir = os.path.dirname(os.path.abspath(__file__))
    repo_root = os.path.abspath(os.path.join(script_dir, "..", "..", ".."))
    default_src = os.path.join(repo_root, "assets", "emojis", "google_noto_emojis_animated_pack", "512x512")
    default_dst = os.path.join(repo_root, "assets", "emojis", "google_noto_emojis_animated_pack", "512x512_apng")

    parser = argparse.ArgumentParser(
        description="Convert animated GIF emojis to lossless APNG format using FFmpeg.",
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    parser.add_argument(
        "--source-dir",
        type=str,
        default=default_src,
        help=f"Directory containing source GIF files (default: {default_src})",
    )
    parser.add_argument(
        "--target-dir",
        type=str,
        default=default_dst,
        help=f"Destination directory for converted APNG files (default: {default_dst})",
    )
    parser.add_argument(
        "--workers",
        type=int,
        default=max(1, min(os.cpu_count() or 2, 8)),
        help="Number of concurrent FFmpeg conversion workers (default: min(CPU, 8))",
    )
    parser.add_argument(
        "--compression",
        type=int,
        default=4,
        help="APNG zlib compression level (0-9, default: 4)",
    )
    parser.add_argument(
        "--force",
        action="store_true",
        default=False,
        help="Force reconversion even if destination APNG already exists",
    )
    return parser.parse_args()

def get_file_list(source_dir, target_dir):
    tasks = []
    for root, dirs, files in os.walk(source_dir):
        for f in files:
            if f.lower().endswith(".gif"):
                rel_dir = os.path.relpath(root, source_dir)
                src_path = os.path.join(root, f)
                dst_fname = os.path.splitext(f)[0] + ".png"
                dst_folder = os.path.join(target_dir, rel_dir)
                dst_path = os.path.join(dst_folder, dst_fname)
                tasks.append((src_path, dst_folder, dst_path))
    return tasks

def convert_one(task, force=False, compression=4):
    src_path, dst_folder, dst_path = task
    os.makedirs(dst_folder, exist_ok=True)
    if not force and os.path.exists(dst_path) and os.path.getsize(dst_path) > 0:
        return (True, "skipped")
    
    cmd = [
        "ffmpeg",
        "-y",
        "-i", src_path,
        "-f", "apng",
        "-plays", "0",
        "-compression_level", str(compression),
        dst_path
    ]
    res = subprocess.run(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    if res.returncode == 0 and os.path.exists(dst_path) and os.path.getsize(dst_path) > 0:
        return (True, "converted")
    return (False, f"failed: {res.returncode}")

def main():
    if hasattr(sys.stdout, 'reconfigure'):
        sys.stdout.reconfigure(encoding='utf-8', errors='replace')
    if hasattr(sys.stderr, 'reconfigure'):
        sys.stderr.reconfigure(encoding='utf-8', errors='replace')

    args = parse_args()

    if shutil.which("ffmpeg") is None:
        print("Error: 'ffmpeg' binary was not found on PATH.", file=sys.stderr)
        print("Please install FFmpeg or add it to system PATH to run APNG conversion.", file=sys.stderr)
        sys.exit(1)

    if not os.path.isdir(args.source_dir):
        print(f"Error: Source directory not found: {args.source_dir}", file=sys.stderr)
        sys.exit(1)

    tasks = get_file_list(args.source_dir, args.target_dir)
    total = len(tasks)
    print(f"Total GIF files to process: {total}")
    if total == 0:
        print("No GIF files found. Exiting.")
        sys.exit(0)

    start_time = time.time()
    completed = 0
    errors = []
    
    worker_fn = lambda task: convert_one(task, force=args.force, compression=args.compression)
    with ThreadPoolExecutor(max_workers=args.workers) as executor:
        for idx, (ok, status) in enumerate(executor.map(worker_fn, tasks), 1):
            if not ok:
                errors.append((tasks[idx - 1][0], status))
            completed += 1
            if completed % 25 == 0 or completed == total:
                elapsed = time.time() - start_time
                avg = elapsed / completed if completed > 0 else 0
                remaining = avg * (total - completed)
                print(f"Progress: [{completed}/{total}] ({completed*100/total:.1f}%) | "
                      f"Elapsed: {elapsed:.1f}s | Est. remaining: {remaining:.1f}s")
                sys.stdout.flush()

    total_time = time.time() - start_time
    print(f"\nCompleted in {total_time:.1f}s!")
    if errors:
        print(f"Errors encountered ({len(errors)}):", file=sys.stderr)
        for err in errors[:10]:
            print(f"  {err[0]}: {err[1]}", file=sys.stderr)
        sys.exit(1)
    else:
        print("All files processed successfully without errors.")

if __name__ == "__main__":
    main()
