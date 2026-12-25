"""One good EPUB with everything that normal books use, and nothing dangerous. Only for tests.

    python scripts/fixtures/normal_book.py ../testdata/normal-run/app/books
"""
import base64
import math
import struct
import sys
import zipfile
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TESTDATA = ROOT.parent / "testdata"
FIXTURES = ROOT / "apps/readest-app/src/__tests__/fixtures/myshelf"
folder = Path(sys.argv[1]).resolve()
if TESTDATA not in folder.parents:
    sys.exit(f"REFUSED: {folder} is not inside {TESTDATA}")
folder.mkdir(parents=True, exist_ok=True)


def png(width, height, colour):
    part = lambda kind, data: struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
    rows = (b"\0" + bytes(colour) * width) * height
    return b"\x89PNG\r\n\x1a\n" + part(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)) + part(b"IDAT", zlib.compress(rows)) + part(b"IEND", b"")


def gif(size, colours):
    """An animated GIF. A "clear" before every 60 points keeps the codes 7 bits + 1 long, so no real packing is needed."""
    data = b"GIF89a" + struct.pack("<HHBBB", size, size, 0xF0 | 6, 0, 0) + b"".join(bytes(c) for c in colours) + bytes(3 * (128 - len(colours)))
    data += b"\x21\xff\x0bNETSCAPE2.0\x03\x01\0\0\0"
    for number in range(len(colours)):
        codes = []
        for i in range(size * size):
            if i % 60 == 0:
                codes.append(128)
            codes.append(number)
        codes.append(129)
        bits = b"".join(bytes([c]) for c in codes)  # 8 bits for each code
        data += b"\x21\xf9\x04\x04" + struct.pack("<H", 30) + b"\0\0" + b"\x2c" + struct.pack("<HHHHB", 0, 0, size, size, 0) + b"\x07"
        data += b"".join(bytes([len(bits[i:i + 255])]) + bits[i:i + 255] for i in range(0, len(bits), 255)) + b"\0"
    return data + b"\x3b"


tone = bytes(int(128 + 90 * math.sin(i / 8000 * 440 * 2 * math.pi)) for i in range(8000))
wav = b"RIFF" + struct.pack("<I", 36 + len(tone)) + b"WAVEfmt " + struct.pack("<IHHIIHH", 16, 1, 1, 8000, 8000, 1, 8) + b"data" + struct.pack("<I", len(tone)) + tone
files = {
    "images/cover.png": (png(300, 450, (150, 40, 60)), "image/png"),
    "images/red.png": (png(120, 80, (200, 30, 30)), "image/png"),
    "images/back.png": (png(8, 8, (225, 240, 225)), "image/png"),
    "images/move.gif": (gif(40, [(255, 0, 0), (0, 160, 0), (0, 0, 255)]), "image/gif"),
    "film.webm": ((FIXTURES / "film.webm").read_bytes(), "video/webm"),
    "tone.wav": (wav, "audio/wav"),
    "own.woff2": ((ROOT / "apps/readest-app/public/fonts/books/noto-serif-bengali-bengali-wght-normal.woff2").read_bytes(), "font/woff2"),
    "more.css": (b".more { color: rgb(1, 2, 3); }", "text/css"),
    "style.css": (("@charset \"utf-8\";\n@import url('more.css');\n@font-face { font-family: 'Own Bangla'; src: url(own.woff2) format('woff2'); }\n"
                  ".bn { font-family: 'Own Bangla', serif; }\n.back { background-image: url(\"images/back.png\"); }\n"
                  ".quote::before { content: '\\201C'; }\n@media (min-width: 1px) { .media { font-style: italic; } }\n").encode(), "text/css"),
}
HEAD = '<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops" xml:lang="{lang}"><head><title>{title}</title><meta charset="utf-8"/><link rel="stylesheet" type="text/css" href="style.css"/></head><body>'
inline = base64.b64encode(png(20, 20, (30, 30, 200))).decode()
pages = {
    "cover.xhtml": HEAD.format(lang="en", title="Cover") + '<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 300 450" width="100%" height="100%"><image id="cover" width="300" height="450" xlink:href="images/cover.png"/></svg></body></html>',
    "one.xhtml": HEAD.format(lang="en", title="Chapter 1") + '<h1>Chapter 1</h1><p class="more media">The harbour was quiet<a id="ref" epub:type="noteref" href="#note">1</a>. See <a id="far" href="two.xhtml#here">the next chapter</a> or <a id="web" href="https://example.org/">a page on the web</a>.</p>'
    f'<p><img id="png" src="images/red.png" alt="red"/><img id="gif" src="images/move.gif" alt="moving"/><img id="inline" alt="blue" src="data:image/png;base64,{inline}"/></p>'
    '<p class="back">With a background.</p><p id="own" style="background-image: url(images/back.png)">With a style of its own.</p>'
    '<p><video id="film" src="film.webm" controls="controls" width="160" height="90"></video><audio id="tone" controls="controls"><source src="tone.wav" type="audio/wav"/></audio></p>'
    '<table><tr><td>One</td><td>Two</td></tr></table><p><ruby>漢<rt>kan</rt></ruby> <math xmlns="http://www.w3.org/1998/Math/MathML"><msup><mi>x</mi><mn>2</mn></msup></math></p>'
    '<aside id="note" epub:type="footnote"><p>The words of the first footnote.</p></aside></body></html>',
    "two.xhtml": HEAD.format(lang="bn", title="অধ্যায় ২") + '<h1>অধ্যায় ২</h1><p id="here" class="bn">নদীর ধারে একটি ছোট্ট গ্রাম ছিল। ক্ষুধার্ত শিশুরা স্কুলে যায়।</p>' + '<p class="bn">আমার সোনার বাংলা।</p>' * 60 + "</body></html>",
}
items = "".join(f'<item id="f{i}" href="{n}" media-type="{t}"{" properties=" + chr(34) + "cover-image" + chr(34) if "cover" in n else ""}/>' for i, (n, (_, t)) in enumerate(files.items()))
items += "".join(f'<item id="{n[:-6]}" href="{n}" media-type="application/xhtml+xml"/>' for n in pages) + '<item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>'
with zipfile.ZipFile(folder / "Normal.epub", "w", zipfile.ZIP_DEFLATED) as book:
    book.writestr(zipfile.ZipInfo("mimetype"), "application/epub+zip")
    book.writestr("META-INF/container.xml", '<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="b.opf" media-type="application/oebps-package+xml"/></rootfiles></container>')
    book.writestr("b.opf", '<?xml version="1.0"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="i"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="i">normal</dc:identifier><dc:title>Normal</dc:title><dc:language>en</dc:language></metadata><manifest>' + items + '</manifest><spine>' + "".join(f'<itemref idref="{n[:-6]}"/>' for n in pages) + "</spine></package>")
    book.writestr("nav.xhtml", HEAD.format(lang="en", title="Contents") + '<nav epub:type="toc"><ol><li><a href="one.xhtml">Chapter 1</a></li><li><a href="two.xhtml">অধ্যায় ২</a></li></ol></nav></body></html>')
    for name, page in pages.items():
        book.writestr(name, page)
    for name, (data, _) in files.items():
        book.writestr(name, data)
(folder / "Media.pdf").write_bytes((FIXTURES / "media.pdf").read_bytes())
