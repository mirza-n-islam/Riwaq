"""Turns the design canvas source into the window's index.html, riwaq.css and the files in modules/.

A line such as `//== themes` in the script starts a new module. The desktop and the phone share the first four:
library (the wallpapers), themes (colors and tokens), texts (ayat and hadith) and choices (what suits what).

Usage: python3 tools/ui.py <design folder that holds Main.dc.html, Android.dc.html and riwaq.css>
"""
import re, sys, pathlib
src, root = pathlib.Path(sys.argv[1]), pathlib.Path(__file__).parent.parent

CSP = """<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; font-src 'self'; img-src 'self' data:">"""
PHONE = """
/* on a phone: fill the screen and keep clear of the system bars */
html,body,#root{height:100%;overflow:hidden;-webkit-tap-highlight-color:transparent;-webkit-user-select:none;user-select:none}
input{-webkit-user-select:text;user-select:text}
.ph .field input{outline:none}
.ph{width:100%;height:100vh}
.ph .scr{padding-top:calc(var(--bar-top,24px) + 18px);overscroll-behavior:contain}
.bn{padding-bottom:calc(var(--bar-bottom,16px) + 8px)}
.snap section,.pm{height:100vh}
.pm{padding:calc(var(--bar-top,24px) + 14px) 20px calc(var(--bar-bottom,16px) + 18px)}
.ph .sheet{padding-bottom:calc(var(--bar-bottom,16px) + 16px)}
.ph [style*="top:48px"]{top:calc(var(--bar-top,24px) + 14px)!important}
.ph [style*="bottom:38px"]{bottom:calc(var(--bar-bottom,16px) + 18px)!important}
@media (min-width:600px){.ph .scr>*{width:100%;max-width:640px;align-self:center}}
"""


def make(page, ui, extra):
    page = (src / page).read_text()
    view = re.search(r"</helmet>(.*)</x-dc>", page, re.S)[1]
    view = re.sub(r"<(/?)(select|option)\b", r"<\1x-\2", view)
    view = re.sub(r"\n+", "\n", view)
    script = re.search(r"data-dc-script[^>]*>(.*?)</script>", page, re.S)[1]
    script = re.sub(r"\\u([0-9a-f]{4})", lambda m: chr(int(m[1], 16)) if int(m[1], 16) > 0x7F and not 0xD800 <= int(m[1], 16) < 0xE000 else m[0], script)
    assert "./img/" in script and "_blob" not in script, "build the design with LOCAL=1 first"
    names, bodies = zip(*re.findall(r"^//== (\w+)\n(.*?)(?=^//== |\Z)", script.strip() + "\n", re.S | re.M))
    (ui / "modules").mkdir(exist_ok=True)
    for name, body in zip(names, bodies):
        (ui / "modules" / f"{name}.js").write_text("'use strict';\n" + body)
    (ui / "index.html").write_text(f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, viewport-fit=cover">{extra and CSP}
<title>Riwaq</title>
<link rel="stylesheet" href="fonts/fonts.css">
<link rel="stylesheet" href="riwaq.css">
</head>
<body data-modules="{" ".join(f"modules/{n}.js" for n in names)}">
<div id="root"></div>
<template id="view">{view}</template>
<script src="host.js"></script>
</body>
</html>
""")
    (ui / "riwaq.css").write_text("body{margin:0;background:#0b2520}\n" + (src / "riwaq.css").read_text() + extra)


make("Main.dc.html", root / "crates/desktop/ui", "")
make("Android.dc.html", root / "android/app/src/main/assets/ui", PHONE)
