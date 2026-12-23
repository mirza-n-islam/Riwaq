"""Makes the small web fonts for the window from the Google Fonts originals (all under the SIL Open Font License)."""
import io, os, subprocess
from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont as instance
BASE = "https://raw.githubusercontent.com/google/fonts/main/ofl/"
OUT = os.path.join(os.path.dirname(__file__), "../crates/desktop/ui/fonts")
LATIN = [*range(0x20, 0x250), *range(0x2000, 0x2070), 0x20AC, 0x2212, 0xFDFA, 0xFDFB]
ARABIC = [0x20, 0x28, 0x29, 0x2E, 0x3A, *range(0x600, 0x700), *range(0x750, 0x780), *range(0x8A0, 0x900), *range(0x200C, 0x2010), *range(0xFB50, 0xFE00), *range(0xFE70, 0xFF00)]
FONTS = [  # file, family, source, axes, weights, letters
    ("Inter", "Inter", "inter/Inter%5Bopsz,wght%5D.ttf", {"opsz": 14, "wght": (400, 600)}, "400 600", LATIN),
    ("Figtree", "Figtree", "figtree/Figtree%5Bwght%5D.ttf", {"wght": (400, 600)}, "400 600", LATIN),
    ("PlayfairDisplay", "Playfair Display", "playfairdisplay/PlayfairDisplay%5Bwght%5D.ttf", {"wght": (400, 500)}, "400 500", LATIN),
    ("NotoSansArabic", "Noto Sans Arabic", "notosansarabic/NotoSansArabic%5Bwdth,wght%5D.ttf", {"wdth": 100, "wght": (400, 500)}, "400 500", ARABIC),
    ("AmiriQuran", "Amiri Quran", "amiriquran/AmiriQuran-Regular.ttf", None, "400", ARABIC),
]
os.makedirs(OUT, exist_ok=True)
css = ""
for file, family, url, axes, weights, letters in FONTS:
    font = TTFont(io.BytesIO(subprocess.run(["curl", "-sfL", BASE + url], check=True, capture_output=True).stdout))
    if axes:
        whole = io.BytesIO()
        instance(font, axes).save(whole)  # write it out once so every letter has its variation data
        font = TTFont(io.BytesIO(whole.getvalue()))
    s = subset.Subsetter(subset.Options(layout_features=["*"]))
    s.populate(unicodes=letters)
    s.subset(font)
    font.flavor = "woff2"
    font.save(f"{OUT}/{file}.woff2")
    css += f"@font-face{{font-family:'{family}';font-weight:{weights};font-display:block;src:url({file}.woff2) format('woff2')}}\n"
open(f"{OUT}/fonts.css", "w").write(css)
