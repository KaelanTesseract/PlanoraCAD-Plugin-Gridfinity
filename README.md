# Gridfinity für PlanoraCAD

Ein Plug-in für PlanoraCAD, das Gridfinity-Teile erzeugt: Behälter und Grundplatten, standardmäßig im 42-mm-Raster. Jedes Teil wird als ein einziger Körper ins Modell gesetzt und lässt sich per Doppelklick wieder bearbeiten. Das Raster ist frei wählbar (auch ungleich in x und y, z. B. 50 × 42), die Magnetlöcher passen sich an die Größe deiner Magnete an, und die schlanke Grundplatte bekommt bei Magnet- oder Schraubenlöchern kleine Inseln an den Zellecken, ohne einen vollen Boden.

## Was es kann

- **Behälter:** 1 bis 6 × 1 bis 6 Rasterfelder, 2 bis 20 Einheiten hoch, hohl oder als Vollblock. Wahlweise mit Stapellippe, Magnet- und Schraubenlöchern, Fächern, Beschriftungsleiste und Griffmulde.
- **Grundplatte:** schlank oder mit Boden, wahlweise mit Magnet- und Schraubenlöchern.
- **Maße:** Raster x und y von 30 bis 100 mm (Vorgabe 42), Höheneinheit 5 bis 15 mm (Vorgabe 7), Magnetlöcher ⌀ 3 bis 8 mm und 1 bis 4 mm tief (Vorgabe 6,5 × 2,4). Die zuletzt benutzten Maße merkt sich das Plug-in.

## Installation

Über den Plug-in-Katalog in PlanoraCAD: Datei › Zusatzmodule › Verwalten › Katalog. Alternativ die Datei `planora.gridfinity-<version>.pcplugin` aus den Releases über „Aus Datei…“ installieren.

Das Plug-in braucht PlanoraCAD 0.0.2-dev.7 oder neuer (Plug-in-Schnittstelle 1.1). Es läuft überall, wo PlanoraCAD läuft, also unter Windows und Ubuntu. Es braucht nur das Recht „Das Modell ändern“.

## Selbst bauen

Rust mit dem Ziel `wasm32-wasip2` und `cargo-planora` aus dem PlanoraCAD-Repo, dann:

```
cargo planora build
cargo planora check
cargo planora pack
```

`cargo test` baut die Teile mit dem echten Geometriekern von PlanoraCAD.

## Herkunft

Gridfinity stammt von Zack Freedman (MIT-Lizenz, <https://gridfinity.xyz>). Aus dem System sind nur die Maße übernommen, kein fremder Code und keine fremden Modelle.

## Lizenz

GPL-3.0-only, siehe `LICENSE`.
