//! Werte der beiden Teile und ihr Byteformat. Die Bytes liegen in den Nutzerdokumenten, das
//! Format ist deshalb fest: Byte 0 Formatnummer, Byte 1 Art, danach die Werte (f64 little endian).
//! Länge in mm.

use crate::masse::{
    EINHEIT_MAX, EINHEIT_MIN, EINHEIT_VORGABE, HOEHE_MIN_MM, LEISTE_TIEFE_MAX, LEISTE_TIEFE_MIN,
    LUFT, MAGNET_D_MAX, MAGNET_D_MIN, MAGNET_D_VORGABE, MAGNET_TIEFE_MAX, MAGNET_TIEFE_MIN,
    MAGNET_TIEFE_VORGABE, RASTER_MAX, RASTER_MIN, RASTER_VORGABE, TRENNWAND, WAND_MAX, WAND_MIN,
    WAND_VORGABE,
};

/// Formatnummer im ersten Byte.
pub const FORMAT: u8 = 2;
/// Ältere Formatnummer: ohne Raster, Einheit und Magnetmaße (diese Werte gelten dann als Vorgabe).
const FORMAT_1: u8 = 1;
const ART_BEHAELTER: u8 = 1;
const ART_PLATTE: u8 = 2;
/// Länge der Bytes eines Behälters (Format 2: 24 Bytes wie Format 1, dann Raster x, Raster y,
/// Höheneinheit, Magnet-⌀, Magnet-Tiefe als f64).
const LAENGE_BEHAELTER: usize = 64;
/// Länge der Bytes eines Behälters im Format 1.
const LAENGE_BEHAELTER_1: usize = 24;
/// Länge der Bytes einer Grundplatte (Format 2: 5 Bytes wie Format 1, dann Raster x, Raster y,
/// Magnet-⌀, Magnet-Tiefe als f64).
const LAENGE_PLATTE: usize = 37;
/// Länge der Bytes einer Grundplatte im Format 1.
const LAENGE_PLATTE_1: usize = 5;

/// Größte Zellenzahl je Richtung (Messung: mehr als 6 × 6 Zellen braucht über 3 s Rechenzeit).
pub const ZELLEN_MAX: u8 = 6;
/// Höhe in Einheiten: Bereich.
pub const HOEHE_MIN: u8 = 2;
/// Höhe in Einheiten: Bereich.
pub const HOEHE_MAX: u8 = 20;
/// Größte Fächerzahl je Richtung.
pub const FAECHER_MAX: u8 = 10;
/// Kleinste Fachbreite.
pub const FACH_MIN: f64 = 5.0;

/// Hohl (mit Innenraum) oder voll.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ausfuehrung {
    Hohl,
    Voll,
}

/// Fehler einer Prüfung: Schlüssel und Platzhalter; übersetzt wird erst im Plug-in (`tr!`
/// braucht einen Host).
#[derive(Clone, Debug, PartialEq)]
pub struct Fehler {
    pub key: &'static str,
    pub args: Vec<(&'static str, String)>,
}

fn fehler(key: &'static str, args: &[(&'static str, String)]) -> Option<Fehler> {
    Some(Fehler {
        key,
        args: args.to_vec(),
    })
}

fn groesse(min: impl ToString, max: impl ToString) -> Option<Fehler> {
    fehler(
        "fehler-groesse",
        &[("min", min.to_string()), ("max", max.to_string())],
    )
}

/// Fehler mit Feld und Bereich; `contains` ist bei NaN falsch, NaN fällt also durch.
fn bereich(key: &'static str, wert: f64, min: f64, max: f64) -> Option<Fehler> {
    if (min..=max).contains(&wert) {
        None
    } else {
        fehler(key, &[("min", min.to_string()), ("max", max.to_string())])
    }
}

/// Prüft Raster x/y.
fn raster_pruefen(x: f64, y: f64) -> Option<Fehler> {
    bereich("fehler-raster", x, RASTER_MIN, RASTER_MAX)
        .or_else(|| bereich("fehler-raster", y, RASTER_MIN, RASTER_MAX))
}

