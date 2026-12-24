#!/usr/bin/env python3
"""Builds content/texts.json, calendar.json and library.json from the pinned files in content/sources.

No religious text is typed here. The short phrases below only say where a part begins and ends;
the words that are shown are always sliced from the source, character for character.

    python3 tools/texts.py           write the three files
    python3 tools/texts.py --check   fail if a file differs, or if a text is not in its source
"""
import json, pathlib, re, sys, unicodedata

ROOT = pathlib.Path(__file__).resolve().parent.parent / 'content'
SRC = ROOT / 'sources'


def verses(name):
    rows = [l.split('|', 2) for l in (SRC / name).read_text('utf-8').splitlines() if re.match(r'\d+\|\d+\|', l)]
    return {(int(s), int(a)): t for s, a, t in rows}


ARABIC = verses('quran-arabic-tanzil.txt')
PICKTHALL = verses('quran-english-pickthall.txt')
ENGLISH, BANGLA = ({(v['sura'], v['aya']): v for v in json.loads((SRC / f'quran-{l}-rowwad.json').read_text('utf-8'))} for l in ('english', 'bangla'))
HADITH = json.loads((SRC / 'hadith-hadeethenc.json').read_text('utf-8'))
PAUSE = ' \u06d6\u06d7\u06d8\u06da\u06db'
NAMES = {7:'Al-A‘raf',21:'Al-Anbiya',9:'At-Tawbah',33:'Al-Ahzab',89:'Al-Fajr',25:'Al-Furqan',14:'Ibrahim',58:'Al-Mujadila',96:'Al-‘Alaq',5:'Al-Ma’idah',22:'Al-Hajj',62:'Al-Jumu‘ah',97:'Al-Qadr',2:'Al-Baqarah',3:'Ali ‘Imran',4:'An-Nisa',10:'Yunus',12:'Yusuf',13:'Ar-Ra’d',16:'An-Nahl',20:'Taha',29:'Al-‘Ankabut',39:'Az-Zumar',41:'Fussilat',50:'Qaf',55:'Ar-Rahman',65:'At-Talaq',78:'An-Naba',93:'Ad-Duhaa',94:'Ash-Sharh',28:'Al-Qasas'}


def bare(word):
    """Letters only, for finding a phrase. Never shown."""
    same = {'ٱ': 'ا', 'أ': 'ا', 'إ': 'ا', 'آ': 'ا', 'ى': 'ي', 'ـ': ''}
    return ''.join(same.get(c, c) for c in unicodedata.normalize('NFC', word) if unicodedata.category(c) not in ('Mn', 'Lm', 'Cf') and c not in '،.')


def part(text, ends):
    """The slice of `text` from the first phrase to the last one, untouched."""
    words = [(m.start(), m.end(), bare(m[0])) for m in re.finditer(r'\S+', text)]
    words = [w for w in words if w[2]]
    first, last = ([bare(w) for w in e.split()] for e in ends)
    keys = [w[2] for w in words]
    i = next(i for i in range(len(keys)) if keys[i:i + len(first)] == first)
    j = next(j for j in range(i, len(keys)) if keys[j:j + len(last)] == last)
    return text[words[i][0]:words[j + len(last) - 1][1]]


def between(text, ends):
    """Like `part`, for English and Bangla, where a phrase may begin or end inside a word."""
    def at(phrase, start):
        want = unicodedata.normalize('NFC', phrase)
        for i in range(start, len(text)):
            for n in range(len(phrase) - 3, len(phrase) + 6):
                if text[i] == phrase[0] and unicodedata.normalize('NFC', text[i:i + n]) == want:
                    return i, i + n
        raise ValueError(phrase)
    i, k = at(ends[0], 0)
    k = at(ends[1], i)[1]
    return text[i:k + (text[k:k + 1] == '।')]


def curl(t):
    """Typographic quotation marks for the English; the words stay the same."""
    t = re.sub(r'(^|[\s(\[])"', r'\1“', t.strip()).replace('"', '”').replace("'", '’')
    return t[0].upper() + t[1:]


def rowwad(book, span, ends):
    """The words of QuranEnc.com as published, and the footnotes that belong to them."""
    t = ' '.join(book[v]['translation'].strip() for v in span)
    t = between(t, ends) if ends else t
    notes = [n.strip() for v in span for n in re.split(r'\n\s*(?=\[)', book[v]['footnotes'].strip()) if n and n[:3] in t]
    assert len({n[:3] for n in notes}) == len(notes), span
    return t, ' '.join(notes)


