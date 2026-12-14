//! Die zwei Dialoge (Behälter, Grundplatte) und das Auslesen ihrer Werte.
//!
//! Felder, die für die gewählte Ausführung nicht gelten, fehlen im Dialog; ihre Werte hält das
//! Plug-in im Zustand (`lib.rs`) und gibt sie beim Wechsel zurück.

use crate::params::{
    Ausfuehrung, BehaelterWerte, FAECHER_MAX, HOEHE_MAX, HOEHE_MIN, PlatteWerte, ZELLEN_MAX,
};
use planora_plugin::types::{Dialog, Field, FieldKind, FieldValue, NumberField, OptionItem, Unit};

/// Kennung des Behälter-Dialogs.
pub const DIALOG_BEHAELTER: &str = "behaelter";
/// Kennung des Grundplatten-Dialogs.
pub const DIALOG_PLATTE: &str = "grundplatte";

/// Die Zahlen von `von` bis `bis` als Auswahl; die Beschriftung kommt aus `zahl-<n>`.
fn zahlen(von: u8, bis: u8) -> Vec<OptionItem> {
    (von..=bis)
        .map(|n| OptionItem {
            id: n.to_string(),
            label_key: format!("zahl-{n}"),
        })
        .collect()
}

fn auswahl(id: &str, label: &str, optionen: Vec<OptionItem>, gewaehlt: &str) -> Field {
    Field {
        id: id.into(),
        label_key: label.into(),
        kind: FieldKind::Choice((optionen, gewaehlt.into())),
    }
}

fn zahl_auswahl(id: &str, label: &str, von: u8, bis: u8, gewaehlt: u8) -> Field {
    auswahl(id, label, zahlen(von, bis), &gewaehlt.to_string())
}

fn schalter(id: &str, label: &str, an: bool) -> Field {
    Field {
        id: id.into(),
        label_key: label.into(),
        kind: FieldKind::Toggle(an),
    }
}

fn laenge(id: &str, label: &str, value: f64) -> Field {
    Field {
        id: id.into(),
        label_key: label.into(),
        kind: FieldKind::Number(NumberField {
            value,
            unit: Unit::Length,
            formula: String::new(),
        }),
    }
}

/// Die zwei Felder für Magnet-⌀ und Magnet-Tiefe.
fn magnetfelder(d: f64, tiefe: f64) -> [Field; 2] {
    [
        laenge("magnet_d", "feld-magnet-d", d),
        laenge("magnet_tiefe", "feld-magnet-tiefe", tiefe),
    ]
}

fn option(id: &str, label: &str) -> OptionItem {
    OptionItem {
        id: id.into(),
        label_key: label.into(),
    }
}

/// Der Behälter-Dialog; `bearbeiten`: Titel „… bearbeiten“.
pub fn behaelter(w: &BehaelterWerte, bearbeiten: bool) -> Dialog {
    let voll = w.ausfuehrung == Ausfuehrung::Voll;
    let mut fields = vec![
        laenge("raster_x", "feld-raster-x", w.raster_x),
        laenge("raster_y", "feld-raster-y", w.raster_y),
        zahl_auswahl("breite", "feld-breite", 1, ZELLEN_MAX, w.breite),
        zahl_auswahl("tiefe", "feld-tiefe", 1, ZELLEN_MAX, w.tiefe),
        zahl_auswahl("hoehe", "feld-hoehe", HOEHE_MIN, HOEHE_MAX, w.hoehe),
        laenge("einheit", "feld-einheit", w.einheit),
        auswahl(
            "ausfuehrung",
            "feld-ausfuehrung",
            vec![option("hohl", "opt-hohl"), option("voll", "opt-voll")],
            if voll { "voll" } else { "hohl" },
        ),
        schalter("lippe", "feld-lippe", w.lippe),
        schalter("magnete", "feld-magnete", w.magnete),
    ];
    // Die Magnetmaße gibt es nur bei eingeschalteten Magnetlöchern (auch beim Vollblock).
    if w.magnete {
        fields.extend(magnetfelder(w.magnet_d, w.magnet_tiefe));
    }
    fields.push(schalter("schrauben", "feld-schrauben", w.schrauben));
    if !voll {
        fields.extend([
            laenge("wand", "feld-wand", w.wand),
            zahl_auswahl("faecher_x", "feld-faecher-x", 1, FAECHER_MAX, w.faecher_x),
            zahl_auswahl("faecher_y", "feld-faecher-y", 1, FAECHER_MAX, w.faecher_y),
            schalter("leiste", "feld-leiste", w.leiste),
            laenge("leiste_tiefe", "feld-leiste-tiefe", w.leiste_tiefe),
            schalter("mulde", "feld-mulde", w.mulde),
        ]);
    }
    Dialog {
        id: DIALOG_BEHAELTER.into(),
        title_key: if bearbeiten {
            "titel-behaelter-bearbeiten"
        } else {
            "titel-behaelter"
        }
        .into(),
        fields,
    }
}

