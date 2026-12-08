"""Draws the Godri icon: rounded tile split Servo-orange / Chromium-teal, white G.
Writes app/assets/godri.ico and app/assets/godri-64.rgba (raw RGBA for the window icon)."""
import sys
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

ORANGE, TEAL = (232, 116, 59, 255), (79, 163, 165, 255)
out = Path(sys.argv[1])
S = 512
split = Image.new("RGBA", (S, S))
d = ImageDraw.Draw(split)
d.polygon([(0, 0), (S, 0), (0, S)], fill=ORANGE)
d.polygon([(S, 0), (S, S), (0, S)], fill=TEAL)
mask = Image.new("L", (S, S), 0)
ImageDraw.Draw(mask).rounded_rectangle([0, 0, S - 1, S - 1], radius=112, fill=255)
icon = Image.new("RGBA", (S, S), (0, 0, 0, 0))
icon.paste(split, (0, 0), mask)
font = ImageFont.truetype("C:/Windows/Fonts/segoeuib.ttf", 360)
ImageDraw.Draw(icon).text((S / 2, S / 2 + 8), "G", font=font, fill=(255, 255, 255, 255), anchor="mm")
out.mkdir(parents=True, exist_ok=True)
icon.save(out / "godri.ico", sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
(out / "godri-64.rgba").write_bytes(icon.resize((64, 64), Image.LANCZOS).tobytes())
icon.resize((256, 256), Image.LANCZOS).save(out / "godri.png")