def ay(sura, first, last=None, ar=None, en=None, pk=None, bn=None):
    last = last or first
    span = range(first, last + 1)
    arabic = [ARABIC[sura, i] for i in span]
    if (sura, first) not in ((1, 1), (27, 30)) and first == 1:
        # Tanzil prints the opening basmala on the line of verse 1; it is not part of that verse
        words = arabic[0].split(' ')
        assert [bare(w) for w in words[:4]] == 'بسم الله الرحمن الرحيم'.split()
        arabic[0] = ' '.join(words[4:])
    a = part(arabic[0], ar).rstrip(PAUSE) if ar else arabic[0] if last == first else ' '.join(
        t + ' ۝' + ''.join(chr(0x660 + int(c)) for c in str(i)) for t, i in zip(arabic, span))
    e = '. '.join(PICKTHALL[sura, i] for i in span)
    e = curl(between(e, pk) if pk else e)
    if e.count('“') > e.count('”'):
        e += '.”' if e[-1] not in '.!?' else '”'
    elif e[-1] not in '.!?”':
        e += '?' if (sura, first) == (55, 13) else '.'
    verse = [(sura, i) for i in span]
    n, note = rowwad(ENGLISH, verse, en)
    b, bnote = rowwad(BANGLA, verse, bn)
    cut = ', part of the ayah' if ar else ''
    by = 'Translation of the meanings by '
    t = dict(k='Ayah', ar=a, en=n, pk=e, bn=b, ref=f'{NAMES[sura]} {sura}:{first}' + (f'–{last}' if last != first else ''),
             src=by + 'Rowwad Translation Center 1.0.22, QuranEnc.com' + cut, srcp=by + 'Pickthall' + cut, srcb=by + 'Rowwad Translation Center 1.1.4, QuranEnc.com' + cut)
    if note:
        t['ne'] = note
    if bnote:
        t['nb'] = bnote
    if ar:
        t['p'] = 'part of the ayah'
    return t


def hd(i, ref, narrator, ar=None, en=None, bn=None, note=None):
    """The words of the Prophet as HadeethEnc.com publishes them."""
    d = HADITH[i]

    def said(text, ends, o, c, cutter):
        """The quoted words, or the part of them between two phrases."""
        for quote in re.split(re.escape(o), text)[1:]:
            quote = quote.split(c)[0]
            if not ends:
                return quote.strip()
            try:
                return cutter(quote, ends).strip()
            except (StopIteration, ValueError):
                pass
        raise ValueError(ref)
    a = said(d['ar']['hadeeth'], ar, '«', '»', part).rstrip('،')
    e = curl(said(d['en']['hadeeth'], en, '"', '"', between).rstrip(','))
    grade = {'Authentic': 'Sahih', 'Good': 'Hasan'}[d['en']['grade'].replace(' hadith', '')]
    cut = bool(ar or en or bn) or d['ar']['hadeeth'].count('«') > 1 or i == '10108'
    t = dict(k='Hadith', ar=a, en='“' + e + ('' if e[-1] in '.!?' else '.') + '”', ref=ref,
             src=f'Narrated by {narrator}' + (', excerpt' if cut else '') + ', HadeethEnc.com', gr=grade)
    if bn is not False:
        # 4961 has a quotation inside single marks, and the marks of ‘Arsh look the same
        t['bn'] = '‘' + between(d['bn']['hadeeth'], bn) + '’' if i == '4961' else '“' + said(d['bn']['hadeeth'], bn, '“', '”', between) + '”'
    if cut:
        t['p'] = 'excerpt'
    if note:
        t['n'] = note
    return t


