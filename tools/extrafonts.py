"""Makes the fonts people can choose: Scheherazade New, Hind Siliguri, Noto Serif Bengali, EB Garamond and Figtree.

Run it from the root of the repository. All of them are under the SIL Open Font License. Scheherazade New has a reserved
name, so it is copied as it is and only packed for the window. The others are cut down to one weight and the letters in use.
"""
import io, pathlib, subprocess
from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont as instance

BASE = "https://raw.githubusercontent.com/google/fonts/main/ofl/"
OUT, WEB = pathlib.Path("content/fonts"), pathlib.Path("crates/desktop/ui/fonts")
LATIN = [*range(0x20, 0x180), *range(0x2010, 0x2015), 0x2018, 0x2019, 0x201C, 0x201D, 0x2026, 0x2BB, 0x2BC, 0x2BE, 0x2BF]
BANGLA = [*range(0x20, 0x40), 0x5B, 0x5D, 0x2013, 0x2014, 0x2018, 0x2019, 0x201C, 0x201D, 0x2026, 0x951, 0x952, 0x964, 0x965, *range(0x980, 0xA00), 0x200C, 0x200D, 0x25CC]
JOBS = [
    ("scheherazadenew/ScheherazadeNew-Regular.ttf", None, "ScheherazadeNew-Regular", None),
    ("hindsiliguri/HindSiliguri-Regular.ttf", None, "HindSiliguri-Regular", BANGLA),
    ("notoserifbengali/NotoSerifBengali%5Bwdth,wght%5D.ttf", dict(wght=400, wdth=100), "NotoSerifBengali-Regular", BANGLA),
    ("ebgaramond/EBGaramond%5Bwght%5D.ttf", dict(wght=400), "EBGaramond-Regular", LATIN),
    ("figtree/Figtree%5Bwght%5D.ttf", dict(wght=400), "Figtree-Regular", LATIN),
    ("figtree/Figtree%5Bwght%5D.ttf", dict(wght=600), "Figtree-SemiBold", LATIN),
]
for url, axes, name, letters in JOBS:
    data = subprocess.run(["curl", "-sfL", BASE + url], check=True, capture_output=True).stdout
    font = TTFont(io.BytesIO(data))
    if letters is None:
        (OUT / f"{name}.ttf").write_bytes(data)
    else:
        if axes:
            whole = io.BytesIO()
            instance(font, axes).save(whole)
            font = TTFont(io.BytesIO(whole.getvalue()))
            font["OS/2"].usWeightClass = axes["wght"]
        s = subset.Subsetter(subset.Options(layout_features=["*"], name_IDs=["*"], notdef_outline=True))
        s.populate(unicodes=letters)
        s.subset(font)
        font.save(OUT / f"{name}.ttf")
    if not name.startswith("Figtree"):
        font.flavor = "woff2"
        font.save(WEB / f"{name.split('-')[0]}.woff2")
    print(name, len(font.getBestCmap()))
