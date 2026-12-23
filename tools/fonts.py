"""Cuts the variable fonts down to the weights and letters the wallpaper service writes."""
import sys
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont as inst
from fontTools import subset
src, out = sys.argv[1], sys.argv[2]
LATIN = [*range(0x20, 0x180), 0x2010, 0x2011, 0x2012, 0x2013, 0x2014, 0x2018, 0x2019, 0x201C, 0x201D, 0x2026, 0x02BB, 0x02BC, 0x02BF, 0x02BE]
ARABIC = [0x20, 0x28, 0x29, 0x2E, 0x3A, 0xAB, 0xBB, *range(0x600, 0x700), 0x200C, 0x200D, 0x200E, 0x200F, *range(0x8A0, 0x900), 0xFDF0, 0xFDF1, 0xFDF2, 0xFDFA, 0xFDFB]
JOBS = [("Inter", "Inter-Regular", dict(wght=400, opsz=14), LATIN, 400), ("Inter", "Inter-SemiBold", dict(wght=600, opsz=14), LATIN, 600),
        ("PlayfairDisplay", "PlayfairDisplay-Regular", dict(wght=400), LATIN, 400), ("NotoSansArabic", "NotoSansArabic-Regular", dict(wght=400, wdth=100), ARABIC, 400)]
for a, b, loc, chars, weight in JOBS:
    f = inst(TTFont(f"{src}/{a}.ttf"), loc)
    f["OS/2"].usWeightClass = weight
    if a == "PlayfairDisplay":  # full-height figures for the clock
        sub = {}
        for fr in f["GSUB"].table.FeatureList.FeatureRecord:
            if fr.FeatureTag == "lnum":
                for i in fr.Feature.LookupListIndex:
                    for st in f["GSUB"].table.LookupList.Lookup[i].SubTable:
                        sub.update(getattr(st, "ExtSubTable", st).mapping)
        for t in f["cmap"].tables:
            for c in range(0x30, 0x3A):
                if c in t.cmap: t.cmap[c] = sub.get(t.cmap[c], t.cmap[c])
    o = subset.Options(layout_features=["*"], name_IDs=["*"], notdef_outline=True)
    s = subset.Subsetter(o); s.populate(unicodes=chars); s.subset(f)
    f.save(f"{out}/{b}.ttf"); print(b, len(chars))
