# SPDX-License-Identifier: Apache-2.0
"""Generate a dark Obsidian Glass HTML + Markdown gallery from real platform PNGs."""

from __future__ import annotations

import argparse
import hashlib
import html
import os
import shutil
import struct
import sys
import zlib
from dataclasses import dataclass
from datetime import datetime, timezone
from pathlib import Path

PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"
MIN_WIDTH = 120
MIN_HEIGHT = 240
PLATFORMS = ("linux", "web", "macos", "windows", "ios", "android")
PLATFORM_LABELS = {
    "linux": "Linux", "web": "Web", "macos": "macOS",
    "windows": "Windows", "ios": "iOS", "android": "Android",
}


@dataclass(frozen=True)
class ScreenshotEntry:
    platform: str
    filename: str
    rel_path: str
    width: int
    height: int
    size_bytes: int
    sha256: str


def validate_png(path: Path) -> tuple[int, int, str]:
    """Validate PNG magic bytes, IHDR CRC, IDAT/IEND chunks, and >=120x240 dimensions."""
    if not path.is_file():
        raise ValueError("not a regular file")
    raw = path.read_bytes()
    if len(raw) < 33:
        raise ValueError("file is empty or truncated")
    if raw[:8] != PNG_SIGNATURE:
        raise ValueError("invalid PNG magic bytes")

    offset = 8
    width = height = 0
    saw_ihdr = saw_idat = saw_iend = False
    while offset + 12 <= len(raw):
        chunk_len = struct.unpack(">I", raw[offset : offset + 4])[0]
        chunk_type = raw[offset + 4 : offset + 8]
        data_start, data_end = offset + 8, offset + 8 + chunk_len
        crc_end = data_end + 4
        if crc_end > len(raw):
            raise ValueError(f"truncated PNG chunk {chunk_type!r}")
        chunk_data = raw[data_start:data_end]
        if (zlib.crc32(chunk_type + chunk_data) & 0xFFFFFFFF) != struct.unpack(">I", raw[data_end:crc_end])[0]:
            raise ValueError(f"corrupt CRC in chunk {chunk_type!r}")
        if chunk_type == b"IHDR":
            if chunk_len != 13:
                raise ValueError("invalid IHDR length")
            width, height = struct.unpack(">II", chunk_data[:8])
            saw_ihdr = True
        elif chunk_type == b"IDAT" and chunk_len > 0:
            saw_idat = True
        elif chunk_type == b"IEND":
            saw_iend = True
            break
        offset = crc_end

    if not (saw_ihdr and saw_idat and saw_iend):
        raise ValueError("missing required PNG chunks (IHDR/IDAT/IEND)")
    if width < MIN_WIDTH or height < MIN_HEIGHT:
        raise ValueError(f"resolution {width}x{height} below minimum {MIN_WIDTH}x{MIN_HEIGHT}")
    return width, height, hashlib.sha256(raw).hexdigest()


def detect_platform(path: Path, root: Path) -> str:
    """Infer platform slug from parent directory name or filename prefix."""
    for part in (p.lower() for p in path.relative_to(root).parts):
        for plat in PLATFORMS:
            if part == plat or part == f"screenshots-{plat}" or part.startswith(f"{plat}_"):
                return plat
    return "other"


def format_size(size_bytes: int) -> str:
    if size_bytes >= 1024 * 1024:
        return f"{size_bytes / (1024 * 1024):.2f} MiB"
    return f"{size_bytes / 1024:.1f} KiB"


def render_markdown(
    entries: list[ScreenshotEntry],
    rejected: list[tuple[str, str]],
    commit_sha: str,
    generated_at: str,
) -> str:
    lines = [
        "# CapStudio 6-Platform Real Runner Screenshot Gallery", "",
        f"- **Commit:** `{commit_sha}`",
        f"- **Generated (UTC):** `{generated_at}`",
        f"- **Validated Screenshots:** `{len(entries)}` | **Rejected:** `{len(rejected)}`", "",
        "| Platform | Screenshot | Resolution | Size | SHA-256 |",
        "| --- | --- | --- | --- | --- |",
    ]
    if entries:
        for e in entries:
            label = PLATFORM_LABELS.get(e.platform, e.platform.title())
            lines.append(
                f"| {label} | `{e.filename}` | `{e.width}x{e.height}` "
                f"| {format_size(e.size_bytes)} | `{e.sha256[:16]}...` |"
            )
    else:
        lines.append("| — | No validated PNG screenshots found | — | — | — |")
    if rejected:
        lines.extend(["", "## Rejected Files", ""])
        lines.extend(f"- `{rel}`: {reason}" for rel, reason in rejected)
    return "\n".join(lines) + "\n"


