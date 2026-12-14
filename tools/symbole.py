"""Zeichnet die Symbole des Plug-ins mit Pillow (eigene, einfache Linienzeichnungen).

Aufruf: python tools/symbole.py   (schreibt nach icons/)

Jedes Symbol wird mit 4-facher Auflösung gezeichnet und dann verkleinert (Kantenglättung).
Hell bedeutet dunkle Linien, dunkel helle Linien. Hintergrund transparent.
"""

from pathlib import Path

from PIL import Image, ImageDraw

AUSGABE = Path(__file__).resolve().parent.parent / "icons"
FAKTOR = 4
# Linienfarben (RGBA): Hell-Design dunkle Linie, Dunkel-Design helle Linie.
FARBEN = {"": (40, 48, 60, 255), "-dark": (225, 230, 238, 255)}


def behaelter(d, s, farbe, w):
    """Schräger Behälter: Lippe oben, nach unten verjüngte Wände, Fuß."""
    u = s / 32.0
    p = lambda x, y: (x * u, y * u)
    # Außenkontur: Lippe, Wand, Fuß
    kontur = [p(4, 8), p(28, 8), p(28, 12), p(26, 14), p(25, 26), p(22, 28),
              p(10, 28), p(7, 26), p(6, 14), p(4, 12)]
    d.line(kontur + [kontur[0]], fill=farbe, width=w, joint="curve")
    # Lippe (Stufe) und Öffnung
    d.line([p(6, 14), p(26, 14)], fill=farbe, width=w)
    d.line([p(4, 12), p(28, 12)], fill=farbe, width=w)
    # Fuß-Stufe
    d.line([p(7, 26), p(25, 26)], fill=farbe, width=w)
    # Öffnung oben als Ellipsenbogen
    d.ellipse([p(6, 5), p(26, 11)], outline=farbe, width=w)


def grundplatte(d, s, farbe, w):
    """Platte von oben schräg: Rand und 2 x 2 Taschen."""
    u = s / 32.0
    p = lambda x, y: (x * u, y * u)
    d.rounded_rectangle([p(3, 3), p(29, 29)], radius=3 * u, outline=farbe, width=w)
    for x in (6.5, 17.5):
        for y in (6.5, 17.5):
            d.rounded_rectangle([p(x, y), p(x + 8, y + 8)], radius=2 * u, outline=farbe,
                                width=w)


def plugin(d, s, farbe, w):
    """Plug-in-Symbol: Behälter über einer kleinen Platte."""
    u = s / 32.0
    p = lambda x, y: (x * u, y * u)
    # kleiner Behälter oben
    d.polygon([p(7, 4), p(25, 4), p(24, 14), p(22, 16), p(10, 16), p(8, 14)], outline=farbe,
              width=w)
    d.line([p(7, 8), p(25, 8)], fill=farbe, width=w)
    # Platte mit 3 Taschen darunter
    d.rounded_rectangle([p(3, 19), p(29, 29)], radius=2 * u, outline=farbe, width=w)
    for x in (6, 13.5, 21):
        d.rounded_rectangle([p(x, 21.5), p(x + 5, 26.5)], radius=1 * u, outline=farbe,
                            width=max(1, w - FAKTOR // 2))


def zeichne(fn, groesse, farbe, breite_px):
    gross = groesse * FAKTOR
    bild = Image.new("RGBA", (gross, gross), (0, 0, 0, 0))
    fn(ImageDraw.Draw(bild), gross, farbe, int(round(breite_px * FAKTOR)))
    return bild.resize((groesse, groesse), Image.LANCZOS)


def main():
    AUSGABE.mkdir(exist_ok=True)
    for name, fn in (("behaelter", behaelter), ("grundplatte", grundplatte)):
        for dark, farbe in FARBEN.items():
            zeichne(fn, 32, farbe, 1.5).save(AUSGABE / f"{name}{dark}.png", optimize=True)
            zeichne(fn, 64, farbe, 3.0).save(AUSGABE / f"{name}{dark}@2x.png", optimize=True)
    for dark, farbe in FARBEN.items():
        zeichne(plugin, 128, farbe, 5.0).save(AUSGABE / f"plugin{dark}.png", optimize=True)


if __name__ == "__main__":
    main()
