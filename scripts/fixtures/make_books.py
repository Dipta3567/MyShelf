"""Make fake EPUB and PDF books for testing MyShelf.

Uses only Python's standard library. The same --seed always gives the same files.

    python make_books.py --out ../testdata/lib10k --count 10000

SAFETY: this script writes only inside the project's "testdata" folder.
Any other path is refused before anything is created. It never deletes files.
"""

import argparse
import json
import os
import random
import struct
import sys
import time
import zipfile
import zlib
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

PROJECT = Path(__file__).resolve().parents[3]  # the folder that holds this project
TESTDATA = PROJECT / "testdata"

ADJ = "Silent Crimson Eternal Broken Golden Hidden Frozen Burning Distant Hollow Radiant Fallen Wandering Emerald Forgotten Savage".split()
NOUN = "Throne River Archive Garden Blade Lantern Kingdom Harbor Oracle Mountain Library Sparrow Empire Mirror Forest Compass".split()
PLACE = "Ashfall Verin Kaldor Mistral Orrin Selwyn Dorado Halcyon Tarn Ivory Nemora Quill Ravenna Solis Umber Wexley".split()
FIRST = "Mira Tomas Elena Victor Nadia Oscar Priya Rahim Sofia Daniel Lina Marcus Anika Felix Tara Joel".split()
LAST = "Hartwell Okafor Lindqvist Rahman Castellan Voss Demir Moreau Tanaka Iversen Chowdhury Falk Novak Sterling Aziz Brandt".split()
BN_TITLE = "নীল আকাশ,শেষ চিঠি,বৃষ্টির রাত,হারানো শহর,নদীর গান,অচেনা পথ,সোনার খাঁচা,মেঘের দেশ".split(",")
BN_AUTHOR = "রহিম উদ্দিন,সালমা খাতুন,কামাল হোসেন,নাসরিন আক্তার".split(",")
WORDS = ("the a of and in to was with under over before after quiet river stone light shadow door window road "
         "letter winter morning voice hand night city old small long walked turned waited opened carried remembered "
         "found lost held spoke listened followed crossed watched").split()
BN_WORDS = "আমি তুমি সে নদী পথ আকাশ রাত সকাল বৃষ্টি শহর গ্রাম বই চিঠি আলো ছায়া ক্ষণ জ্ঞান স্বপ্ন".split()
BN_DIGITS = str.maketrans("0123456789", "০১২৩৪৫৬৭৮৯")


def check_output(path):
    """Return the resolved path, or stop if it is not inside testdata."""
    full = Path(path).resolve()
    if full == TESTDATA or not full.is_relative_to(TESTDATA):
        raise SystemExit(f"REFUSED: {full} is not a folder inside {TESTDATA}. Nothing was written.")
    return full


# ---------------------------------------------------------------- building blocks

