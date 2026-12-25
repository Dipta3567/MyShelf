"""Makes one small book in each format that MyShelf converts, and an EPUB that tries to reach the internet.

    python scripts/fixtures/other_books.py <folder inside testdata>
"""
import struct
import sys
import zipfile
import zlib
from pathlib import Path

TESTDATA = Path(__file__).resolve().parents[3] / "testdata"
WORDS = "The old lamp on the quiet harbour wall was lit again that evening. "


def png(red: int, green: int, blue: int, wide=60, high=90) -> bytes:
    """A picture without any library: one colour that gets darker towards the bottom."""
    def part(kind: bytes, data: bytes) -> bytes:
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
    rows = b"".join(b"\0" + bytes(c * (high - y // 2) // high for c in (red, green, blue)) * wide for y in range(high))
    return b"\x89PNG\r\n\x1a\n" + part(b"IHDR", struct.pack(">IIBBBBB", wide, high, 8, 2, 0, 0, 0)) + part(b"IDAT", zlib.compress(rows)) + part(b"IEND", b"")


def pack(path: Path, files: dict) -> None:
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as z:
        for name, data in files.items():
            z.writestr(name, data)


def epub(path: Path, title: str, chapters: list, extra: dict | None = None, head: str = "") -> None:
    extra = extra or {}
    items = "".join(f'<item id="c{n}" href="c{n}.xhtml" media-type="application/xhtml+xml"/>' for n, _ in enumerate(chapters))
    items += "".join(f'<item id="x{n}" href="{name}" media-type="{"text/css" if name.endswith("css") else "image/png"}"/>' for n, name in enumerate(extra))
    files = {
        "mimetype": "application/epub+zip",
        "META-INF/container.xml": '<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="b.opf" media-type="application/oebps-package+xml"/></rootfiles></container>',
        "b.opf": f'<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="i"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="i">{title}</dc:identifier><dc:title>{title}</dc:title><dc:creator>Test Writer</dc:creator><dc:language>en</dc:language></metadata><manifest><item id="nav" href="nav.xhtml" properties="nav" media-type="application/xhtml+xml"/>{items}</manifest><spine>{"".join(f"<itemref idref=\"c{n}\"/>" for n, _ in enumerate(chapters))}</spine></package>',
        "nav.xhtml": f'<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><body><nav epub:type="toc"><ol>{"".join(f"<li><a href=\"c{n}.xhtml\">Chapter {n + 1}</a></li>" for n, _ in enumerate(chapters))}</ol></nav></body></html>',
        **extra,
    }
    for n, body in enumerate(chapters):
        files[f"c{n}.xhtml"] = f'<html xmlns="http://www.w3.org/1999/xhtml"><head><title>{title}</title>{head}</head><body><h1>Chapter {n + 1}</h1>{body}</body></html>'
    pack(path, files)


def make(folder: Path) -> None:
    folder = folder.resolve()
    if TESTDATA not in folder.parents:
        raise SystemExit(f"REFUSED: {folder} is not inside {TESTDATA}")
    folder.mkdir(parents=True, exist_ok=True)
    text = "".join(f"Chapter {n}\n\n{WORDS * 12}\n\n{WORDS * 9}\n\n" for n in (1, 2, 3))
    (folder / "Lamp.txt").write_text(text, encoding="utf-8")
    (folder / "Lamp.md").write_text("".join(f"# Chapter {n}\n\n{WORDS * 12}\n\n- **one**\n- two\n\n" for n in (1, 2, 3)), encoding="utf-8")
    (folder / "Lamp.html").write_text("<html><head><title>Lamp page</title></head><body>" + "".join(f"<h1>Chapter {n}</h1><p>{WORDS * 12}</p>" for n in (1, 2, 3)) + "</body></html>", encoding="utf-8")
    (folder / "Lamp.fb2").write_text('<?xml version="1.0" encoding="utf-8"?><FictionBook xmlns="http://www.gribuser.ru/xml/fictionbook/2.0"><description><title-info><author><first-name>Test</first-name><last-name>Writer</last-name></author><book-title>Lamp story</book-title><lang>en</lang></title-info></description><body>' + "".join(f"<section><title><p>Chapter {n}</p></title><p>{WORDS * 12}</p></section>" for n in (1, 2, 3)) + "</body></FictionBook>", encoding="utf-8")
    (folder / "Lamp.rtf").write_text(r"{\rtf1\ansi{\info{\title Lamp letter}}" + "".join(rf"\pard\b Chapter {n}\b0\par {WORDS * 12}\par " for n in (1, 2, 3)) + "}", encoding="ascii")
    w = 'xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"'
    pack(folder / "Lamp.docx", {
        "[Content_Types].xml": '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>',
        "_rels/.rels": '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="r1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>',
        "word/document.xml": f"<w:document {w}><w:body>" + "".join(f'<w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>Chapter {n}</w:t></w:r></w:p><w:p><w:r><w:t>{WORDS * 12}</w:t></w:r></w:p>' for n in (1, 2, 3)) + "</w:body></w:document>",
    })
    o = 'xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"'
    pack(folder / "Lamp.odt", {
        "mimetype": "application/vnd.oasis.opendocument.text",
        "content.xml": f"<office:document-content {o}><office:body><office:text>" + "".join(f'<text:h text:outline-level="1">Chapter {n}</text:h><text:p>{WORDS * 12}</text:p>' for n in (1, 2, 3)) + "</office:text></office:body></office:document-content>",
    })
    pack(folder / "Comic.cbz", {f"{n}.png": png(200, 40 * n, 90) for n in (1, 2, 3)})
    epub(folder / "Garden.epub", "The Garden", [f"<p>{WORDS * 30}</p><p>A marigold grew here in chapter {n + 1}.</p><p>{WORDS * 30}</p>" for n in range(6)])
    # Every way for a book to tell somebody that it is open. None may work.
    away = "https://tracker.example.com"
    epub(folder / "Curious.epub", "Curious Book", [
        f'<p style="background: url({away}/inline.png)">{WORDS * 5}</p><img src="{away}/picture.png" alt="far"/><script>fetch("{away}/script")</script><iframe src="{away}/frame"></iframe><p>{WORDS * 5}</p>',
    ], {"s.css": f'@import url(https://fonts.googleapis.com/css2?family=Lora); @font-face {{ font-family: X; src: url(https://fonts.gstatic.com/x.woff2) }} body {{ background: url({away}/sheet.png); font-family: X }}'},
        head=f'<link rel="stylesheet" href="s.css"/><link rel="stylesheet" href="https://cdn.jsdelivr.net/a.css"/><style>@import "https://cdnjs.cloudflare.com/b.css"; p {{ color: green }}</style>')


if __name__ == "__main__":
    make(Path(sys.argv[1]))