def render_html(
    entries: list[ScreenshotEntry],
    rejected: list[tuple[str, str]],
    commit_sha: str,
    generated_at: str,
) -> str:
    counts = {p: sum(1 for e in entries if e.platform == p) for p in PLATFORMS}
    tabs = [f'<button class="tab active" data-platform="all">All ({len(entries)})</button>']
    tabs.extend(
        f'<button class="tab" data-platform="{p}">{PLATFORM_LABELS[p]} ({counts[p]})</button>'
        for p in PLATFORMS
    )
    cards = [
        f'<article class="card" data-platform="{html.escape(e.platform)}">'
        f'<a href="{html.escape(e.rel_path)}" target="_blank" rel="noopener">'
        f'<img src="{html.escape(e.rel_path)}" alt="{html.escape(PLATFORM_LABELS.get(e.platform, e.platform))} - {html.escape(e.filename)}" loading="lazy"></a>'
        f'<div class="meta"><div class="row">'
        f'<span class="badge plat">{html.escape(PLATFORM_LABELS.get(e.platform, e.platform.title()))}</span>'
        f'<span class="badge res">{e.width}&times;{e.height}</span>'
        f'<span class="badge size">{format_size(e.size_bytes)}</span></div>'
        f'<h2 title="{html.escape(e.filename)}">{html.escape(e.filename)}</h2>'
        f'<code class="sha" title="{html.escape(e.sha256)}">SHA-256: {html.escape(e.sha256[:20])}&hellip;</code>'
        f"</div></article>"
        for e in entries
    ]
    cards_html = "\n".join(cards) if cards else '<p class="empty">No validated PNG screenshots found.</p>'
    return (
        '<!DOCTYPE html><html lang="en"><head><meta charset="utf-8">'
        '<meta name="viewport" content="width=device-width,initial-scale=1">'
        "<title>CapStudio — 6-Platform Real Screenshot Gallery</title><style>"
        ":root{--bg:#07080d;--glass:rgba(255,255,255,.045);--border:rgba(255,255,255,.11);--text:#eef1f8;--muted:#9aa3b8;--accent:#7c8cff}"
        "*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,Segoe UI,Roboto,sans-serif;background:radial-gradient(circle at top,#14182b,var(--bg) 60%);color:var(--text);min-height:100vh;padding:2rem 1.25rem}"
        "header,.tabs,.grid{max-width:1280px;margin:0 auto 1.5rem}"
        "header{background:var(--glass);backdrop-filter:blur(16px);border:1px solid var(--border);border-radius:16px;padding:1.25rem 1.5rem}"
        "header h1{margin:0 0 .4rem;font-size:1.45rem}header p{margin:0;color:var(--muted);font-size:.9rem}"
        ".tabs{display:flex;flex-wrap:wrap;gap:.5rem}.tab{background:var(--glass);color:var(--text);border:1px solid var(--border);border-radius:999px;padding:.45rem .95rem;cursor:pointer;font-size:.85rem}"
        ".tab.active{background:var(--accent);border-color:var(--accent);color:#060812;font-weight:600}"
        ".grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(300px,1fr));gap:1rem}"
        ".card{background:var(--glass);backdrop-filter:blur(14px);border:1px solid var(--border);border-radius:14px;overflow:hidden;display:flex;flex-direction:column}"
        ".card.hidden{display:none}.card img{width:100%;height:220px;object-fit:contain;background:#0d101a;display:block}"
        ".meta{padding:.9rem 1rem}.row{display:flex;flex-wrap:wrap;gap:.4rem;margin-bottom:.5rem}"
        ".badge{font-size:.75rem;padding:.2rem .55rem;border-radius:999px;border:1px solid var(--border);background:rgba(255,255,255,.06)}"
        ".badge.plat{border-color:var(--accent);color:#c7ceff}.meta h2{margin:0 0 .35rem;font-size:.95rem;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}"
        ".sha{font-size:.75rem;color:var(--muted)}.empty{color:var(--muted)}</style></head><body>"
        f"<header><h1>CapStudio — 6-Platform Real Runner Screenshot Gallery</h1>"
        f"<p>Commit <code>{html.escape(commit_sha)}</code> &middot; Generated <code>{html.escape(generated_at)}</code> "
        f"&middot; Validated: {len(entries)} &middot; Rejected: {len(rejected)}</p></header>"
        f'<nav class="tabs" aria-label="Platform filters">{"".join(tabs)}</nav>'
        f'<main class="grid">{cards_html}</main>'
        "<script>document.querySelectorAll('.tab').forEach(b=>b.addEventListener('click',()=>{"
        "document.querySelectorAll('.tab').forEach(x=>x.classList.remove('active'));b.classList.add('active');"
        "const p=b.dataset.platform;document.querySelectorAll('.card').forEach(c=>c.classList.toggle('hidden',p!=='all'&&c.dataset.platform!==p));"
        "}));</script></body></html>\n"
    )


