<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="icons/plugin-dark.png">
    <img src="icons/plugin.png" alt="Gridfinity for PlanoraCAD" width="96">
  </picture>
</p>

<p align="center">
  <b>Add-in for PlanoraCAD: create Gridfinity bins and baseplates on Windows and Ubuntu.</b>
</p>

<p align="center">
  <a href="https://github.com/KaelanTesseract/PlanoraCAD-Plugin-Gridfinity/releases"><img alt="Version 0.1.0" src="https://img.shields.io/badge/Version-0.1.0-informational"></a>
  <a href="LICENSE"><img alt="License GPL-3.0" src="https://img.shields.io/badge/License-GPL--3.0-blue"></a>
  <img alt="Windows" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6">
  <img alt="Ubuntu" src="https://img.shields.io/badge/Ubuntu-yes-E95420">
  <img alt="Needs PlanoraCAD 0.0.2-dev.7 or newer" src="https://img.shields.io/badge/PlanoraCAD-0.0.2--dev.7%2B-B7410E">
</p>

<p align="center">
  <a href="README.md">Deutsch</a> · <b>English</b>
  <br>
  <a href="https://github.com/KaelanTesseract/PlanoraCAD-Plugin-Gridfinity/releases">Download</a> ·
  <a href="https://github.com/KaelanTesseract/PlanoraCAD">PlanoraCAD</a> ·
  <a href="https://dennis-guse.de/projekte/planoracad.html">Project page</a>
</p>

<p align="center">
  <img src="docs/bilder/uebersicht-en.webp" alt="PlanoraCAD with three Gridfinity parts on a 3×3 baseplate: a 2×1×3 bin with two compartments and a tall 1×1×6 bin" width="100%">
</p>

This add-in creates parts for the Gridfinity storage system in PlanoraCAD: bins and baseplates, by default on the 42 mm grid. Each part is placed in the model as a single body. Double-click it in the feature tree to open it again and change the dimensions. The grid size is free, even different in x and y (for example 50 × 42). The magnet holes adapt to the size of your magnets.

> [!NOTE]
> **PlanoraCAD is required.** The add-in only runs in [PlanoraCAD](https://github.com/KaelanTesseract/PlanoraCAD), version `0.0.2-dev.7` or newer (plug-in interface 1.1). It needs only one permission: "Change the model".

## Contents

- [What it can do](#what-it-can-do)
- [Pictures](#pictures)
- [Installation](#installation)
- [Using it](#using-it)
- [Build it yourself](#build-it-yourself)
- [Origin](#origin)
- [License](#license)

## What it can do

**Bins**

- 1 to 6 grid cells in width and depth, 2 to 20 units tall.
- Hollow or as a solid block.
- Optionally with a stacking lip, magnet holes and screw holes.
- Compartments in x and y, a label bar and a finger scoop.

**Baseplate**

- Width and depth in grid cells.
- Slim or with a floor.
- Optionally with magnet and screw holes. A slim plate with holes gets small islands at the cell corners, without a full floor.

**Dimensions**

- Grid x and y from 30 to 100 mm (default 42).
- Height unit from 5 to 15 mm (default 7).
- Magnet holes: diameter 3 to 8 mm (default 6.5), depth 1 to 4 mm (default 2.4).
- Wall thickness (default 0.95 mm) and label bar depth (default 15.85 mm).
- The add-in remembers the dimensions you used last.

**Editing**

- Each part is its own editable body. Double-clicking it in the feature tree opens the window with the saved values.

## Pictures

<table>
  <tr>
    <td width="50%"><img src="docs/bilder/menue-en.webp" alt="The Create menu with the Gridfinity entry and the commands Gridfinity bin and Gridfinity baseplate"><br><sub>Menu: Create › Gridfinity</sub></td>
    <td width="50%"><img src="docs/bilder/behaelter-dialog-en.webp" alt="The Gridfinity bin window with grid, size, compartments, magnet holes and label bar"><br><sub>Window for the bin</sub></td>
  </tr>
  <tr>
    <td><img src="docs/bilder/grundplatte-dialog-en.webp" alt="The Gridfinity baseplate window with grid, size, style and holes"><br><sub>Window for the baseplate</sub></td>
    <td><img src="docs/bilder/bearbeiten-en.webp" alt="The Edit Gridfinity bin window with the saved values, next to the feature tree"><br><sub>Editing by double-click in the feature tree</sub></td>
  </tr>
  <tr>
    <td><img src="docs/bilder/analyse-interferenz-en.webp" alt="Interference check between bin and baseplate, the overlapping area is marked red"><br><sub>Overlap between bin and plate, marked red</sub></td>
    <td><img src="docs/bilder/analyse-querschnitt-en.webp" alt="Section through a bin and the baseplate"><br><sub>Section through bin and plate</sub></td>
  </tr>
</table>

## Installation

**From the catalog in PlanoraCAD**

1. In PlanoraCAD, open "File › Add-ins › Manage".
2. Switch to the "Catalog" tab.
3. Select "Gridfinity" and click "Install".

<img src="docs/bilder/zusatzmodule-katalog-en.webp" alt="The add-in catalog with the Gridfinity entry and the Install button">

**From a file**

Download the file `planora.gridfinity-<version>.pcplugin` from the [releases page](https://github.com/KaelanTesseract/PlanoraCAD-Plugin-Gridfinity/releases). Install it in PlanoraCAD with "From file …".

**Requirements**

- PlanoraCAD `0.0.2-dev.7` or newer (plug-in interface 1.1).
- Windows or Ubuntu, wherever PlanoraCAD runs.

**The permission**

The first time you use it, PlanoraCAD asks whether the add-in may change the model. You can choose "Allow", "Only this time" or "Deny". The add-in needs nothing more.

<img src="docs/bilder/rechte-nachfrage-en.webp" alt="The PlanoraCAD prompt: the Gridfinity plug-in wants to change the model, with the buttons Allow, Only this time and Deny">

## Using it

1. Choose "Create › Gridfinity › Gridfinity bin" or "Gridfinity baseplate".
2. Set the grid, size and extras, then confirm with "OK".
3. The part appears as its own body in the feature tree.
4. To change something, double-click the body. The window shows the saved values.

## Build it yourself

You need Rust with the `wasm32-wasip2` target and `cargo-planora` from the PlanoraCAD repository. Then:

```
cargo planora build
cargo planora check
cargo planora pack
```

`cargo test` builds the parts with PlanoraCAD's real geometry kernel.

## Origin

Gridfinity was created by Zack Freedman (MIT license, <https://gridfinity.xyz>). Only the dimensions of the system are used, no third-party code and no third-party models.

## License

GPL-3.0-only, see [`LICENSE`](LICENSE).
