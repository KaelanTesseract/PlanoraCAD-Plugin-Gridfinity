<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="icons/plugin-dark.png">
    <img src="icons/plugin.png" alt="Gridfinity für PlanoraCAD" width="96">
  </picture>
</p>

<p align="center">
  <b>Zusatzmodul für PlanoraCAD: Gridfinity-Behälter und -Grundplatten für Windows und Ubuntu erzeugen.</b>
</p>

<p align="center">
  <a href="https://github.com/KaelanTesseract/PlanoraCAD-Plugin-Gridfinity/releases"><img alt="Version 0.1.0" src="https://img.shields.io/badge/Version-0.1.0-informational"></a>
  <a href="LICENSE"><img alt="Lizenz GPL-3.0" src="https://img.shields.io/badge/Lizenz-GPL--3.0-blue"></a>
  <img alt="Windows" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6">
  <img alt="Ubuntu" src="https://img.shields.io/badge/Ubuntu-ja-E95420">
  <img alt="Braucht PlanoraCAD 0.0.2-dev.7 oder neuer" src="https://img.shields.io/badge/PlanoraCAD-ab%200.0.2--dev.7-B7410E">
</p>

<p align="center">
  <b>Deutsch</b> · <a href="README.en.md">English</a>
  <br>
  <a href="https://github.com/KaelanTesseract/PlanoraCAD-Plugin-Gridfinity/releases">Herunterladen</a> ·
  <a href="https://github.com/KaelanTesseract/PlanoraCAD">PlanoraCAD</a> ·
  <a href="https://dennis-guse.de/projekte/planoracad.html">Projektseite</a>
</p>

<p align="center">
  <img src="docs/bilder/uebersicht.webp" alt="PlanoraCAD mit drei Gridfinity-Teilen auf einer 3×3-Grundplatte: ein Behälter 2×1×3 mit zwei Fächern und ein hoher Behälter 1×1×6" width="100%">
</p>

Mit diesem Zusatzmodul erzeugst du in PlanoraCAD Teile für das Ordnungssystem Gridfinity: Behälter und Grundplatten, standardmäßig im 42-mm-Raster. Jedes Teil wird als ein einziger Körper ins Modell gesetzt. Per Doppelklick im Feature-Baum öffnest du es wieder und änderst die Maße. Das Raster ist frei wählbar, auch ungleich in x und y (zum Beispiel 50 × 42). Die Magnetlöcher passen sich der Größe deiner Magnete an.

