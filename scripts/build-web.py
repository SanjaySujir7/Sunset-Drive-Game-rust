#!/usr/bin/env python3
"""Build an offline-capable static web package using the locked Cargo loader."""
import json
from pathlib import Path
import shutil
import subprocess

ROOT = Path(__file__).resolve().parent.parent
subprocess.run(
    ["cargo", "build", "--locked", "--release", "--target", "wasm32-unknown-unknown"],
    cwd=ROOT, check=True,
)
metadata = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--locked", "--format-version", "1"],
    cwd=ROOT, text=True,
))
target = Path(metadata["target_directory"])
out = target / "web"
out.mkdir(parents=True, exist_ok=True)
for source in (ROOT / "web").iterdir():
    if source.is_file():
        shutil.copy2(source, out / source.name)
shutil.copy2(target / "wasm32-unknown-unknown/release/sunset_drive.wasm", out)
fonts = out / "fonts"
fonts.mkdir(exist_ok=True)
for name in ["BarlowCondensed-ExtraBoldItalic.ttf", "BarlowCondensed-SemiBold.ttf"]:
    shutil.copy2(ROOT / "src" / name, fonts / name)
packages = {p["name"]: Path(p["manifest_path"]).parent for p in metadata["packages"]}
shutil.copy2(packages["macroquad"] / "js/mq_js_bundle.js", out)
licenses = out / "licenses"
licenses.mkdir(exist_ok=True)
for name in ["macroquad", "miniquad"]:
    for license_file in packages[name].glob("LICENSE*"):
        shutil.copy2(license_file, licenses / (name + "-" + license_file.name))
shutil.copy2(ROOT / "src/BarlowCondensed-OFL.txt", licenses)
shutil.copy2(ROOT / "src/EngineLoop-CC0.txt", licenses)
size = (out / "sunset_drive.wasm").stat().st_size / 1024**2
print(f"\nWeb build: {out}\nWASM: {size:.2f} MiB")
print("Serve with: python3 -m http.server 8000 --directory target/web")
