"""Small PDFs with special features, for tests: a password, wide margins, double pages, media.

    python scripts/fixtures/special_pdfs.py

Only Python's own library is used. The files go to the app's test fixtures.
"""
import hashlib
import math
import pathlib
import struct

OUT = pathlib.Path(__file__).resolve().parents[2] / "apps/readest-app/src/__tests__/fixtures/myshelf"
PAD = bytes.fromhex("28BF4E5E4E758A4164004E56FFFA01082E2E00B6D0683E802F0CA9FE6453697A")
FILE_ID = hashlib.md5(b"myshelf-test").digest()


def rc4(key, data):
    s, j = list(range(256)), 0
    for i in range(256):
        j = (j + s[i] + key[i % len(key)]) & 255
        s[i], s[j] = s[j], s[i]
    out, i, j = bytearray(), 0, 0
    for byte in data:
        i = (i + 1) & 255
        j = (j + s[i]) & 255
        s[i], s[j] = s[j], s[i]
        out.append(byte ^ s[(s[i] + s[j]) & 255])
    return bytes(out)


class Pdf:
    def __init__(self, password=None):
        self.objects, self.key = [], None
        if password is not None:  # standard security, 40 bit (PDF 1.1 to 1.7, algorithms 2 to 4)
            padded = (password.encode() + PAD)[:32]
            self.owner = rc4(hashlib.md5(padded).digest()[:5], padded)
            self.key = hashlib.md5(padded + self.owner + struct.pack("<i", -4) + FILE_ID).digest()[:5]
            self.user = rc4(self.key, PAD)

    def add(self, text, stream=None):
        """Adds an object and returns its number. Strings inside `text` must be ASCII and unencrypted-safe."""
        number = len(self.objects) + 1
        body = text.encode("latin-1")
        if stream is not None:
            if self.key:
                salt = struct.pack("<I", number)[:3] + b"\0\0"
                stream = rc4(hashlib.md5(self.key + salt).digest()[:10], stream)
            body = body[:-2] + b" /Length %d >>\nstream\n" % len(stream) + stream + b"\nendstream"
        self.objects.append(body)
        return number

    def pages(self, contents, box, font, extra=None):
        parent = len(self.objects) + 1 + 2 * len(contents)
        kids = []
        for i, content in enumerate(contents):
            stream = self.add("<< >>", content.encode("latin-1"))
            more = extra(i) if extra else ""
            kids.append(self.add(f"<< /Type /Page /Parent {parent} 0 R /MediaBox [0 0 {box[0]} {box[1]}] "
                                 f"/Resources << /Font << /F {font} 0 R >> >> /Contents {stream} 0 R {more} >>"))
        assert len(self.objects) + 1 == parent
        self.add(f"<< /Type /Pages /Count {len(kids)} /Kids [{' '.join(f'{k} 0 R' for k in kids)}] >>")
        return parent

    def save(self, name, pages, catalog=""):
        root = self.add(f"<< /Type /Catalog /Pages {pages} 0 R {catalog} >>")
        trailer = f"/Root {root} 0 R /ID [<{FILE_ID.hex()}> <{FILE_ID.hex()}>]"
        if self.key:
            self.objects.append(f"<< /Filter /Standard /V 1 /R 2 /P -4 /O <{self.owner.hex()}> /U <{self.user.hex()}> >>"
                                .encode())
            trailer += f" /Encrypt {len(self.objects)} 0 R"
        out, places = bytearray(b"%PDF-1.7\n%\xe2\xe3\xcf\xd3\n"), []
        for i, body in enumerate(self.objects, 1):
            places.append(len(out))
            out += b"%d 0 obj\n" % i + body + b"\nendobj\n"
        start = len(out)
        out += b"xref\n0 %d\n0000000000 65535 f \n" % (len(places) + 1)
        out += b"".join(b"%010d 00000 n \n" % p for p in places)
        out += f"trailer\n<< /Size {len(places) + 1} {trailer} >>\nstartxref\n{start}\n%%EOF\n".encode()
        OUT.mkdir(parents=True, exist_ok=True)
        (OUT / name).write_bytes(out)
        print(name, len(out), "bytes")