/// Prüft Magnet-⌀ und Magnet-Tiefe.
fn magnet_pruefen(d: f64, tiefe: f64) -> Option<Fehler> {
    bereich("fehler-magnet-d", d, MAGNET_D_MIN, MAGNET_D_MAX).or_else(|| {
        bereich(
            "fehler-magnet-tiefe",
            tiefe,
            MAGNET_TIEFE_MIN,
            MAGNET_TIEFE_MAX,
        )
    })
}

/// Werte eines Behälters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BehaelterWerte {
    pub breite: u8,
    pub tiefe: u8,
    pub hoehe: u8,
    pub ausfuehrung: Ausfuehrung,
    pub lippe: bool,
    pub magnete: bool,
    pub schrauben: bool,
    pub wand: f64,
    pub faecher_x: u8,
    pub faecher_y: u8,
    pub leiste: bool,
    pub leiste_tiefe: f64,
    pub mulde: bool,
    pub raster_x: f64,
    pub raster_y: f64,
    pub einheit: f64,
    pub magnet_d: f64,
    pub magnet_tiefe: f64,
}

impl Default for BehaelterWerte {
    fn default() -> Self {
        Self {
            breite: 2,
            tiefe: 1,
            hoehe: 3,
            ausfuehrung: Ausfuehrung::Hohl,
            lippe: true,
            magnete: false,
            schrauben: false,
            wand: WAND_VORGABE,
            faecher_x: 1,
            faecher_y: 1,
            leiste: false,
            leiste_tiefe: LEISTE_TIEFE_MAX,
            mulde: false,
            raster_x: RASTER_VORGABE,
            raster_y: RASTER_VORGABE,
            einheit: EINHEIT_VORGABE,
            magnet_d: MAGNET_D_VORGABE,
            magnet_tiefe: MAGNET_TIEFE_VORGABE,
        }
    }
}

/// Werte einer Grundplatte.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlatteWerte {
    pub breite: u8,
    pub tiefe: u8,
    pub mit_boden: bool,
    pub magnete: bool,
    pub schrauben: bool,
    pub raster_x: f64,
    pub raster_y: f64,
    pub magnet_d: f64,
    pub magnet_tiefe: f64,
}

impl Default for PlatteWerte {
    fn default() -> Self {
        Self {
            breite: 3,
            tiefe: 3,
            mit_boden: false,
            magnete: false,
            schrauben: false,
            raster_x: RASTER_VORGABE,
            raster_y: RASTER_VORGABE,
            magnet_d: MAGNET_D_VORGABE,
            magnet_tiefe: MAGNET_TIEFE_VORGABE,
        }
    }
}

/// Ein Teil, wie es in den params eines Körpers steht.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Teil {
    Behaelter(BehaelterWerte),
    Platte(PlatteWerte),
}

impl Teil {
    /// Die Bytes für die params.
    pub fn kodieren(&self) -> Vec<u8> {
        match self {
            Teil::Behaelter(w) => {
                let mut b = Vec::with_capacity(LAENGE_BEHAELTER);
                b.extend([FORMAT, ART_BEHAELTER, w.breite, w.tiefe, w.hoehe]);
                let schalter = u8::from(w.ausfuehrung == Ausfuehrung::Voll)
                    | u8::from(w.lippe) << 1
                    | u8::from(w.magnete) << 2
                    | u8::from(w.schrauben) << 3
                    | u8::from(w.leiste) << 4
                    | u8::from(w.mulde) << 5;
                b.extend([schalter, w.faecher_x, w.faecher_y]);
                b.extend(w.wand.to_le_bytes());
                b.extend(w.leiste_tiefe.to_le_bytes());
                for v in [
                    w.raster_x,
                    w.raster_y,
                    w.einheit,
                    w.magnet_d,
                    w.magnet_tiefe,
                ] {
                    b.extend(v.to_le_bytes());
                }
                b
            }
            Teil::Platte(w) => {
                let schalter =
                    u8::from(w.mit_boden) | u8::from(w.magnete) << 1 | u8::from(w.schrauben) << 2;
                let mut b = vec![FORMAT, ART_PLATTE, w.breite, w.tiefe, schalter];
                for v in [w.raster_x, w.raster_y, w.magnet_d, w.magnet_tiefe] {
                    b.extend(v.to_le_bytes());
                }
                b
            }
        }
    }