> [!NOTE]
> **PlanoraCAD ist nötig.** Das Modul läuft nur in [PlanoraCAD](https://github.com/KaelanTesseract/PlanoraCAD), ab Version `0.0.2-dev.7` (Plug-in-Schnittstelle 1.1). Es braucht nur ein Recht: „Das Modell ändern“.

## Inhalt

- [Was es kann](#was-es-kann)
- [Bilder](#bilder)
- [Installation](#installation)
- [Benutzen](#benutzen)
- [Selbst bauen](#selbst-bauen)
- [Herkunft](#herkunft)
- [Lizenz](#lizenz)

## Was es kann

**Behälter**

- 1 bis 6 Rasterfelder in Breite und Tiefe, 2 bis 20 Einheiten hoch.
- Hohl oder als Vollblock.
- Wahlweise mit Stapellippe, Magnetlöchern und Schraubenlöchern.
- Fächer in x und y, Beschriftungsleiste und Griffmulde.

**Grundplatte**

- Breite und Tiefe in Rasterfeldern.
- Schlank oder mit Boden.
- Wahlweise mit Magnet- und Schraubenlöchern. Eine schlanke Platte mit Löchern bekommt kleine Inseln an den Zellecken, ohne vollen Boden.

**Maße**

- Raster x und y von 30 bis 100 mm (Vorgabe 42).
- Höheneinheit von 5 bis 15 mm (Vorgabe 7).
- Magnetlöcher: Durchmesser 3 bis 8 mm (Vorgabe 6,5), Tiefe 1 bis 4 mm (Vorgabe 2,4).
- Wandstärke (Vorgabe 0,95 mm) und Tiefe der Beschriftungsleiste (Vorgabe 15,85 mm).
- Die zuletzt benutzten Maße merkt sich das Modul.

**Bearbeiten**

- Jedes Teil ist ein eigener, bearbeitbarer Körper. Ein Doppelklick im Feature-Baum öffnet das Fenster mit den gespeicherten Werten.

## Bilder

<table>
  <tr>
    <td width="50%"><img src="docs/bilder/menue.webp" alt="Das Menü Erzeugen mit dem Eintrag Gridfinity und den Befehlen Gridfinity-Behälter und Gridfinity-Grundplatte"><br><sub>Menü: Erzeugen › Gridfinity</sub></td>
    <td width="50%"><img src="docs/bilder/behaelter-dialog.webp" alt="Das Fenster für den Gridfinity-Behälter mit Raster, Größe, Fächern, Magnetlöchern und Beschriftungsleiste"><br><sub>Fenster für den Behälter</sub></td>
  </tr>
  <tr>
    <td><img src="docs/bilder/grundplatte-dialog.webp" alt="Das Fenster für die Gridfinity-Grundplatte mit Raster, Größe, Ausführung und Löchern"><br><sub>Fenster für die Grundplatte</sub></td>
    <td><img src="docs/bilder/bearbeiten.webp" alt="Das Fenster Gridfinity-Behälter bearbeiten mit den gespeicherten Werten, daneben der Feature-Baum"><br><sub>Bearbeiten per Doppelklick im Feature-Baum</sub></td>
  </tr>
  <tr>
    <td><img src="docs/bilder/analyse-interferenz.webp" alt="Prüfung auf Überschneidung zwischen Behälter und Grundplatte, die überlappende Stelle ist rot markiert"><br><sub>Überschneidung zwischen Behälter und Platte, rot markiert</sub></td>
    <td><img src="docs/bilder/analyse-querschnitt.webp" alt="Schnitt durch einen Behälter und die Grundplatte"><br><sub>Schnitt durch Behälter und Platte</sub></td>
  </tr>
</table>

## Installation

**Über den Katalog in PlanoraCAD**

1. Öffne in PlanoraCAD „Datei › Zusatzmodule › Verwalten“.
2. Wechsle zum Reiter „Katalog“.
3. Wähle „Gridfinity“ und klicke auf „Installieren“.

<img src="docs/bilder/zusatzmodule-katalog.webp" alt="Der Katalog der Zusatzmodule mit dem Eintrag Gridfinity und der Schaltfläche Installieren">

**Aus einer Datei**

Lade die Datei `planora.gridfinity-<version>.pcplugin` von der [Release-Seite](https://github.com/KaelanTesseract/PlanoraCAD-Plugin-Gridfinity/releases) herunter. Installiere sie in PlanoraCAD über „Aus Datei …“.

**Voraussetzungen**

- PlanoraCAD `0.0.2-dev.7` oder neuer (Plug-in-Schnittstelle 1.1).
- Windows oder Ubuntu, überall dort, wo PlanoraCAD läuft.

**Das Recht**

Beim ersten Gebrauch fragt PlanoraCAD, ob das Modul das Modell ändern darf. Du kannst „Erlauben“, „Nur diesmal“ oder „Ablehnen“ wählen. Mehr braucht das Modul nicht.

<img src="docs/bilder/rechte-nachfrage.webp" alt="Die Nachfrage von PlanoraCAD: Das Plug-in Gridfinity möchte das Modell ändern, mit den Knöpfen Erlauben, Nur diesmal und Ablehnen">

## Benutzen

1. Wähle „Erzeugen › Gridfinity › Gridfinity-Behälter“ oder „Gridfinity-Grundplatte“.
2. Stelle Raster, Größe und Zubehör ein und bestätige mit „OK“.
3. Das Teil erscheint als eigener Körper im Feature-Baum.
4. Willst du etwas ändern, mach einen Doppelklick auf den Körper. Das Fenster zeigt die gespeicherten Werte.

## Selbst bauen

Du brauchst Rust mit dem Ziel `wasm32-wasip2` und `cargo-planora` aus dem PlanoraCAD-Repository. Dann:

```
cargo planora build
cargo planora check
cargo planora pack
```

`cargo test` baut die Teile mit dem echten Geometriekern von PlanoraCAD.

## Herkunft

Gridfinity stammt von Zack Freedman (MIT-Lizenz, <https://gridfinity.xyz>). Aus dem System sind nur die Maße übernommen, kein fremder Code und keine fremden Modelle.

## Lizenz

GPL-3.0-only, siehe [`LICENSE`](LICENSE).
