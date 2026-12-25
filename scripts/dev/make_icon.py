"""Draws MyShelf's own icon: three books on a shelf. Run it, then `pnpm tauri icon`."""
import sys
from PIL import Image, ImageDraw

def draw(size=1024, background=True):
    big = size * 4  # drawn larger and made smaller, for smooth edges
    img = Image.new("RGBA", (big, big), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    u = big / 100
    if background:
        d.rounded_rectangle((4*u, 4*u, 96*u, 96*u), 21*u, fill="#14323c")
    def book(x, top, width, colour, band):
        d.rounded_rectangle((x*u, top*u, (x+width)*u, 72*u), 1.8*u, fill=colour)
        d.rectangle((x*u, (top+7)*u, (x+width)*u, (top+10)*u), fill=band)
        d.rectangle((x*u, 62*u, (x+width)*u, 65*u), fill=band)
    book(24, 30, 13, "#f2b84b", "#fff4d8")
    book(39, 23, 14, "#e8674f", "#ffe3dc")
    # The third book leans against the others.
    layer = Image.new("RGBA", (big, big), (0, 0, 0, 0))
    e = ImageDraw.Draw(layer)
    e.rounded_rectangle((66*u, 29*u, 78*u, 72*u), 1.8*u, fill="#7cc7b2")
    e.rectangle((66*u, 36*u, 78*u, 39*u), fill="#e4f7f1")
    e.rectangle((66*u, 62*u, 78*u, 65*u), fill="#e4f7f1")
    layer = layer.rotate(11, center=(78*u, 72*u), resample=Image.BICUBIC)
    img.alpha_composite(layer)
    d.rounded_rectangle((17*u, 72*u, 85*u, 77*u), 2.5*u, fill="#f7efe0")
    return img.resize((size, size), Image.LANCZOS)


def android(res):
    """The launcher icon in two layers, the one-colour icon and the start picture."""
    sizes = {"mdpi": 108, "hdpi": 162, "xhdpi": 216, "xxhdpi": 324, "xxxhdpi": 432}
    for name, size in sizes.items():
        # The launcher file already adds an empty border of 22 %.
        inner = size
        layer = Image.new("RGBA", (size, size), (0, 0, 0, 0))
        layer.alpha_composite(draw(inner, background=False), ((size - inner) // 2,) * 2)
        layer.save(f"{res}/mipmap-{name}/ic_launcher_foreground.png")
        white = Image.new("RGBA", (size, size), (255, 255, 255, 0))
        white.putalpha(layer.getchannel("A"))
        white.save(f"{res}/mipmap-{name}/ic_launcher_monochrome.png")
        whole = size * 48 // 108
        draw(whole).save(f"{res}/mipmap-{name}/ic_launcher.png")
        draw(whole).save(f"{res}/mipmap-{name}/ic_launcher_round.png")
    with Image.open(f"{res}/drawable/splash_icon.png") as old:
        size = old.size
    draw(size[0]).save(f"{res}/drawable/splash_icon.png")


if __name__ == "__main__":
    app = sys.argv[1]  # apps/readest-app
    draw().save(f"{app}/../../assets/icon.png")
    draw(310).save(f"{app}/public/icon.png")
    draw(224).save(f"{app}/public/icon-tiny.png")
    draw(256).save(f"{app}/public/apple-touch-icon.png")
    draw(256).save(f"{app}/public/favicon.ico", sizes=[(16, 16), (32, 32), (48, 48), (64, 64)])
    android(f"{app}/src-tauri/gen/android/app/src/main/res")