    /// Liest params (Format 1 und 2); `None` bei falscher Länge, Formatnummer, Art, unbekannten
    /// Bits oder Werten, die nicht endlich sind. Format 1 hat keine Raster-, Einheit- und
    /// Magnetwerte, dort gelten die Vorgaben.
    pub fn lesen(b: &[u8]) -> Option<Teil> {
        if b.len() < 2 || (b[0] != FORMAT && b[0] != FORMAT_1) {
            return None;
        }
        let neu = b[0] == FORMAT;
        // Liest einen f64 und verwirft NaN und ±∞.
        let f8 = |von: usize| {
            let v = f64::from_le_bytes(b[von..von + 8].try_into().unwrap());
            v.is_finite().then_some(v)
        };
        match (b[1], b.len()) {
            (ART_BEHAELTER, l)
                if l == if neu {
                    LAENGE_BEHAELTER
                } else {
                    LAENGE_BEHAELTER_1
                } =>
            {
                let s = b[5];
                if s & 0b1100_0000 != 0 {
                    return None;
                }
                let mut w = BehaelterWerte {
                    breite: b[2],
                    tiefe: b[3],
                    hoehe: b[4],
                    ausfuehrung: if s & 1 != 0 {
                        Ausfuehrung::Voll
                    } else {
                        Ausfuehrung::Hohl
                    },
                    lippe: s & 0b10 != 0,
                    magnete: s & 0b100 != 0,
                    schrauben: s & 0b1000 != 0,
                    leiste: s & 0b1_0000 != 0,
                    mulde: s & 0b10_0000 != 0,
                    faecher_x: b[6],
                    faecher_y: b[7],
                    wand: f8(8)?,
                    leiste_tiefe: f8(16)?,
                    ..BehaelterWerte::default()
                };
                if neu {
                    w.raster_x = f8(24)?;
                    w.raster_y = f8(32)?;
                    w.einheit = f8(40)?;
                    w.magnet_d = f8(48)?;
                    w.magnet_tiefe = f8(56)?;
                }
                Some(Teil::Behaelter(w))
            }
            (ART_PLATTE, l) if l == if neu { LAENGE_PLATTE } else { LAENGE_PLATTE_1 } => {
                let s = b[4];
                if s & !0b111 != 0 {
                    return None;
                }
                let mut w = PlatteWerte {
                    breite: b[2],
                    tiefe: b[3],
                    mit_boden: s & 1 != 0,
                    magnete: s & 0b10 != 0,
                    schrauben: s & 0b100 != 0,
                    ..PlatteWerte::default()
                };
                if neu {
                    w.raster_x = f8(5)?;
                    w.raster_y = f8(13)?;
                    w.magnet_d = f8(21)?;
                    w.magnet_tiefe = f8(29)?;
                }
                Some(Teil::Platte(w))
            }
            _ => None,
        }
    }
}

