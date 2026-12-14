//! Die zuletzt benutzten Maße (Raster, Höheneinheit, Magnetmaße): Sie stehen in der Datei
//! `zuletzt` im Datenordner des Plug-ins und füllen jeden neuen Dialog vor.
//!
//! Format: Byte 0 Formatnummer, danach 5 × f64 little endian (Raster x, Raster y, Höheneinheit,
//! Magnet-⌀, Magnet-Tiefe).

use crate::masse::{
    EINHEIT_MAX, EINHEIT_MIN, EINHEIT_VORGABE, MAGNET_D_MAX, MAGNET_D_MIN, MAGNET_D_VORGABE,
    MAGNET_TIEFE_MAX, MAGNET_TIEFE_MIN, MAGNET_TIEFE_VORGABE, RASTER_MAX, RASTER_MIN,
    RASTER_VORGABE,
};
use crate::params::{BehaelterWerte, PlatteWerte};

/// Name der Datei im Datenordner.
pub const DATEI: &str = "zuletzt";
/// Formatnummer im ersten Byte.
const FORMAT: u8 = 1;
/// Länge der Datei: Formatbyte und fünf Zahlen.
const LAENGE: usize = 1 + 5 * 8;

/// Die gemerkten Maße.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zuletzt {
    pub raster_x: f64,
    pub raster_y: f64,
    pub einheit: f64,
    pub magnet_d: f64,
    pub magnet_tiefe: f64,
}

impl Default for Zuletzt {
    fn default() -> Self {
        Self {
            raster_x: RASTER_VORGABE,
            raster_y: RASTER_VORGABE,
            einheit: EINHEIT_VORGABE,
            magnet_d: MAGNET_D_VORGABE,
            magnet_tiefe: MAGNET_TIEFE_VORGABE,
        }
    }
}

/// `wert`, wenn er im erlaubten Bereich liegt (NaN fällt durch), sonst `vorgabe`.
fn oder(wert: f64, min: f64, max: f64, vorgabe: f64) -> f64 {
    if (min..=max).contains(&wert) {
        wert
    } else {
        vorgabe
    }
}

impl Zuletzt {
    /// Liest die Bytes der Datei. Bei falscher Länge oder Formatnummer gelten alle Vorgaben, sonst
    /// je Wert der Wert, wenn er im erlaubten Bereich liegt, sonst seine Vorgabe.
    pub fn lesen(b: &[u8]) -> Self {
        let vorgabe = Self::default();
        if b.len() != LAENGE || b[0] != FORMAT {
            return vorgabe;
        }
        let f8 = |i: usize| f64::from_le_bytes(b[1 + 8 * i..9 + 8 * i].try_into().unwrap());
        Self {
            raster_x: oder(f8(0), RASTER_MIN, RASTER_MAX, vorgabe.raster_x),
            raster_y: oder(f8(1), RASTER_MIN, RASTER_MAX, vorgabe.raster_y),
            einheit: oder(f8(2), EINHEIT_MIN, EINHEIT_MAX, vorgabe.einheit),
            magnet_d: oder(f8(3), MAGNET_D_MIN, MAGNET_D_MAX, vorgabe.magnet_d),
            magnet_tiefe: oder(
                f8(4),
                MAGNET_TIEFE_MIN,
                MAGNET_TIEFE_MAX,
                vorgabe.magnet_tiefe,
            ),
        }
    }

    /// Die Bytes für die Datei.
    pub fn kodieren(&self) -> Vec<u8> {
        let mut b = Vec::with_capacity(LAENGE);
        b.push(FORMAT);
        for v in [
            self.raster_x,
            self.raster_y,
            self.einheit,
            self.magnet_d,
            self.magnet_tiefe,
        ] {
            b.extend(v.to_le_bytes());
        }
        b
    }

    /// Ein neuer Behälter mit diesen Maßen, sonst mit den Vorgaben.
    pub fn behaelter(&self) -> BehaelterWerte {
        BehaelterWerte {
            raster_x: self.raster_x,
            raster_y: self.raster_y,
            einheit: self.einheit,
            magnet_d: self.magnet_d,
            magnet_tiefe: self.magnet_tiefe,
            ..BehaelterWerte::default()
        }
    }

    /// Eine neue Grundplatte mit diesen Maßen (die Einheit hat sie nicht), sonst mit den Vorgaben.
    pub fn platte(&self) -> PlatteWerte {
        PlatteWerte {
            raster_x: self.raster_x,
            raster_y: self.raster_y,
            magnet_d: self.magnet_d,
            magnet_tiefe: self.magnet_tiefe,
            ..PlatteWerte::default()
        }
    }

    /// Übernimmt die Maße eines Behälters (alle fünf).
    pub fn aus_behaelter(w: &BehaelterWerte) -> Self {
        Self {
            raster_x: w.raster_x,
            raster_y: w.raster_y,
            einheit: w.einheit,
            magnet_d: w.magnet_d,
            magnet_tiefe: w.magnet_tiefe,
        }
    }

    /// Übernimmt die Maße einer Grundplatte; die Einheit bleibt, wie sie war.
    pub fn mit_platte(&self, w: &PlatteWerte) -> Self {
        Self {
            raster_x: w.raster_x,
            raster_y: w.raster_y,
            magnet_d: w.magnet_d,
            magnet_tiefe: w.magnet_tiefe,
            ..*self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rundreise() {
        let z = Zuletzt {
            raster_x: 50.0,
            raster_y: 40.0,
            einheit: 9.0,
            magnet_d: 5.0,
            magnet_tiefe: 3.0,
        };
        assert_eq!(Zuletzt::lesen(&z.kodieren()), z);
    }

    #[test]
    fn falsche_laenge_oder_format_ergibt_vorgaben() {
        let mut b = Zuletzt {
            raster_x: 50.0,
            ..Zuletzt::default()
        }
        .kodieren();
        assert_eq!(Zuletzt::lesen(&b[..40]), Zuletzt::default());
        assert_eq!(Zuletzt::lesen(&[]), Zuletzt::default());
        b[0] = 2;
        assert_eq!(Zuletzt::lesen(&b), Zuletzt::default());
    }

    #[test]
    fn ungueltiger_wert_ergibt_nur_seine_vorgabe() {
        let z = Zuletzt {
            raster_x: 500.0,
            raster_y: 50.0,
            einheit: f64::NAN,
            magnet_d: 5.0,
            magnet_tiefe: 0.0,
        };
        let g = Zuletzt::lesen(&z.kodieren());
        assert_eq!(g.raster_x, RASTER_VORGABE);
        assert_eq!(g.raster_y, 50.0);
        assert_eq!(g.einheit, EINHEIT_VORGABE);
        assert_eq!(g.magnet_d, 5.0);
        assert_eq!(g.magnet_tiefe, MAGNET_TIEFE_VORGABE);
    }

    #[test]
    fn platte_behaelt_die_einheit() {
        let z = Zuletzt {
            einheit: 9.0,
            ..Zuletzt::default()
        };
        let w = PlatteWerte {
            raster_x: 50.0,
            ..PlatteWerte::default()
        };
        let n = z.mit_platte(&w);
        assert_eq!((n.raster_x, n.einheit), (50.0, 9.0));
    }
}