# The moods, then the days of the Islamic calendar, then the topics of the Reflection Library.
R=dict(
Grateful=[ay(16,18),ay(2,152),hd('3298','Sahih Muslim 2999','Suhayb')],
Anxious=[ay(13,28),ay(65,3,ar=('وَمَن يَتَوَكَّلۡ','حَسۡبُهُۥٓ'),en=('Whoever puts his','sufficient for him.'),pk=('whosoever putteth','suffice him'),bn=('যে আল্লাহর ওপর','যথেষ্ট')),hd('4721','Jami‘ at-Tirmidhi 2344','‘Umar ibn al-Khattab')],
Sad=[ay(94,5,6),ay(12,86),hd('3701','Sahih al-Bukhari 5641','Abu Sa‘id al-Khudri and Abu Hurayrah')],
Lonely=[ay(2,186,ar=('وَإِذَا سَأَلَكَ','دَعَانِ'),en=('When My slaves','calls upon Me'),pk=('And when My','crieth unto Me'),bn=('আর যখন','সাড়া দেই')),ay(50,16)],
Angry=[ay(3,134),ay(41,34),hd('5351','Sahih al-Bukhari 6114','Abu Hurayrah')],
Regretful=[ay(39,53),ay(4,110),hd('4808','Sahih al-Bukhari 6307','Abu Hurayrah')],
Tired=[ay(2,286,ar=('لَا يُكَلِّفُ','وُسۡعَهَا'),en=('Allah does not burden','its capacity.'),pk=('Allah tasketh','its scope'),bn=('আল্লাহ কখনোই','দেন না')),ay(78,9),hd('5845','Sahih al-Bukhari 43','‘A’ishah',('عليكم','تَمَلُّوا'),('Do (good)','doing good deeds)'),('তোমরা সাধ্যমত','ক্লান্ত হয়ে পড়'))],
Hopeful=[ay(93,4,5),hd('4961','Sahih Muslim 2751','Abu Hurayrah',None,None,('আল্লাহ যখন','জয়ী হবে।”'))],
Joyful=[ay(10,58),ay(55,13),hd('5348','Sahih Muslim 2626','Abu Dharr')],
Focused=[ay(29,69),ay(20,114,ar=('وَقُل رَّبِّ','عِلۡمٗا'),en=('and say, “My Lord','in knowledge.”'),pk=('say: My Lord','in knowledge'),bn=('বলো, ','দিন।’')),hd('5449','Sahih al-Bukhari 6412','Ibn ‘Abbas')])
# texts that name the day itself, for the Islamic calendar
C=dict(
ramadan=[ay(2,185,ar=('شَهۡرُ رَمَضَانَ','وَٱلۡفُرۡقَانِ'),en=('Ramadān is','right and wrong.'),pk=('The month of','right and wrong)'),bn=('রামাদান মাস','পার্থক্যকারীরূপে')),ay(2,183),hd('10107','Sahih Muslim 1079','Abu Hurayrah')],
lastten=[ay(97,3),hd('4202','Sahih al-Bukhari 35','Abu Hurayrah')],
dhulhijja=[hd('6255','Sunan Abi Dawud 2438','Ibn ‘Abbas',('ما مِنْ','الأيام'),None,('এমন কোন','প্রিয় হবে'),note='“These days” are the first ten days of Dhul-Hijjah.'),ay(22,27)],
arafah=[ay(5,3,ar=('ٱلۡيَوۡمَ أَكۡمَلۡتُ','دِينٗا'),en=('Today I have perfected','as your religion.'),pk=('This day have I','al-Islam'),bn=('আজ আমি তোমাদের','পছন্দ করলাম')),hd('8288','Sahih Muslim 1348','‘A’ishah')],
eidadha=[ay(22,37,ar=('كَذَٰلِكَ سَخَّرَهَا','هَدَىٰكُمۡ'),en=('This is how He','guided you.'),pk=('Thus have We','guided you'),bn=('এভাবেই তিনি','হিদায়াত দান করেছেন'))],
ashura=[hd('6217','Sahih Muslim 1134','Ibn ‘Abbas')],
white=[hd('10108','Jami‘ at-Tirmidhi 761','Abu Dharr')],
jumuah=[ay(62,9),ay(62,10),hd('5433','Sahih Muslim 857','Abu Hurayrah',('مَنْ تَوَضَّأَ','أَيَّامٍ'),('He who performs','three more days'),('যে ব্যক্তি সুন্দরভাবে','দেওয়া হয়'))])
F=lambda ref:next(z for v in R.values() for z in v if z['ref']==ref)
L={
'Gratitude':[ay(14,7,ar=('لَئِن شَكَرۡتُمۡ','لَأَزِيدَنَّكُمۡ'),en=('If you are grateful','you more'),pk=('If ye give','you more'),bn=('যদি তোমরা (নি‘আমতসমূহের)','বাড়িয়ে দিবো')),F('An-Nahl 16:18'),F('Al-Baqarah 2:152'),F('Sahih Muslim 2999'),hd('66255','Sunan Abi Dawud 4811','Abu Hurayrah')],
'Patience':[ay(2,153),ay(39,10,ar=('إِنَّمَا يُوَفَّى','حِسَابٖ'),en=('Only those who','without measure.'),pk=('Verily the steadfast','without stint'),bn=('নিশ্চয় ধৈর্যশীলদেরকে','দেয়া হবে')),F('Ash-Sharh 94:5–6'),F('Yusuf 12:86'),F('Sahih al-Bukhari 5641')],
'Hope':[F('Ad-Duhaa 93:4–5'),F('Al-Baqarah 2:286'),F('Al-Baqarah 2:186')],
'Forgiveness':[F('Az-Zumar 39:53'),F('An-Nisa 4:110'),ay(3,135),F('Sahih al-Bukhari 6307')],
'Mercy':[ay(21,107),F('Sahih Muslim 2751'),hd('5439','Sahih Muslim 2319','Jarir ibn ‘Abdullah')],
'Trust in Allah':[F('At-Talaq 65:3'),ay(33,3),ay(9,51),F('Jami‘ at-Tirmidhi 2344')],
'Peace':[F('Ar-Ra’d 13:28'),ay(10,62),ay(89,27,28),ay(25,63),hd('5507','Sahih al-Bukhari 6406','Abu Hurayrah',bn=False)],
'Knowledge':[F('Taha 20:114'),ay(39,9,ar=('هَلۡ يَسۡتَوِي','لَا يَعۡلَمُونَ'),en=('Are those who','do not know?'),pk=('Are those who','know not?'),bn=('যারা জানে আর','সমান?')),ay(58,11,ar=('يَرۡفَعِ ٱللَّهُ','دَرَجَٰتٖ'),en=('Allah will raise in','given knowledge.'),pk=('Allah will exalt','high ranks'),bn=('আল্লাহ তোমাদের মধ্যে যারা','উন্নীত করবেন')),ay(96,1),hd('5518','Sahih al-Bukhari 71','Mu‘awiyah',('مَنْ يُرِدِ','الدِّينِ'),('When Allah intends','of the religion'),('আল্লাহ তা‘আলা যার','দান করেন'))]}