impl BehaelterWerte {
    /// Prüft die Werte; `None` heißt: in Ordnung.
    pub fn pruefen(&self) -> Option<Fehler> {
        if !(1..=ZELLEN_MAX).contains(&self.breite) || !(1..=ZELLEN_MAX).contains(&self.tiefe) {
            return groesse(1, ZELLEN_MAX);
        }
        if !(HOEHE_MIN..=HOEHE_MAX).contains(&self.hoehe) {
            return groesse(HOEHE_MIN, HOEHE_MAX);
        }
        // Diese Felder sind immer sichtbar, auch beim Vollblock.
        if let Some(f) = raster_pruefen(self.raster_x, self.raster_y) {
            return Some(f);
        }
        if let Some(f) = bereich("fehler-einheit", self.einheit, EINHEIT_MIN, EINHEIT_MAX) {
            return Some(f);
        }
        let hoehe_mm = f64::from(self.hoehe) * self.einheit;
        if hoehe_mm < HOEHE_MIN_MM {
            return fehler("fehler-hoehe-mm", &[("min", HOEHE_MIN_MM.to_string())]);
        }
        // Magnetwerte sind nur sichtbar (und damit geprüft), wenn die Magnetlöcher an sind.
        if self.magnete {
            let f = magnet_pruefen(self.magnet_d, self.magnet_tiefe);
            if f.is_some() {
                return f;
            }
        }
        // Ausgeblendete Felder (Vollblock) prüft niemand; bei „Leiste aus“ bleibt die Tiefe sichtbar, wird aber nicht geprüft: Der Nutzer könnte sie
        // nicht mehr ändern.
        if self.ausfuehrung == Ausfuehrung::Voll {
            return None;
        }
        // `contains` ist bei NaN falsch, NaN fällt also durch.
        if !(WAND_MIN..=WAND_MAX).contains(&self.wand) {
            return fehler(
                "fehler-wand",
                &[("min", WAND_MIN.to_string()), ("max", WAND_MAX.to_string())],
            );
        }
        if self.leiste && !(LEISTE_TIEFE_MIN..=LEISTE_TIEFE_MAX).contains(&self.leiste_tiefe) {
            return fehler(
                "fehler-leiste",
                &[
                    ("min", LEISTE_TIEFE_MIN.to_string()),
                    ("max", LEISTE_TIEFE_MAX.to_string()),
                ],
            );
        }
        let fach_fehler = || {
            fehler(
                "fehler-faecher",
                &[
                    ("max", FAECHER_MAX.to_string()),
                    ("min_breite", FACH_MIN.to_string()),
                ],
            )
        };
        for (zellen, faecher, raster) in [
            (self.breite, self.faecher_x, self.raster_x),
            (self.tiefe, self.faecher_y, self.raster_y),
        ] {
            if !(1..=FAECHER_MAX).contains(&faecher) {
                return fach_fehler();
            }
            let innen = raster * f64::from(zellen) - 2.0 * LUFT - 2.0 * self.wand;
            let f = f64::from(faecher);
            let breite = (innen - (f - 1.0) * TRENNWAND) / f;
            // Vergleich so herum, damit NaN durchfällt.
            if breite.partial_cmp(&FACH_MIN).is_none_or(|o| o.is_lt()) {
                return fach_fehler();
            }
        }
        None
    }
}