def generate_gallery(
    input_dir: Path,
    output_dir: Path,
    commit_sha: str = "local",
    summary_file: Path | None = None,
) -> tuple[list[ScreenshotEntry], list[tuple[str, str]]]:
    """Scan input_dir for PNGs, validate them, and write gallery/index.html + README.md."""
    output_dir.mkdir(parents=True, exist_ok=True)
    images_dir = output_dir / "images"
    images_dir.mkdir(parents=True, exist_ok=True)

    entries: list[ScreenshotEntry] = []
    rejected: list[tuple[str, str]] = []
    for png_path in sorted(p for p in input_dir.rglob("*") if p.is_file() and p.suffix.lower() == ".png"):
        rel_input = png_path.relative_to(input_dir).as_posix()
        try:
            width, height, sha256 = validate_png(png_path)
        except ValueError as exc:
            rejected.append((rel_input, str(exc)))
            continue
        platform = detect_platform(png_path, input_dir)
        dest_dir = images_dir / platform
        dest_dir.mkdir(parents=True, exist_ok=True)
        dest_path = dest_dir / png_path.name
        shutil.copy2(png_path, dest_path)
        entries.append(ScreenshotEntry(
            platform=platform, filename=png_path.name,
            rel_path=dest_path.relative_to(output_dir).as_posix(),
            width=width, height=height, size_bytes=png_path.stat().st_size, sha256=sha256,
        ))

    generated_at = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    md = render_markdown(entries, rejected, commit_sha, generated_at)
    (output_dir / "README.md").write_text(md, encoding="utf-8")
    (output_dir / "index.html").write_text(render_html(entries, rejected, commit_sha, generated_at), encoding="utf-8")
    if summary_file is not None:
        summary_file.parent.mkdir(parents=True, exist_ok=True)
        with summary_file.open("a", encoding="utf-8") as fh:
            fh.write(md + "\n")
    return entries, rejected


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Build CapStudio 6-platform PNG screenshot gallery.")
    parser.add_argument("--input-dir", type=Path, required=True)
    parser.add_argument("--output-dir", type=Path, default=Path("gallery"))
    parser.add_argument("--commit-sha", default=os.environ.get("GITHUB_SHA", "local"))
    parser.add_argument("--summary-file", type=Path, default=None)
    parser.add_argument("--strict", action="store_true", help="Fail if zero valid PNGs are found.")
    args = parser.parse_args(argv)

    entries, rejected = generate_gallery(args.input_dir, args.output_dir, args.commit_sha, args.summary_file)
    print(f"Gallery generated: {len(entries)} valid PNG(s), {len(rejected)} rejected.")
    return 1 if (args.strict and not entries) else 0


if __name__ == "__main__":
    sys.exit(main())