def png(width, height, seed):
    """A small two-colour patterned PNG. The seed decides colours and pattern."""
    r = random.Random(seed)
    a, b = bytes(r.randrange(256) for _ in range(3)), bytes(r.randrange(256) for _ in range(3))
    band, slant = r.randrange(12, 60), r.randrange(0, 3)
    rows = []
    for y in range(height):
        shift = (y * slant // 2) % (band * 2)
        line = (a * band + b * band) * (width // (band * 2) + 2)
        rows.append(b"\0" + line[shift * 3:(shift + width) * 3])

    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
    head = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", head) + chunk(b"IDAT", zlib.compress(b"".join(rows), 6)) + chunk(b"IEND", b"")


def paragraph(r, words, bangla):
    text = " ".join(r.choices(BN_WORDS if bangla else WORDS, k=words))
    return text + "।" if bangla else text.capitalize() + "."


def esc(s):
    return s.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


def chapter_name(n, bangla):
    return "অধ্যায় " + str(n).translate(BN_DIGITS) if bangla else f"Chapter {n}"


def write_epub(path, b):
    # Text depends on the novel and the chapter number, so two copies of one
    # novel share the text of the chapters that they both have.
    bangla = b["lang"] == "bn"
    fixed = (2024, 1, 1, 0, 0, 0)  # fixed time inside the zip, so output is repeatable
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED, compresslevel=1) as z:
        def add(name, data, stored=False):
            info = zipfile.ZipInfo(name, fixed)
            info.compress_type = zipfile.ZIP_STORED if stored else zipfile.ZIP_DEFLATED
            z.writestr(info, data)
        add("mimetype", "application/epub+zip", True)
        add("META-INF/container.xml", '<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>')
        add("OEBPS/cover.png", png(300, 450, b["cover"]), True)
        items, spine, nav = [], [], []
        for n in b["chapters"]:
            r = random.Random(f'{b["novel"]}/{b["translation"]}/{n}')
            body = "".join(f"<p>{paragraph(r, b['words'], bangla)}</p>" for _ in range(3))
            name = esc(chapter_name(n, bangla))
            add(f"OEBPS/c{n}.xhtml", f'<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>{name}</title></head><body><h1>{name}</h1>{body}</body></html>')
            items.append(f'<item id="c{n}" href="c{n}.xhtml" media-type="application/xhtml+xml"/>')
            spine.append(f'<itemref idref="c{n}"/>')
            nav.append(f'<li><a href="c{n}.xhtml">{name}</a></li>')
        if b["toc"]:
            add("OEBPS/nav.xhtml", '<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><head><title>Contents</title></head><body><nav epub:type="toc"><ol>' + "".join(nav) + "</ol></nav></body></html>")
            items.append('<item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>')
        if b.get("padding_mb"):
            # One big stored file makes a large book without slow compression.
            block = random.Random(b["novel"]).randbytes(1 << 20)
            info = zipfile.ZipInfo("OEBPS/big.bin", fixed)
            with z.open(info, "w", force_zip64=True) as out:
                for _ in range(b["padding_mb"]):
                    out.write(block)
            items.append('<item id="big" href="big.bin" media-type="application/octet-stream"/>')
        add("OEBPS/content.opf", '<?xml version="1.0" encoding="utf-8"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/">'
            f'<dc:identifier id="id">{b["identifier"]}</dc:identifier><dc:title>{esc(b["title"])}</dc:title><dc:creator>{esc(b["author"])}</dc:creator><dc:language>{b["lang"]}</dc:language>'
            '<meta property="dcterms:modified">2024-01-01T00:00:00Z</meta><meta name="cover" content="cover"/></metadata><manifest><item id="cover" href="cover.png" media-type="image/png" properties="cover-image"/>'
            + "".join(items) + "</manifest><spine>" + "".join(spine) + "</spine></package>")


def write_pdf(path, b):
    """A plain PDF: one page per chapter, optional outline, Helvetica text."""
    objs = [None, None, b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>"]

    def new(data):
        objs.append(data)
        return len(objs)

    def stream(data, extra=b""):
        packed = zlib.compress(data, 1)
        return b"<< /Length %d /Filter /FlateDecode %s>>\nstream\n" % (len(packed), extra) + packed + b"\nendstream"

    pages = []
    for n in b["chapters"]:
        r = random.Random(f'{b["novel"]}/{b["translation"]}/{n}')
        lines = [b"BT /F1 18 Tf 72 760 Td (Chapter %d) Tj /F1 11 Tf 0 -30 Td 14 TL" % n]
        words = " ".join(paragraph(r, b["words"], False) for _ in range(3)).split()
        for i in range(0, len(words), 13):
            lines.append(b"(" + " ".join(words[i:i + 13]).encode("ascii") + b") Tj T*")
        content = new(stream(b"\n".join(lines) + b"\nET"))
        pages.append(new(b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 842] /Contents %d 0 R /Resources << /Font << /F1 3 0 R >> >> >>" % content))
    if b.get("padding_mb"):
        block = random.Random(b["novel"]).randbytes(1 << 20) * b["padding_mb"]
        new(b"<< /Length %d >>\nstream\n" % len(block) + block + b"\nendstream")
    root_extra = b""
    if b["toc"]:
        first = len(objs) + 2  # the outline root comes first, then one entry per chapter
        root = new(b"<< /Type /Outlines /First %d 0 R /Last %d 0 R /Count %d >>" % (first, first + len(pages) - 1, len(pages)))
        for i, (n, page) in enumerate(zip(b["chapters"], pages)):
            link = b""
            if i:
                link += b"/Prev %d 0 R " % (first + i - 1)
            if i < len(pages) - 1:
                link += b"/Next %d 0 R " % (first + i + 1)
            new(b"<< /Title (Chapter %d) /Parent %d 0 R /Dest [%d 0 R /Fit] %s>>" % (n, root, page, link))
        root_extra = b"/Outlines %d 0 R " % root
    utf16 = lambda s: b"<" + (b"\xfe\xff" + s.encode("utf-16-be")).hex().encode() + b">"
    info = new(b"<< /Title " + utf16(b["title"]) + b" /Author " + utf16(b["author"]) + b" >>")
    objs[0] = b"<< /Type /Catalog /Pages 2 0 R " + root_extra + b">>"
    objs[1] = b"<< /Type /Pages /Count %d /Kids [" % len(pages) + b" ".join(b"%d 0 R" % p for p in pages) + b"] >>"
    with open(path, "wb") as f:
        f.write(b"%PDF-1.7\n%\xe2\xe3\xcf\xd3\n")
        offsets = []
        for i, data in enumerate(objs, 1):
            offsets.append(f.tell())
            f.write(b"%d 0 obj\n" % i + data + b"\nendobj\n")
        start = f.tell()
        f.write(b"xref\n0 %d\n0000000000 65535 f \n" % (len(objs) + 1))
        f.write(b"".join(b"%010d 00000 n \n" % o for o in offsets))
        f.write(b"trailer\n<< /Size %d /Root 1 0 R /Info %d 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (len(objs) + 1, info, start))


# ---------------------------------------------------------------- planning the library

def plan(count, seed, big):
    """Decide every file first. Novels get 1 to 6 versions, so there are many copies."""
    r = random.Random(seed)
    books, used, novel = [], set(), 0
    damaged_every = 100  # 1% damaged: 100 files out of 10,000
    while len(books) < count:
        novel += 1
        bangla = r.random() < 0.08
        if bangla:
            title, author = f"{r.choice(BN_TITLE)} {str(novel).translate(BN_DIGITS)}", r.choice(BN_AUTHOR)
        else:
            title, author = f"{r.choice(ADJ)} {r.choice(NOUN)} of {r.choice(PLACE)} {novel}", f"{r.choice(FIRST)} {r.choice(LAST)}"
        volumes = r.randint(2, 5) if r.random() < 0.06 else 0
        full = r.choice([8, 12, 20, 30, 45, 60])
        for v in range(volumes or r.choice([1, 1, 1, 2, 2, 3, 4, 6])):
            if len(books) >= count:
                break
            t, chapters, kind = title, list(range(1, full + 1)), "original"
            file_title = title
            if volumes:
                t = file_title = f"{title} Vol {v + 1}"
                kind = "volume"
            elif v:
                kind = r.choice(["identical", "same_metadata_shorter", "renamed", "missing_chapters", "other_translation", "other_cover"])
                if kind == "same_metadata_shorter":
                    chapters = chapters[:max(3, full // 2)]
                elif kind == "renamed":
                    file_title = f"{title.replace(' of ', ' - ')} (final) [site]"
                    t = file_title
                elif kind == "missing_chapters":
                    del chapters[full // 3:full // 3 + max(1, full // 6)]
            ext = "epub" if kind == "identical" or bangla or r.random() < 0.65 else "pdf"
            if kind == "identical":
                source = books[-v]  # the first version of this novel
                ext = source["ext"]
            folder = "/".join(filter(None, [f"shelf{novel % 40:02d}", author if r.random() < 0.5 else "", "deep/er/still/deeper" if r.random() < 0.05 else ""]))
            name = f"{author} - {file_title}" if r.random() < 0.5 else file_title
            rel, n = f"{folder}/{name}.{ext}", 1
            while rel.lower() in used:
                n += 1
                rel = f"{folder}/{name} ({n}).{ext}"
            used.add(rel.lower())
            if kind == "identical":
                b = dict(source, path=rel, kind=kind, damaged=False)
            else:
                b = dict(path=rel, ext=ext, novel=f"{seed}-{novel}-{v if volumes else 0}", title=t, author=author, lang="bn" if bangla else "en",
                         chapters=chapters, kind=kind, words=r.randint(40, 90), toc=r.random() > 0.07,
                         translation=v if kind == "other_translation" else 0,
                         cover=f"{seed}-{novel}" + (f"-{v}" if kind == "other_cover" else ""),
                         identifier=f"urn:myshelf-test:{seed}:{novel}:{v if volumes else 0}", damaged=False)
            books.append(b)
    for i in range(damaged_every - 1, count, damaged_every):
        books[i]["damaged"] = True
    for i in range(big):  # a few very large files
        b = books[(i * 997 + 3) % count]
        b["padding_mb"], b["damaged"] = 310, False
    return books


def make(job):
    root, b = job
    path = Path(root, b["path"])
    path.parent.mkdir(parents=True, exist_ok=True)
    (write_epub if b["ext"] == "epub" else write_pdf)(path, b)
    if b["damaged"]:
        size = path.stat().st_size
        os.truncate(path, size // 2)  # cut off half: the zip index or PDF table is gone
    return path.stat().st_size


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--out", required=True)
    p.add_argument("--count", type=int, default=10000)
    p.add_argument("--seed", type=int, default=1)
    p.add_argument("--big", type=int, default=0, help="how many files of about 310 MB")
    p.add_argument("--workers", type=int, default=6)
    a = p.parse_args()
    out = check_output(a.out)
    if out.exists() and any(out.iterdir()):
        raise SystemExit(f"REFUSED: {out} is not empty. Choose a new folder name.")
    if a.big * 310 > 5000:
        raise SystemExit("REFUSED: that would use more than 5 GB for large files.")
    started = time.time()
    books = plan(a.count, a.seed, a.big)
    out.mkdir(parents=True, exist_ok=True)
    with ProcessPoolExecutor(a.workers) as pool:
        total = sum(pool.map(make, [(str(out), b) for b in books], chunksize=50))
    # The list of what was made lets tests compare the app's answers with the truth.
    manifest = out.parent / f"{out.name}.manifest.json"
    manifest.write_text(json.dumps(books, ensure_ascii=False), encoding="utf-8")
    kinds = {}
    for b in books:
        kinds[b["kind"]] = kinds.get(b["kind"], 0) + 1
    print(f"{len(books)} files, {total / 1e6:.0f} MB, {time.time() - started:.0f} s, "
          f"epub {sum(b['ext'] == 'epub' for b in books)}, pdf {sum(b['ext'] == 'pdf' for b in books)}, damaged {sum(b['damaged'] for b in books)}")
    print(kinds)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    main()
