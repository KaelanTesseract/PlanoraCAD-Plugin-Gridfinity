//! Alle Maße des Gridfinity-Plug-ins an einer Stelle. Länge in mm.

/// Rastermaß einer Zelle, Vorgabe.
pub const RASTER_VORGABE: f64 = 42.0;
/// Höheneinheit, Vorgabe.
pub const EINHEIT_VORGABE: f64 = 7.0;
/// Rastermaß: kleinster erlaubter Wert.
pub const RASTER_MIN: f64 = 30.0;
/// Rastermaß: größter erlaubter Wert.
pub const RASTER_MAX: f64 = 100.0;
/// Höheneinheit: kleinster erlaubter Wert.
pub const EINHEIT_MIN: f64 = 5.0;
/// Höheneinheit: größter erlaubter Wert.
pub const EINHEIT_MAX: f64 = 15.0;
/// Kleinste Gesamthöhe (Einheiten mal Höheneinheit) in mm.
pub const HOEHE_MIN_MM: f64 = 14.0;
/// Magnetdurchmesser: Bereich.
pub const MAGNET_D_MIN: f64 = 3.0;
/// Magnetdurchmesser: Bereich.
pub const MAGNET_D_MAX: f64 = 8.0;
/// Magnettiefe: Bereich.
pub const MAGNET_TIEFE_MIN: f64 = 1.0;
/// Magnettiefe: Bereich.
pub const MAGNET_TIEFE_MAX: f64 = 4.0;
/// Abstand der Lochmitte vom Zellrand (je Achse); daraus folgt der Versatz R/2 − 8.
pub const LOCH_RAND: f64 = 8.0;
/// Insel der schlanken Grundplatte: Wand um das Loch.
pub const INSEL_WAND: f64 = 1.6;
/// Insel der schlanken Grundplatte: Material unter dem Magnetloch.
pub const INSEL_BODEN: f64 = 0.6;
/// Insel der schlanken Grundplatte nur mit Schrauben: Material unter der Senkung.
pub const INSEL_SENKUNG_BODEN: f64 = 1.0;

/// Außenmaß einer Zelle (Raster minus Luft an beiden Seiten).
pub const AUSSEN: f64 = 41.5;
/// Luft je Seite zwischen Behälter und Zellgrenze.
pub const LUFT: f64 = 0.25;
/// Eckenradius der Außenkontur.
pub const ECKE: f64 = 3.75;

/// Fuß: unterer 45°-Abschnitt.
pub const FUSS_UNTEN: f64 = 0.8;
/// Fuß: senkrechter Abschnitt.
pub const FUSS_MITTE: f64 = 1.8;
/// Fuß: oberer 45°-Abschnitt.
pub const FUSS_OBEN: f64 = 2.15;
/// Gesamthöhe des Fußes.
pub const FUSS: f64 = 4.75;
/// Höhe des Bodens inklusive Fuß.
pub const BODEN: f64 = 7.0;

/// Wandstärke, Vorgabe.
pub const WAND_VORGABE: f64 = 0.95;
/// Wandstärke, Minimum.
pub const WAND_MIN: f64 = 0.8;
/// Wandstärke, Maximum.
pub const WAND_MAX: f64 = 2.4;
/// Stärke einer Trennwand.
pub const TRENNWAND: f64 = 1.2;

/// Stapelrand: unterer 45°-Abschnitt.
pub const LIPPE_UNTEN: f64 = 0.7;
/// Stapelrand: senkrechter Abschnitt.
pub const LIPPE_MITTE: f64 = 1.8;
/// Stapelrand: oberer 45°-Abschnitt des Gridfinity-Profils (bis zur Spitze an der Außenkante).
pub const LIPPE_OBEN: f64 = 1.9;
/// Stapelrand: Breite der abgeflachten Spitze. Die Schräge endet 0,6 vor der Außenkante, die
/// Lippe ist darum um 0,6 niedriger als das volle Profil.
pub const LIPPE_FLACH: f64 = 0.6;

/// Magnetdurchmesser (Lochmaß), Vorgabe.
pub const MAGNET_D_VORGABE: f64 = 6.5;
/// Magnettiefe (Lochmaß), Vorgabe.
pub const MAGNET_TIEFE_VORGABE: f64 = 2.4;
/// Schraubendurchmesser.
pub const SCHRAUBE_D: f64 = 3.0;
/// Schraubentiefe.
pub const SCHRAUBE_TIEFE: f64 = 6.0;

/// Beschriftungsleiste: größte Tiefe.
pub const LEISTE_TIEFE_MAX: f64 = 15.85;
/// Beschriftungsleiste: kleinste Tiefe.
pub const LEISTE_TIEFE_MIN: f64 = 8.0;
/// Beschriftungsleiste: Winkel in Grad.
pub const LEISTE_WINKEL: f64 = 36.0;
/// Beschriftungsleiste: Dicke.
pub const LEISTE_DICKE: f64 = 1.2;

/// Rundung der Innenkante am Boden.
pub const INNEN_RUNDUNG: f64 = 2.8;
/// Größte Griffmulde.
pub const MULDE_MAX: f64 = 10.0;

/// Grundplatte: Höhe des Profils.
pub const PLATTE_PROFIL: f64 = 4.65;
/// Grundplatte: Höhe des Bodens.
pub const PLATTE_BODEN: f64 = 6.4;
/// Grundplatte: Eckenradius der Außenkontur (die Öffnung hat 4 − Grat = 3,95).
pub const PLATTE_ECKE: f64 = 4.0;
/// Grundplatte: Grat am Rand.
pub const PLATTE_GRAT: f64 = 0.05;
/// Durchmesser der Senkung für die Schraube.
pub const SENKUNG_D: f64 = 8.0;
