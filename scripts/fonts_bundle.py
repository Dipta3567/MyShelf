"""Copies free fonts into the app, so that books look right without the internet.

    python scripts/fonts_bundle.py ../testdata/fonts

The folder holds unpacked npm packages from Fontsource (see DEPENDENCIES.md). All of these fonts
have the SIL Open Font License, which allows this. The licence texts are copied too.
"""
import pathlib
import re
import shutil
import sys

APP = pathlib.Path(__file__).resolve().parents[1] / "apps/readest-app"
OUT = APP / "public/fonts/books"
# Package name -> (name in the font list, style sheets, alphabets)
LETTERS = ("latin", "latin-ext", "cyrillic", "greek", "vietnamese")
FONTS = {
    "fontsource-opendyslexic": ("OpenDyslexic", ["latin-400", "latin-400-italic", "latin-700", "latin-700-italic"], ("latin",)),
    "fontsource-variable-noto-sans-bengali": ("Noto Sans Bengali", ["wght"], ("bengali",)),
    "fontsource-variable-noto-serif-bengali": ("Noto Serif Bengali", ["wght"], ("bengali",)),
    "fontsource-variable-literata": ("Literata", ["wght", "wght-italic"], LETTERS),
    "fontsource-variable-bitter": ("Bitter", ["wght", "wght-italic"], LETTERS),
    "fontsource-variable-merriweather": ("Merriweather", ["wght", "wght-italic"], LETTERS),
    "fontsource-variable-vollkorn": ("Vollkorn", ["wght", "wght-italic"], LETTERS),
    "fontsource-variable-noto-sans": ("Noto Sans", ["wght", "wght-italic"], LETTERS),
    "fontsource-variable-open-sans": ("Open Sans", ["wght", "wght-italic"], LETTERS),
    "fontsource-variable-roboto": ("Roboto", ["wght", "wght-italic"], LETTERS),
}
BENGALI = "U+0951-0952,U+0964-0965,U+0980-09FE,U+1CD0,U+1CD2,U+200C-200D,U+20B9,U+25CC"


def main(source):
    OUT.mkdir(parents=True, exist_ok=True)
    rules = ["/* Made by scripts/fonts_bundle.py. Licences: the .txt files in this folder. */"]
    for package, (family, sheets, letters) in FONTS.items():
        folder = next(pathlib.Path(source).glob(f"{package}-[0-9]*")) / "package"
        shutil.copyfile(folder / "LICENSE", OUT / f"{family.replace(' ', '')}-OFL.txt")
        for sheet in sheets:
            css = (folder / f"{sheet}.css").read_text(encoding="utf-8")
            for name, body in re.findall(r"/\* (\S+) \*/\s*@font-face \{(.*?)\n\}", css, re.S):
                # The longest alphabet first: "latin-ext" is not "latin".
                part = re.match(r".*?-(bengali|latin-ext|latin|cyrillic-ext|cyrillic|greek-ext|greek|vietnamese|math|symbols|devanagari|hebrew)-(?=wght|400|700)", name)
                if not part or part[1] not in letters:
                    continue
                shutil.copyfile(folder / "files" / f"{name}.woff2", OUT / f"{name}.woff2")
                body = re.sub(r"font-family: '[^']+'", f"font-family: '{family}'", body)
                body = re.sub(r"src: [^;]+;", f"src: url(./{name}.woff2) format('woff2');", body)
                # Books say "Noto Sans Bengali" only for Bangla. The digits and signs come from the main font.
                if part[1] == "bengali":
                    body = re.sub(r"unicode-range: [^;]+;", f"unicode-range: {BENGALI};", body)
                rules.append(f"@font-face {{{body}\n}}")
    (OUT / "books.css").write_text("\n".join(rules) + "\n", encoding="utf-8", newline="\n")
    size = sum(f.stat().st_size for f in OUT.iterdir())
    print(f"{len(rules) - 1} font files, {size / 1e6:.1f} MB in {OUT}")


main(sys.argv[1])