def check(files):
    """Every shown text must be a run of characters in its pinned source."""
    ar = {k: v for k, v in ARABIC.items()}
    bangla, english = (' '.join(v['translation'].strip() for v in b.values()) for b in (BANGLA, ENGLISH))
    pickthall = curl('x' + '. '.join(PICKTHALL.values())).lower()
    seen = {}
    for name, groups in files.items():
        for t in (t for g in groups.values() for t in g):
            where = f"{name}: {t['ref']}"
            assert seen.setdefault(t['ref'], t) == t, where + ' has two versions'
            if t['k'] == 'Ayah':
                s, a = map(int, re.search(r'(\d+):(\d+)', t['ref']).groups())
                runs = [r.strip() for r in re.split('۝[٠-٩]+', t['ar']) if r.strip()]
                for i, r in enumerate(runs):
                    assert r in ar[s, a + i], where + ': Arabic'
                assert t['bn'] in bangla, where + ': Bangla'
                assert ('[' in t['bn']) == ('nb' in t), where + ': Bangla note'
                assert t['en'] in english, where + ': English'
                assert ('[1]' in t['en'] or '[2]' in t['en']) == ('ne' in t), where + ': English note'
                assert t['pk'].rstrip('.?”').lower() in pickthall, where + ': Pickthall'
                assert (t['ar'] in ar.values() or len(runs) > 1 or a == 1) != ('p' in t), where + ': part'
            else:
                h = next((h for h in HADITH.values() if t['ar'] in h['ar']['hadeeth']), None)
                assert h, where + ': Arabic'
                assert t['en'][1:].rstrip('.”').lower() in curl('x' + h['en']['hadeeth']).lower(), where + ': English'
                assert 'bn' not in t or t['bn'][1:-1] in h['bn']['hadeeth'], where + ': Bangla'
                assert t['gr'] in ('Sahih', 'Hasan'), where + ': grade'
    return len(seen)


files = {'texts.json': R, 'calendar.json': C, 'library.json': L}
n = check(files)
for name, d in files.items():
    out = json.dumps(d, ensure_ascii=False, indent=1) + '\n'
    if '--check' in sys.argv:
        assert (ROOT / name).read_text('utf-8') == out, name + ' is not what tools/texts.py builds'
    else:
        (ROOT / name).write_text(out, 'utf-8')
print(f'{n} texts, each one found in its source')
