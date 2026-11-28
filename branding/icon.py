"""aMess icon: a white geometric 'a' on a vibrant cyan-to-blue-to-violet gradient,
in Apple's rounded square, drawn per size: a shadow when large, a bigger 'a'
and less margin when small.

    python3 branding/icon.py OUT_DIR   # icon-16.svg ... icon-1024.svg

Render each SVG at its own size (Chrome headless keeps the transparency:
--headless=new --force-device-scale-factor=1 --default-background-color=00000000
--window-size=N,N --screenshot=icon-N.png), copy icon-1024.png to app-icon.png
and run `npx tauri icon app-icon.png -o <dir>` for icon.ico and the Square*/Store
logos, then replace 32x32, 64x64, 128x128, 128x128@2x and icon.png (512) with
the per-size renders.

    python3 branding/icon.py --themes OUT_DIR   # zalo-256.svg ... teams-512.svg

The icons the app shows while it runs with the Zalo, WhatsApp or Teams theme (see
icon.rs): that app's own logo (brands/) with aMess's icon as a badge in the
corner, at 512 for the Dock and 256 for the window and tray. Render them as above
into src-tauri/icons/themes/."""
import math, pathlib, re, sys

def superellipse(cx, cy, w, h, n, steps=720):
    pts = []
    for i in range(steps):
        t = 2 * math.pi * i / steps
        c, s = math.cos(t), math.sin(t)
        pts.append(f"{cx + (w/2) * math.copysign(abs(c) ** (2/n), c):.2f},{cy + (h/2) * math.copysign(abs(s) ** (2/n), s):.2f}")
    return "M" + " L".join(pts) + " Z"

SQUIRCLE = superellipse(512, 512, 824, 824, 5.0)

# Geometric single-story 'a': circular bowl + right vertical stem, optically centred.
A_BOWL_CX, A_BOWL_CY, A_BOWL_R = 0, 0, 96
A_STEM = "M96,-96 V96"
# Classic Messenger radial gradient: vivid blue (bottom-left) -> purple -> hot pink -> coral (top-right).
INK = [("0", "#0099FF"), ("0.61", "#A033FF"), ("0.93", "#FF5280"), ("1", "#FF7061")]

def gradient(id_):
    stops = "".join(f'<stop offset="{o}" stop-color="{c}"/>' for o, c in INK)
    return f'<radialGradient id="{id_}" gradientUnits="userSpaceOnUse" cx="220" cy="920" r="980">{stops}</radialGradient>'

def svg(size):
    small = size <= 32
    square = superellipse(512, 512, 920, 920, 5.0) if small else SQUIRCLE
    scale, stroke = (1.68, 62) if small else (1.52, 56)
    shadow = "" if small else f'''<filter id="iconshadow" filterUnits="userSpaceOnUse" x="0" y="0" width="1024" height="1024"><feDropShadow dx="0" dy="8" stdDeviation="{8 if size >= 256 else 5}" flood-color="#000" flood-opacity="0.3"/></filter>'''
    return f'''<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="0 0 1024 1024">
<defs>
  {gradient("ink")}
  <radialGradient id="toplight" cx="0.5" cy="-0.1" r="0.8"><stop offset="0" stop-color="#FFFFFF" stop-opacity="0.22"/><stop offset="1" stop-color="#FFFFFF" stop-opacity="0"/></radialGradient>
  <clipPath id="body"><path d="{square}"/></clipPath>
  {shadow}
</defs>
<g {'' if small else 'filter="url(#iconshadow)"'}><path d="{square}" fill="url(#ink)"/></g>
<g clip-path="url(#body)"><rect width="1024" height="1024" fill="url(#toplight)"/></g>
<g transform="translate(512,512) scale({scale})" fill="none" stroke="#FFFFFF" stroke-linecap="round" stroke-linejoin="round" stroke-width="{stroke}">
  <circle cx="{A_BOWL_CX}" cy="{A_BOWL_CY}" r="{A_BOWL_R}"/><path d="{A_STEM}"/>
</g>
</svg>'''

BRANDS = pathlib.Path(__file__).parent / "brands"

