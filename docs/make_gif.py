#!/usr/bin/env python3
"""Convert headless PPM frames (cargo run --bin gif) into docs/demo.gif."""
import glob
import sys

from PIL import Image

src = sys.argv[1] if len(sys.argv) > 1 else "frames"
out = sys.argv[2] if len(sys.argv) > 2 else "docs/demo.gif"
files = sorted(glob.glob(f"{src}/frame_*.ppm"))
frames = [Image.open(f).convert("P", palette=Image.ADAPTIVE, colors=128) for f in files]
frames[0].save(
    out,
    save_all=True,
    append_images=frames[1:],
    duration=50,
    loop=0,
    optimize=True,
)
print(f"wrote {out} from {len(frames)} frames")
