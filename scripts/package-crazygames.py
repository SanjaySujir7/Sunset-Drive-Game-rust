#!/usr/bin/env python3
"""Build and stage the static Sunset Drive package for CrazyGames Basic Launch.

The upload folder and ZIP contain the runtime files only, with index.html at
the archive root and relative paths throughout.
"""
from pathlib import Path
import shutil
import subprocess
import sys
import zipfile

ROOT = Path(__file__).resolve().parent.parent
BUILD = ROOT / "target" / "web"
STAGE = ROOT / "dist" / "crazygames" / "sunset-drive"
ARCHIVE = STAGE.with_suffix(".zip")
MAX_FILES = 1500
MAX_BYTES = 50 * 1024 * 1024


def validate(files: list[Path]) -> None:
    if (STAGE / "index.html").is_file() is False:
        raise SystemExit("index.html is missing from the package root")
    if len(files) > MAX_FILES:
        raise SystemExit(f"Too many files: {len(files)} > {MAX_FILES}")
    total = sum(path.stat().st_size for path in files)
    if total > MAX_BYTES:
        raise SystemExit(f"Package is too large without SDK: {total} > {MAX_BYTES}")

    html = (STAGE / "index.html").read_text()
    if 'id="fullscreen"' in html or "requestFullscreen" in html:
        raise SystemExit("Custom fullscreen UI is not allowed on CrazyGames")
    for name in ("index.html", "style.css", "game.js", "pacing.js"):
        text = (STAGE / name).read_text()
        for marker in ('src="/', 'href="/', 'url("/', "http://", "https://"):
            if marker in text:
                raise SystemExit(f"Unexpected absolute or external reference {marker!r} in {name}")
    for path in files:
        if path.is_symlink():
            raise SystemExit(f"Symlinks are not allowed in the upload package: {path}")


def main() -> None:
    subprocess.run([sys.executable, str(ROOT / "scripts" / "build-web.py")], cwd=ROOT, check=True)
    if not (BUILD / "index.html").is_file():
        raise SystemExit(f"Missing web build at {BUILD}")

    if STAGE.exists():
        shutil.rmtree(STAGE)
    STAGE.mkdir(parents=True)
    files = []
    for source in sorted(BUILD.rglob("*")):
        if not source.is_file():
            continue
        relative = source.relative_to(BUILD)
        destination = STAGE / relative
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination)
        files.append(destination)

    validate(files)

    if ARCHIVE.exists():
        ARCHIVE.unlink()
    with zipfile.ZipFile(ARCHIVE, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as bundle:
        for path in sorted(files):
            bundle.write(path, path.relative_to(STAGE).as_posix())

    with zipfile.ZipFile(ARCHIVE) as bundle:
        if bundle.testzip() is not None or "index.html" not in bundle.namelist():
            raise SystemExit("ZIP verification failed")

    folder_size = sum(path.stat().st_size for path in files)
    print(f"\nUpload folder: {STAGE}")
    print(f"Upload ZIP:    {ARCHIVE} ({ARCHIVE.stat().st_size / 1024**2:.2f} MiB)")
    print(f"Files: {len(files)} | Uncompressed: {folder_size / 1024**2:.2f} MiB")
    print("Preview locally with:")
    print(f"  python3 -m http.server 8000 --directory {STAGE}")


if __name__ == "__main__":
    main()