FONT = "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>"


def text(x, y, words, size=12):
    return f"BT /F {size} Tf {x} {y} Td ({words}) Tj ET\n"


def main():
    pdf = Pdf("river")
    font = pdf.add(FONT)
    pdf.save("password.pdf", pdf.pages([text(72, 700, f"Secret page {i}") for i in (1, 2)], (595, 842), font))

    # Text only between x 200..400 and y 300..600. Page 4 has a note further out.
    pdf = Pdf()
    font = pdf.add(FONT)
    contents = []
    for i in range(1, 7):
        lines = "".join(text(200, y, "Words in the middle of page %d" % i) for y in range(300, 601, 20))
        contents.append(lines + (text(60, 100, "Far note") if i == 4 else ""))
    pdf.save("margins.pdf", pdf.pages(contents, (595, 842), font))

    # A cover, then two scans with two book pages each.
    pdf = Pdf()
    font = pdf.add(FONT)
    wide = [text(100, 400, f"Left half {i}") + text(700, 400, f"Right half {i}") for i in range(1, 4)]
    pdf.save("double.pdf", pdf.pages(wide, (1190, 842), font))

    # Video and sound in all the forms that PDFs use.
    pdf = Pdf()
    font = pdf.add(FONT)
    film = (OUT / "film.webm").read_bytes()
    tone = b"".join(struct.pack(">h", int(9000 * math.sin(i / 8000 * 440 * 2 * math.pi))) for i in range(8000))
    data = pdf.add("<< /Type /EmbeddedFile >>", film)
    typed = pdf.add("<< /Type /EmbeddedFile /Subtype /video#2Fwebm >>", film)
    flash = pdf.add("<< /Type /EmbeddedFile >>", b"CWS\x0a" + bytes(60))
    raw = pdf.add("<< /Type /Sound /R 8000 /C 1 /B 16 /E /Signed >>", tone)
    bell = pdf.add("<< /Type /EmbeddedFile >>", b"RIFF" + struct.pack("<I", 36 + 800) + b"WAVEfmt " +
                   struct.pack("<IHHIIHH", 16, 1, 1, 8000, 8000, 1, 8) + b"data" + struct.pack("<I", 800) + bytes([128] * 800))
    inside = lambda name, number: f"<< /Type /Filespec /F ({name}) /UF ({name}) /EF << /F {number} 0 R >> >>"
    rich = lambda box, assets: (f"<< /Type /Annot /Subtype /RichMedia /Rect [{box}] /RichMediaContent << /Assets << /Names ["
                                + " ".join(f"({name}) {inside(name, number)}" for name, number in assets) + "] >> >> >>")
    notes = [
        rich("100 500 420 680", [("player.swf", flash), ("river.webm", data)])
        + f" << /Type /Annot /Subtype /Sound /Rect [450 640 490 680] /Sound {raw} 0 R >>",
        f"<< /Type /Annot /Subtype /Screen /Rect [100 300 420 480] /A << /S /Rendition /OP 0 /R << /S /MR /C << /S /MCD /CT (video/webm) /D {inside('clip.webm', typed)} >> >> >> >> "
        + rich("100 100 420 280", [("old.swf", flash)]),
        "<< /Type /Annot /Subtype /Movie /Rect [100 300 420 480] /Movie << /F (../films/gone.mp4) >> >> "
        f"<< /Type /Annot /Subtype /FileAttachment /Rect [450 640 490 680] /FS {inside('bell.wav', bell)} >> "
        f"<< /Type /Annot /Subtype /FileAttachment /Rect [450 540 490 580] /FS {inside('notes.txt', bell)} >>",
    ]
    pdf.save("media.pdf", pdf.pages([text(100, 720, f"Page {i} with media") for i in (1, 2, 3)], (595, 842), font,
                                    lambda i: f"/Annots [{notes[i]}]"))


main()