def inner(svg_text):
    """What is inside an SVG's outer <svg> element."""
    return svg_text[svg_text.index(">", svg_text.index("<svg")) + 1:svg_text.rindex("</svg>")]

def brand(name):
    """The brand's logo, drawn in the icon's 1024 square like fMess's own."""
    logo = (BRANDS / f"{name}.svg").read_text()
    if name == "zalo":
        # Zalo's logo is its whole app icon, a rounded square (50 units).
        return f'<g filter="url(#logoshadow)"><g transform="translate(100,100) scale({824 / 50})">{inner(logo)}</g></g>'
    if name == "teams":
        # Teams' logo alone (20 units from 2,2), on a white square as its app shows it.
        return f'''<g filter="url(#logoshadow)"><path d="{SQUIRCLE}" fill="#ffffff"/></g>
<g transform="translate(176,176) scale(28)">{inner(logo)}</g>'''
    if name == "telegram":
        # Telegram's paper plane (100x100) on Telegram's sky-blue gradient squircle.
        return f'''<g filter="url(#logoshadow)"><path d="{SQUIRCLE}" fill="url(#tg)"/></g>
<g transform="translate(194,218) scale(6.0)">{inner(logo)}</g>'''
    if name == "discord":
        # Discord's Clyde mark (127.14x96.36) on Discord Blurple squircle.
        return f'''<g filter="url(#logoshadow)"><path d="{SQUIRCLE}" fill="url(#dc)"/></g>
<g transform="translate(216,288) scale(4.66)">{inner(logo)}</g>'''
    if name == "imessage":
        # Apple Messages solid white speech bubble (100x100) on vibrant green squircle.
        return f'''<g filter="url(#logoshadow)"><path d="{SQUIRCLE}" fill="url(#im)"/></g>
<g transform="translate(192,202) scale(6.4)">{inner(logo)}</g>'''
    # WhatsApp's is the bubble alone: on a green square, as its app shows it,
    # without the logo's grey shadow (filter a) or the path drawn under the
    # same one again (its gradient isn't in the file).
    paths = [p for p in re.findall(r"<path[^>]*/>", logo) if 'filter="url(#a)"' not in p and "linearGradient1780" not in p]
    defs = re.search(r"<defs>.*?</defs>", logo).group(0)
    return f'''<g filter="url(#logoshadow)"><path d="{SQUIRCLE}" fill="url(#wa)"/></g>
{defs}<g transform="translate({512 - 87.2 * 3.6:.1f},{512 - 87.2 * 3.6:.1f}) scale(3.6)">{"".join(paths)}</g>'''

def themed(size, name):
    """A brand's logo with fMess's icon as a badge on its bottom right corner."""
    badge = inner(svg(64))
    return f'''<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="0 0 1024 1024">
<defs>
  <filter id="logoshadow" filterUnits="userSpaceOnUse" x="0" y="0" width="1024" height="1024"><feDropShadow dx="0" dy="8" stdDeviation="8" flood-color="#000" flood-opacity="0.35"/></filter>
  <linearGradient id="wa" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#5FE07A"/><stop offset="1" stop-color="#1FAF4B"/></linearGradient>
  <linearGradient id="tg" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#37AEE2"/><stop offset="1" stop-color="#1E96C8"/></linearGradient>
  <linearGradient id="dc" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#6A76FF"/><stop offset="1" stop-color="#5865F2"/></linearGradient>
  <linearGradient id="im" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#65F278"/><stop offset="1" stop-color="#1FCE37"/></linearGradient>
</defs>
{brand(name)}
<g transform="translate(600,600) scale(0.41)">{badge}</g>
</svg>'''

if __name__ == "__main__":
    if sys.argv[1] == "--themes":
        out = pathlib.Path(sys.argv[2])
        for name in ("zalo", "whatsapp", "teams", "telegram", "discord", "imessage"):
            for size in (256, 512):
                (out / f"{name}-{size}.svg").write_text(themed(size, name))
        sys.exit()
    out = pathlib.Path(sys.argv[1])
    for size in (16, 32, 64, 128, 256, 512, 1024):
        (out / f"icon-{size}.svg").write_text(svg(size))