/// Der Grundplatten-Dialog; `bearbeiten`: Titel „… bearbeiten“.
pub fn platte(w: &PlatteWerte, bearbeiten: bool) -> Dialog {
    // Magnet- und Schraubenlöcher gibt es in beiden Ausführungen (bei der schlanken Platte als
    // Inseln); die Magnetmaße nur bei eingeschalteten Magnetlöchern.
    let mut fields = vec![
        laenge("raster_x", "feld-raster-x", w.raster_x),
        laenge("raster_y", "feld-raster-y", w.raster_y),
        zahl_auswahl("breite", "feld-breite", 1, ZELLEN_MAX, w.breite),
        zahl_auswahl("tiefe", "feld-tiefe", 1, ZELLEN_MAX, w.tiefe),
        auswahl(
            "ausfuehrung",
            "feld-ausfuehrung",
            vec![
                option("schlank", "opt-schlank"),
                option("boden", "opt-boden"),
            ],
            if w.mit_boden { "boden" } else { "schlank" },
        ),
        schalter("magnete", "feld-magnete", w.magnete),
    ];
    if w.magnete {
        fields.extend(magnetfelder(w.magnet_d, w.magnet_tiefe));
    }
    fields.push(schalter("schrauben", "feld-schrauben", w.schrauben));
    Dialog {
        id: DIALOG_PLATTE.into(),
        title_key: if bearbeiten {
            "titel-grundplatte-bearbeiten"
        } else {
            "titel-grundplatte"
        }
        .into(),
        fields,
    }
}

/// Eine Auswahl als kleine Zahl; was nicht lesbar ist, wird 0 und fällt in `pruefen` durch.
fn klein(s: &str) -> u8 {
    s.parse().unwrap_or(0)
}

/// Die Werte aus Feldern des Behälter-Dialogs; was fehlt oder nicht passt, bleibt wie in `alt`.
pub fn behaelter_aus(values: &[(String, FieldValue)], alt: &BehaelterWerte) -> BehaelterWerte {
    let mut w = *alt;
    for (feld, wert) in values {
        match (feld.as_str(), wert) {
            ("breite", FieldValue::Choice(s)) => w.breite = klein(s),
            ("tiefe", FieldValue::Choice(s)) => w.tiefe = klein(s),
            ("hoehe", FieldValue::Choice(s)) => w.hoehe = klein(s),
            ("faecher_x", FieldValue::Choice(s)) => w.faecher_x = klein(s),
            ("faecher_y", FieldValue::Choice(s)) => w.faecher_y = klein(s),
            ("ausfuehrung", FieldValue::Choice(s)) => {
                w.ausfuehrung = if s == "voll" {
                    Ausfuehrung::Voll
                } else {
                    Ausfuehrung::Hohl
                };
            }
            ("lippe", FieldValue::Toggle(b)) => w.lippe = *b,
            ("magnete", FieldValue::Toggle(b)) => w.magnete = *b,
            ("schrauben", FieldValue::Toggle(b)) => w.schrauben = *b,
            ("leiste", FieldValue::Toggle(b)) => w.leiste = *b,
            ("mulde", FieldValue::Toggle(b)) => w.mulde = *b,
            ("wand", FieldValue::Number((x, _))) => w.wand = *x,
            ("leiste_tiefe", FieldValue::Number((x, _))) => w.leiste_tiefe = *x,
            ("raster_x", FieldValue::Number((x, _))) => w.raster_x = *x,
            ("raster_y", FieldValue::Number((x, _))) => w.raster_y = *x,
            ("einheit", FieldValue::Number((x, _))) => w.einheit = *x,
            ("magnet_d", FieldValue::Number((x, _))) => w.magnet_d = *x,
            ("magnet_tiefe", FieldValue::Number((x, _))) => w.magnet_tiefe = *x,
            _ => {}
        }
    }
    w
}

/// Die Werte aus Feldern des Grundplatten-Dialogs; was fehlt, bleibt wie in `alt`.
pub fn platte_aus(values: &[(String, FieldValue)], alt: &PlatteWerte) -> PlatteWerte {
    let mut w = *alt;
    for (feld, wert) in values {
        match (feld.as_str(), wert) {
            ("breite", FieldValue::Choice(s)) => w.breite = klein(s),
            ("tiefe", FieldValue::Choice(s)) => w.tiefe = klein(s),
            ("ausfuehrung", FieldValue::Choice(s)) => w.mit_boden = s == "boden",
            ("magnete", FieldValue::Toggle(b)) => w.magnete = *b,
            ("schrauben", FieldValue::Toggle(b)) => w.schrauben = *b,
            ("raster_x", FieldValue::Number((x, _))) => w.raster_x = *x,
            ("raster_y", FieldValue::Number((x, _))) => w.raster_y = *x,
            ("magnet_d", FieldValue::Number((x, _))) => w.magnet_d = *x,
            ("magnet_tiefe", FieldValue::Number((x, _))) => w.magnet_tiefe = *x,
            _ => {}
        }
    }
    w
}