impl PlatteWerte {
    /// Prüft die Werte; `None` heißt: in Ordnung.
    pub fn pruefen(&self) -> Option<Fehler> {
        if !(1..=ZELLEN_MAX).contains(&self.breite) || !(1..=ZELLEN_MAX).contains(&self.tiefe) {
            return groesse(1, ZELLEN_MAX);
        }
        if let Some(f) = raster_pruefen(self.raster_x, self.raster_y) {
            return Some(f);
        }
        // Magnetwerte sind nur sichtbar (und damit geprüft), wenn die Magnetlöcher an sind.
        if self.magnete {
            return magnet_pruefen(self.magnet_d, self.magnet_tiefe);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alles_an() -> BehaelterWerte {
        BehaelterWerte {
            breite: 4,
            tiefe: 3,
            hoehe: 9,
            ausfuehrung: Ausfuehrung::Voll,
            lippe: true,
            magnete: true,
            schrauben: true,
            wand: 1.5,
            faecher_x: 3,
            faecher_y: 2,
            leiste: true,
            leiste_tiefe: 10.25,
            mulde: true,
            raster_x: 50.0,
            raster_y: 42.0,
            einheit: 6.0,
            magnet_d: 8.0,
            magnet_tiefe: 3.0,
        }
    }

    #[test]
    fn voll_prueft_ausgeblendete_felder_nicht() {
        let w = BehaelterWerte {
            breite: 1,
            ausfuehrung: Ausfuehrung::Voll,
            wand: 3.0,
            faecher_x: 10,
            ..Default::default()
        };
        assert_eq!(w.pruefen(), None);
    }

    #[test]
    fn leiste_aus_prueft_tiefe_nicht() {
        let w = BehaelterWerte {
            leiste: false,
            leiste_tiefe: 99.0,
            ..Default::default()
        };
        assert_eq!(w.pruefen(), None);
        let an = BehaelterWerte { leiste: true, ..w };
        assert!(an.pruefen().is_some());
    }

    #[test]
    fn behaelter_hin_und_zurueck() {
        for w in [BehaelterWerte::default(), alles_an()] {
            let b = Teil::Behaelter(w).kodieren();
            assert_eq!(b.len(), 64);
            assert_eq!(Teil::lesen(&b), Some(Teil::Behaelter(w)));
        }
        // Voll allein setzt nur Bit 0.
        let w = BehaelterWerte {
            ausfuehrung: Ausfuehrung::Voll,
            lippe: false,
            ..Default::default()
        };
        assert_eq!(Teil::Behaelter(w).kodieren()[5], 1);
    }

    #[test]
    fn platte_hin_und_zurueck() {
        for w in [
            PlatteWerte::default(),
            PlatteWerte {
                breite: 5,
                tiefe: 7,
                mit_boden: true,
                magnete: true,
                schrauben: true,
                raster_x: 50.0,
                raster_y: 42.0,
                magnet_d: 8.0,
                magnet_tiefe: 3.0,
            },
        ] {
            let b = Teil::Platte(w).kodieren();
            assert_eq!(b.len(), 37);
            assert_eq!(Teil::lesen(&b), Some(Teil::Platte(w)));
        }
    }

    #[test]
    fn kaputte_params_sind_none() {
        assert_eq!(Teil::lesen(&[]), None);
        assert_eq!(Teil::lesen(&[1]), None);
        let mut b = Teil::Behaelter(alles_an()).kodieren();
        let mut falsch = b.clone();
        falsch[0] = 3;
        assert_eq!(Teil::lesen(&falsch), None);
        assert_eq!(Teil::lesen(&[2, 1, 2, 1, 3, 0, 1, 1]), None);
        assert_eq!(Teil::lesen(&b[..63]), None);
        // Format 2 mit der Länge von Format 1 und umgekehrt.
        assert_eq!(Teil::lesen(&b[..24]), None);
        let mut f1_lang = b.clone();
        f1_lang[0] = 1;
        assert_eq!(Teil::lesen(&f1_lang), None);
        // Format 1 (24 Bytes) mit NaN in wand (ab 8) oder leiste_tiefe (ab 16).
        assert!(Teil::lesen(&f1_lang[..24]).is_some());
        for von in [8, 16] {
            let mut k = f1_lang[..24].to_vec();
            k[von..von + 8].copy_from_slice(&f64::NAN.to_le_bytes());
            assert_eq!(Teil::lesen(&k), None, "Format 1, NaN ab {von}");
        }
        // NaN und ∞ in den neuen und alten Werten.
        for von in [8, 16, 24, 32, 40, 48, 56] {
            for schlecht in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let mut k = b.clone();
                k[von..von + 8].copy_from_slice(&schlecht.to_le_bytes());
                assert_eq!(Teil::lesen(&k), None);
            }
        }
        let mut lang = b.clone();
        lang.push(0);
        assert_eq!(Teil::lesen(&lang), None);
        let mut art = b.clone();
        art[1] = 3;
        assert_eq!(Teil::lesen(&art), None);
        b[5] |= 1 << 6;
        assert_eq!(Teil::lesen(&b), None);
        // Grundplatte: falsche Länge, unbekanntes Bit, Art/Länge vertauscht.
        assert_eq!(Teil::lesen(&[1, 2, 3, 3]), None);
        assert_eq!(Teil::lesen(&[1, 2, 3, 3, 0b1000]), None);
        assert_eq!(Teil::lesen(&[1, 2, 3, 3, 0, 0]), None);
        let p2 = Teil::Platte(PlatteWerte::default()).kodieren();
        assert_eq!(Teil::lesen(&p2[..36]), None);
        for von in [5, 13, 21, 29] {
            let mut k = p2.clone();
            k[von..von + 8].copy_from_slice(&f64::NAN.to_le_bytes());
            assert_eq!(Teil::lesen(&k), None);
        }
        assert_eq!(Teil::lesen(&[1, 1, 3, 3, 0]), None);
    }

    #[test]
    fn pruefen_grenzen() {
        let ok = BehaelterWerte::default();
        assert_eq!(ok.pruefen(), None);
        assert_eq!(alles_an().pruefen(), None);
        let schluessel = |w: BehaelterWerte| w.pruefen().map(|f| f.key);
        assert_eq!(
            schluessel(BehaelterWerte { breite: 0, ..ok }),
            Some("fehler-groesse")
        );
        assert_eq!(
            schluessel(BehaelterWerte { breite: 11, ..ok }),
            Some("fehler-groesse")
        );
        assert_eq!(
            schluessel(BehaelterWerte { tiefe: 0, ..ok }),
            Some("fehler-groesse")
        );
        assert_eq!(
            schluessel(BehaelterWerte { hoehe: 1, ..ok }),
            Some("fehler-groesse")
        );
        assert_eq!(
            schluessel(BehaelterWerte { hoehe: 21, ..ok }),
            Some("fehler-groesse")
        );
        assert_eq!(schluessel(BehaelterWerte { hoehe: 2, ..ok }), None);
        assert_eq!(
            schluessel(BehaelterWerte { wand: 0.79, ..ok }),
            Some("fehler-wand")
        );
        assert_eq!(
            schluessel(BehaelterWerte { wand: 2.41, ..ok }),
            Some("fehler-wand")
        );
        assert_eq!(schluessel(BehaelterWerte { wand: 0.8, ..ok }), None);
        assert_eq!(schluessel(BehaelterWerte { wand: 2.4, ..ok }), None);
        assert_eq!(
            schluessel(BehaelterWerte {
                wand: f64::NAN,
                ..ok
            }),
            Some("fehler-wand")
        );
        assert_eq!(
            schluessel(BehaelterWerte {
                leiste: true,
                leiste_tiefe: 7.9,
                ..ok
            }),
            Some("fehler-leiste")
        );
        assert_eq!(
            schluessel(BehaelterWerte {
                leiste: true,
                leiste_tiefe: 15.9,
                ..ok
            }),
            Some("fehler-leiste")
        );
        assert_eq!(
            schluessel(BehaelterWerte {
                leiste: true,
                leiste_tiefe: f64::NAN,
                ..ok
            }),
            Some("fehler-leiste")
        );
        assert_eq!(
            schluessel(BehaelterWerte {
                breite: 1,
                faecher_x: 10,
                ..ok
            }),
            Some("fehler-faecher")
        );
        assert_eq!(
            schluessel(BehaelterWerte { faecher_y: 0, ..ok }),
            Some("fehler-faecher")
        );
        assert_eq!(
            schluessel(BehaelterWerte {
                faecher_x: 11,
                breite: ZELLEN_MAX,
                ..ok
            }),
            Some("fehler-faecher")
        );
        // In y: tiefe 1 mit 8 Fächern ist zu schmal, 5 Fächer gehen.
        assert_eq!(
            schluessel(BehaelterWerte { faecher_y: 8, ..ok }),
            Some("fehler-faecher")
        );
        assert_eq!(schluessel(BehaelterWerte { faecher_y: 5, ..ok }), None);
        // Fehler tragen Platzhalter.
        let f = BehaelterWerte { wand: 3.0, ..ok }.pruefen().unwrap();
        assert_eq!(
            f.args,
            vec![("min", "0.8".to_string()), ("max", "2.4".to_string())]
        );

        let p = PlatteWerte::default();
        assert_eq!(p.pruefen(), None);
        assert!(PlatteWerte { breite: 0, ..p }.pruefen().is_some());
        assert!(
            PlatteWerte {
                tiefe: ZELLEN_MAX + 1,
                ..p
            }
            .pruefen()
            .is_some()
        );
        assert_eq!(
            PlatteWerte {
                breite: ZELLEN_MAX,
                tiefe: 1,
                ..p
            }
            .pruefen(),
            None
        );
    }

    /// Bytes eines Format-1-Behälters von Hand: 2 × 1, Höhe 3, Lippe, Fächer 1/1, Wand 0,95, Leiste 15,85.
    #[test]
    fn format1_behaelter_ergibt_vorgaben() {
        let mut b = vec![1, 1, 2, 1, 3, 0b10, 1, 1];
        b.extend(0.95_f64.to_le_bytes());
        b.extend(15.85_f64.to_le_bytes());
        assert_eq!(b.len(), 24);
        assert_eq!(
            Teil::lesen(&b),
            Some(Teil::Behaelter(BehaelterWerte::default()))
        );
        // Mit eigenen Werten: die neuen Felder bleiben Vorgabe.
        let mut c = vec![1, 1, 4, 3, 9, 0b11_1111, 3, 2];
        c.extend(1.5_f64.to_le_bytes());
        c.extend(10.25_f64.to_le_bytes());
        let Some(Teil::Behaelter(w)) = Teil::lesen(&c) else {
            panic!("Format 1 nicht lesbar");
        };
        assert_eq!((w.raster_x, w.raster_y, w.einheit), (42.0, 42.0, 7.0));
        assert_eq!((w.magnet_d, w.magnet_tiefe), (6.5, 2.4));
        assert_eq!((w.breite, w.tiefe, w.hoehe, w.wand), (4, 3, 9, 1.5));
    }

    #[test]
    fn format1_platte_ergibt_vorgaben() {
        assert_eq!(
            Teil::lesen(&[1, 2, 3, 3, 0]),
            Some(Teil::Platte(PlatteWerte::default()))
        );
        let Some(Teil::Platte(w)) = Teil::lesen(&[1, 2, 5, 7, 0b111]) else {
            panic!("Format 1 nicht lesbar");
        };
        assert_eq!((w.breite, w.tiefe), (5, 7));
        assert!(w.mit_boden && w.magnete && w.schrauben);
        assert_eq!((w.raster_x, w.raster_y), (42.0, 42.0));
        assert_eq!((w.magnet_d, w.magnet_tiefe), (6.5, 2.4));
    }

    #[test]
    fn format2_hin_und_zurueck() {
        let w = BehaelterWerte {
            raster_x: 50.0,
            raster_y: 42.0,
            einheit: 6.0,
            magnet_d: 8.0,
            magnet_tiefe: 3.0,
            ..Default::default()
        };
        let b = Teil::Behaelter(w).kodieren();
        assert_eq!(b[0], 2);
        assert_eq!(Teil::lesen(&b), Some(Teil::Behaelter(w)));
        let p = PlatteWerte {
            raster_x: 50.0,
            raster_y: 42.0,
            magnet_d: 8.0,
            magnet_tiefe: 3.0,
            ..Default::default()
        };
        let b = Teil::Platte(p).kodieren();
        assert_eq!(b[0], 2);
        assert_eq!(Teil::lesen(&b), Some(Teil::Platte(p)));
    }

    #[test]
    fn pruefen_neue_grenzen() {
        let b = BehaelterWerte::default();
        let key = |w: BehaelterWerte| w.pruefen().map(|f| f.key);
        let mit = |f: fn(&mut BehaelterWerte, f64), v: f64| {
            let mut w = BehaelterWerte { magnete: true, ..b };
            f(&mut w, v);
            key(w)
        };
        for (v, ok) in [(29.99, false), (30.0, true), (100.0, true), (100.01, false)] {
            let erwartet = if ok { None } else { Some("fehler-raster") };
            assert_eq!(mit(|w, v| w.raster_x = v, v), erwartet, "x {v}");
            assert_eq!(mit(|w, v| w.raster_y = v, v), erwartet, "y {v}");
        }
        for (v, ok) in [(4.99, false), (5.0, true), (15.0, true), (15.01, false)] {
            let erwartet = if ok { None } else { Some("fehler-einheit") };
            assert_eq!(mit(|w, v| w.einheit = v, v), erwartet, "einheit {v}");
        }
        for (v, ok) in [(2.99, false), (3.0, true), (8.0, true), (8.01, false)] {
            let erwartet = if ok { None } else { Some("fehler-magnet-d") };
            assert_eq!(mit(|w, v| w.magnet_d = v, v), erwartet, "d {v}");
        }
        for (v, ok) in [(0.99, false), (1.0, true), (4.0, true), (4.01, false)] {
            let erwartet = if ok {
                None
            } else {
                Some("fehler-magnet-tiefe")
            };
            assert_eq!(mit(|w, v| w.magnet_tiefe = v, v), erwartet, "tiefe {v}");
        }
        // h · Einheit: 2 · 6,75 = 13,5 ist zu niedrig, 2 · 7 = 14 genügt.
        let w = BehaelterWerte {
            hoehe: 2,
            einheit: 6.75,
            ..b
        };
        let f = w.pruefen().expect("13,5 mm ist zu niedrig");
        assert_eq!(f.key, "fehler-hoehe-mm");
        assert_eq!(f.args, vec![("min", "14".to_string())]);
        assert_eq!(BehaelterWerte { einheit: 7.0, ..w }.pruefen(), None);
        // NaN fällt durch.
        assert!(
            BehaelterWerte {
                raster_x: f64::NAN,
                ..b
            }
            .pruefen()
            .is_some()
        );
        assert!(
            BehaelterWerte {
                einheit: f64::NAN,
                ..b
            }
            .pruefen()
            .is_some()
        );
        // Das Raster gilt für die Fachbreite: bei 1 Zelle und 30 mm passen 5 Fächer nicht mehr (je < 5 mm).
        let eng = BehaelterWerte {
            breite: 1,
            raster_x: 30.0,
            faecher_x: 5,
            ..b
        };
        assert_eq!(key(eng), Some("fehler-faecher"));
        // Grundplatte.
        let p = PlatteWerte {
            magnete: true,
            ..Default::default()
        };
        assert_eq!(p.pruefen(), None);
        assert_eq!(
            PlatteWerte {
                raster_y: 29.9,
                ..p
            }
            .pruefen()
            .map(|f| f.key),
            Some("fehler-raster")
        );
        assert_eq!(
            PlatteWerte { magnet_d: 8.1, ..p }.pruefen().map(|f| f.key),
            Some("fehler-magnet-d")
        );
        assert_eq!(
            PlatteWerte {
                magnet_tiefe: 0.9,
                ..p
            }
            .pruefen()
            .map(|f| f.key),
            Some("fehler-magnet-tiefe")
        );
        let f = PlatteWerte {
            raster_x: 101.0,
            ..p
        }
        .pruefen()
        .unwrap();
        assert_eq!(
            f.args,
            vec![("min", "30".to_string()), ("max", "100".to_string())]
        );
    }

    #[test]
    fn magnetwerte_ohne_magnete_ungeprueft() {
        let b = BehaelterWerte {
            magnete: false,
            magnet_d: 99.0,
            magnet_tiefe: f64::NAN,
            ..Default::default()
        };
        assert_eq!(b.pruefen(), None);
        let v = BehaelterWerte {
            ausfuehrung: Ausfuehrung::Voll,
            ..b
        };
        assert_eq!(v.pruefen(), None);
        let p = PlatteWerte {
            magnete: false,
            magnet_d: 0.0,
            magnet_tiefe: 100.0,
            ..Default::default()
        };
        assert_eq!(p.pruefen(), None);
        // Mit Magneten zählen sie, auch beim Vollblock.
        assert!(BehaelterWerte { magnete: true, ..v }.pruefen().is_some());
        assert!(PlatteWerte { magnete: true, ..p }.pruefen().is_some());
    }
}
