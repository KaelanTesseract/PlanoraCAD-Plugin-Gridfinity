//! Bauanleitung der Grundplatte: Platte, je Zelle eine Tasche für den Fuß des Behälters, mit
//! Boden auch Magnet- und Schraubenlöcher. Die schlanke Platte bekommt bei Löchern je Zellecke
//! eine Insel unter dem Loch. Länge in mm, Winkel in Grad.
//!
//! Die Funktion `anleitung` ist rein (nur Rechnung, kein Aufruf des Programms). Die Taschen werden
//! von oben nach unten geschnitten (`Reverse`, Verjüngung −45°), damit jeder Schnitt nach außen
//! offen ist und kein innerer Hohlraum entsteht.

use crate::form::{eben, eingezogen, erstes_loch, gerundet, inselecken, kreis, lochlagen, voll};
use crate::masse::{
    FUSS_MITTE, FUSS_OBEN, INSEL_BODEN, INSEL_SENKUNG_BODEN, INSEL_WAND, LOCH_RAND, PLATTE_BODEN,
    PLATTE_ECKE, PLATTE_GRAT, PLATTE_PROFIL, SCHRAUBE_D, SENKUNG_D,
};
use crate::params::PlatteWerte;
use planora_plugin::Compound;
use planora_plugin::types::{CompoundRecipe, Copies, ExtrudeDirection, GridCopies, Shape, StepOp};

/// Eckenradius der Öffnung oben: 3,95, mit dem Außenradius konzentrisch.
pub const OEFFNUNG_ECKE: f64 = PLATTE_ECKE - PLATTE_GRAT;
/// Unterer 45°-Abschnitt der Tasche: 4,65 − 2,15 − 1,8 = 0,7.
pub const TASCHE_UNTEN: f64 = PLATTE_PROFIL - FUSS_OBEN - FUSS_MITTE;
/// Verjüngung der Taschenfasen (Grad); negativ, weil die Tasche nach unten enger wird.
pub const TASCHE_WINKEL: f64 = -45.0;
/// So weit reicht die untere Fase der schlanken Platte unter z = 0, damit der Schnitt sicher
/// durch die Unterseite geht.
const DURCH: f64 = 0.5;
/// Schraubenloch: um so viel tiefer als der Boden, damit es sicher unten herauskommt.
const SCHRAUBE_DURCH: f64 = 0.5;
/// Tiefe der Senkung: von ⌀ 8 auf ⌀ 3 unter 45°.
const SENKUNG_TIEFE: f64 = (SENKUNG_D - SCHRAUBE_D) / 2.0;

/// Maße der Inseln der schlanken Platte.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Insel {
    /// Eckenradius, mindestens PLATTE_ECKE; die Rundung um das Loch hat ihren Mittelpunkt in der
    /// Lochmitte.
    r: f64,
    /// Seitenlänge des Quadrats: LOCH_RAND + r.
    s: f64,
    /// Dicke, zugleich der Taschenboden (z = t).
    t: f64,
}

/// Die Inseln, wenn die Platte schlank ist und Löcher hat, sonst `None`.
fn insel(w: &PlatteWerte) -> Option<Insel> {
    if w.mit_boden || !(w.magnete || w.schrauben) {
        return None;
    }
    // Mit Magneten nie kleiner als der Eckenradius der Platte, sonst ragt die Insel in den
    // Plattenecken aus dem Umriss (Magnet-⌀ unter 4,8); die Wand ums Loch wird dann dicker.
    let (r, t) = if w.magnete {
        (
            (w.magnet_d / 2.0 + INSEL_WAND).max(PLATTE_ECKE),
            w.magnet_tiefe + INSEL_BODEN,
        )
    } else {
        (
            SENKUNG_D / 2.0 + INSEL_WAND,
            SENKUNG_TIEFE + INSEL_SENKUNG_BODEN,
        )
    };
    Some(Insel {
        r,
        s: LOCH_RAND + r,
        t,
    })
}

/// Die Bauanleitung einer Grundplatte. Schlank und ohne Löcher fehlen Inseln und Löcher ganz.
pub fn anleitung(w: &PlatteWerte) -> CompoundRecipe {
    let (nx, ny) = (u32::from(w.breite), u32::from(w.tiefe));
    let (rx, ry) = (w.raster_x, w.raster_y);
    let insel = insel(w);
    // Unter dem Profil liegt der Boden (mit Boden) oder die Inselschicht (schlank mit Löchern).
    let unten = if w.mit_boden {
        PLATTE_BODEN
    } else {
        insel.map_or(0.0, |i| i.t)
    };
    let hoehe = PLATTE_PROFIL + unten;
    let mut c = Compound::new();

    // Öffnung der Zelle (i, j), um `einzug` eingezogen.
    let zelle_bei = |i: u32, j: u32, einzug: f64| {
        let (x0, y0) = (f64::from(i) * rx, f64::from(j) * ry);
        eingezogen(
            x0 + PLATTE_GRAT,
            y0 + PLATTE_GRAT,
            x0 + rx - PLATTE_GRAT,
            y0 + ry - PLATTE_GRAT,
            OEFFNUNG_ECKE,
            einzug,
        )
    };

    let mut platte = voll(gerundet(
        0.0,
        0.0,
        rx * f64::from(nx),
        ry * f64::from(ny),
        PLATTE_ECKE,
    ));
    if insel.is_some() {
        // Schlank mit Inseln: Die Taschen enden bei z = t; unter ihnen ist die Platte je Zelle
        // offen (Loch in der Form des Taschenbodens), erst die Inseln füllen die Ecken wieder.
        platte.holes = (0..ny)
            .flat_map(|j| (0..nx).map(move |i| (i, j)))
            .map(|(i, j)| zelle_bei(i, j, FUSS_OBEN + TASCHE_UNTEN))
            .collect();
    }
    c.shape(
        "platte",
        StepOp::New,
        Shape::extrude(eben(0.0), platte, hoehe),
    );

    // Taschen je Zelle von oben nach unten; die drei Stufen liegen genau aufeinander.
    let zelle = |einzug: f64| voll(zelle_bei(0, 0, einzug));
    let raster = Copies::Grid(GridCopies {
        count_1: nx,
        count_2: ny,
        step_1: rx,
        step_2: ry,
    });
    c.shape(
        "tasche-oben",
        StepOp::Cut,
        Shape::extrude(eben(hoehe), zelle(0.0), FUSS_OBEN)
            .taper(TASCHE_WINKEL)
            .direction(ExtrudeDirection::Reverse),
    )
    .copies(raster.clone());
    c.shape(
        "tasche-mitte",
        StepOp::Cut,
        Shape::extrude(eben(hoehe - FUSS_OBEN), zelle(FUSS_OBEN), FUSS_MITTE)
            .direction(ExtrudeDirection::Reverse),
    )
    .copies(raster.clone());
    // Mit Boden oder Inseln endet die Tasche bei z = unten, schlank ohne Löcher geht sie durch.
    let tiefe_unten = if w.mit_boden || insel.is_some() {
        TASCHE_UNTEN
    } else {
        TASCHE_UNTEN + DURCH
    };
    c.shape(
        "tasche-unten",
        StepOp::Cut,
        Shape::extrude(
            eben(hoehe - FUSS_OBEN - FUSS_MITTE),
            zelle(FUSS_OBEN),
            tiefe_unten,
        )
        .taper(TASCHE_WINKEL)
        .direction(ExtrudeDirection::Reverse),
    )
    .copies(raster.clone());

    let (lx, ly) = erstes_loch();
    if let Some(i) = insel {
        // Je Zellecke ein gerundetes Quadrat von z = 0 bis z = t; es stößt an den Rahmen.
        c.shape(
            "inseln",
            StepOp::Join,
            Shape::extrude(eben(0.0), voll(gerundet(0.0, 0.0, i.s, i.s, i.r)), i.t),
        )
        .copies(inselecken(nx, ny, rx, ry, i.s));
        let loecher = lochlagen(nx, ny, rx, ry);
        if w.magnete {
            c.shape(
                "magnete",
                StepOp::Cut,
                Shape::extrude(eben(i.t), kreis(lx, ly, w.magnet_d), w.magnet_tiefe)
                    .direction(ExtrudeDirection::Reverse),
            )
            .copies(loecher.clone());
        }
        if w.schrauben {
            // Durch die ganze Insel; mit Magneten liegt der Anfang im Magnetloch.
            c.shape(
                "schrauben",
                StepOp::Cut,
                Shape::extrude(eben(i.t), kreis(lx, ly, SCHRAUBE_D), i.t + SCHRAUBE_DURCH)
                    .direction(ExtrudeDirection::Reverse),
            )
            .copies(loecher.clone());
            if !w.magnete {
                c.shape(
                    "senkung",
                    StepOp::Cut,
                    Shape::extrude(eben(i.t), kreis(lx, ly, SENKUNG_D), SENKUNG_TIEFE)
                        .taper(TASCHE_WINKEL)
                        .direction(ExtrudeDirection::Reverse),
                )
                .copies(loecher);
            }
        }
    } else if w.mit_boden {
        // Mit Boden: Magnete an den Lochlagen, Schrauben mit Senkung in der Zellmitte.
        let (mx, my) = (rx / 2.0, ry / 2.0);
        if w.magnete {
            c.shape(
                "magnete",
                StepOp::Cut,
                Shape::extrude(
                    eben(PLATTE_BODEN),
                    kreis(lx, ly, w.magnet_d),
                    w.magnet_tiefe,
                )
                .direction(ExtrudeDirection::Reverse),
            )
            .copies(lochlagen(nx, ny, rx, ry));
        }
        if w.schrauben {
            c.shape(
                "schrauben",
                StepOp::Cut,
                Shape::extrude(
                    eben(PLATTE_BODEN),
                    kreis(mx, my, SCHRAUBE_D),
                    PLATTE_BODEN + SCHRAUBE_DURCH,
                )
                .direction(ExtrudeDirection::Reverse),
            )
            .copies(raster.clone());
            c.shape(
                "senkung",
                StepOp::Cut,
                Shape::extrude(eben(PLATTE_BODEN), kreis(mx, my, SENKUNG_D), SENKUNG_TIEFE)
                    .taper(TASCHE_WINKEL)
                    .direction(ExtrudeDirection::Reverse),
            )
            .copies(raster);
        }
    }
    c.build()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::masse::{AUSSEN, LUFT};
    use planora_plugin::types::{CompoundStep, Segment, TaperedExtrude};

    fn werte(b: u8, t: u8) -> PlatteWerte {
        PlatteWerte {
            breite: b,
            tiefe: t,
            mit_boden: true,
            magnete: true,
            schrauben: true,
            ..Default::default()
        }
    }

    /// Schlanke Platte mit den gewählten Löchern.
    fn schlank(b: u8, t: u8, magnete: bool, schrauben: bool) -> PlatteWerte {
        PlatteWerte {
            breite: b,
            tiefe: t,
            mit_boden: false,
            magnete,
            schrauben,
            ..Default::default()
        }
    }

    /// Schlüssel und Segmentzahl der Außenkontur je Schritt.
    fn gestalt(w: &PlatteWerte) -> Vec<(String, usize)> {
        anleitung(w)
            .steps
            .iter()
            .map(|s| match s {
                CompoundStep::Shape(s) => match &s.shape {
                    Shape::Extrude(e) => (s.key.clone(), e.base.profile.outer.len()),
                    _ => unreachable!(),
                },
                _ => unreachable!(),
            })
            .collect()
    }

    fn schluessel(w: &PlatteWerte) -> Vec<String> {
        gestalt(w).into_iter().map(|(k, _)| k).collect()
    }

    /// Ausformung und Kopien des Schritts `key`.
    fn schritt(w: &PlatteWerte, key: &str) -> (TaperedExtrude, Copies) {
        anleitung(w)
            .steps
            .into_iter()
            .find_map(|s| match s {
                CompoundStep::Shape(s) if s.key == key => match s.shape {
                    Shape::Extrude(e) => Some((e, s.copies)),
                    _ => None,
                },
                _ => None,
            })
            .unwrap_or_else(|| panic!("Schritt {key} fehlt"))
    }

    /// Untere und obere z-Lage eines Schritts (Ebene plus Tiefe in Richtung).
    fn z_bereich(e: &TaperedExtrude) -> (f64, f64) {
        let z = e.base.plane.origin.2;
        match e.base.direction {
            ExtrudeDirection::Reverse => (z - e.base.depth, z),
            _ => (z, z + e.base.depth),
        }
    }

    /// Ausdehnung einer Kontur aus Linien und Bögen (Bögen über ihre Endpunkte reichen hier, weil
    /// jede Seite eine Linie hat).
    fn ausdehnung(kontur: &[Segment]) -> (f64, f64) {
        let (mut x, mut y) = (Vec::new(), Vec::new());
        for s in kontur {
            if let Segment::Line((x1, y1, x2, y2)) = s {
                x.extend([*x1, *x2]);
                y.extend([*y1, *y2]);
            }
        }
        let spanne = |v: &[f64]| {
            v.iter().copied().fold(f64::MIN, f64::max) - v.iter().copied().fold(f64::MAX, f64::min)
        };
        (spanne(&x), spanne(&y))
    }

    fn lagen(c: &Copies) -> &[(f64, f64, f64)] {
        match c {
            Copies::At(v) => v,
            _ => panic!("Copies::At erwartet"),
        }
    }

    fn nahe(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    /// Seite der Öffnung je Zelle oben (Raster minus Grat an beiden Seiten), bei 42 also 41,9.
    fn oeffnung(raster: f64) -> f64 {
        raster - 2.0 * PLATTE_GRAT
    }

    #[test]
    fn platte_schluessel_stabil() {
        let klein = gestalt(&werte(1, 1));
        assert_eq!(klein, gestalt(&werte(7, 5)));
        let schluessel: Vec<&str> = klein.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(
            schluessel,
            [
                "platte",
                "tasche-oben",
                "tasche-mitte",
                "tasche-unten",
                "magnete",
                "schrauben",
                "senkung"
            ]
        );
    }

    #[test]
    fn schlanke_platte_ohne_loecher_hat_nur_taschen() {
        let w = schlank(3, 3, false, false);
        assert_eq!(
            schluessel(&w),
            ["platte", "tasche-oben", "tasche-mitte", "tasche-unten"]
        );
        // Wie bisher: Höhe 4,65, keine Löcher in der Platte, untere Fase geht durch.
        let (platte, _) = schritt(&w, "platte");
        assert!(nahe(platte.base.depth, PLATTE_PROFIL) && platte.base.profile.holes.is_empty());
        let (unten, _) = schritt(&w, "tasche-unten");
        assert!(nahe(z_bereich(&unten).0, -DURCH));
    }

    #[test]
    fn inseln_nur_mit_loechern() {
        assert!(insel(&schlank(2, 2, false, false)).is_none());
        assert!(insel(&werte(2, 2)).is_none());
        let boden_ohne = PlatteWerte {
            magnete: false,
            schrauben: false,
            ..werte(2, 2)
        };
        assert!(insel(&boden_ohne).is_none());
        for (m, s) in [(true, false), (false, true), (true, true)] {
            assert!(insel(&schlank(2, 2, m, s)).is_some(), "{m} {s}");
            assert!(schluessel(&schlank(2, 2, m, s)).contains(&"inseln".to_string()));
        }
        assert!(!schluessel(&werte(2, 2)).contains(&"inseln".to_string()));
    }

    #[test]
    fn schlank_mit_inseln_schluessel() {
        let basis = [
            "platte",
            "tasche-oben",
            "tasche-mitte",
            "tasche-unten",
            "inseln",
        ];
        let mit = |rest: &[&str]| -> Vec<String> {
            basis.iter().chain(rest).map(|k| k.to_string()).collect()
        };
        assert_eq!(schluessel(&schlank(2, 2, true, false)), mit(&["magnete"]));
        assert_eq!(
            schluessel(&schlank(2, 2, false, true)),
            mit(&["schrauben", "senkung"])
        );
        assert_eq!(
            schluessel(&schlank(2, 2, true, true)),
            mit(&["magnete", "schrauben"])
        );
        // Stabil über die Größe.
        assert_eq!(
            gestalt(&schlank(1, 1, true, true)),
            gestalt(&schlank(6, 4, true, true))
        );
    }

    #[test]
    fn inselmasse_nach_spec() {
        let m = insel(&schlank(1, 1, true, false)).unwrap();
        assert!(nahe(m.r, 6.5 / 2.0 + 1.6) && nahe(m.s, 8.0 + m.r) && nahe(m.t, 2.4 + 0.6));
        let s = insel(&schlank(1, 1, false, true)).unwrap();
        assert!(nahe(s.r, 5.6) && nahe(s.s, 13.6) && nahe(s.t, 3.5));
        // Beides: Maße der Magnete.
        assert_eq!(insel(&schlank(1, 1, true, true)), Some(m));
        // Kleiner Magnet: Radius nicht unter der Plattenecke 4,0.
        let klein = PlatteWerte {
            magnet_d: 3.0,
            ..schlank(1, 1, true, false)
        };
        let k = insel(&klein).unwrap();
        assert!(nahe(k.r, PLATTE_ECKE) && nahe(k.s, 12.0));
    }

    /// Liegt (x, y) im gerundeten Rechteck (0, 0)–(b, h) mit Eckenradius r?
    fn im_umriss(x: f64, y: f64, b: f64, h: f64, r: f64) -> bool {
        let (cx, cy) = (x.clamp(r, b - r), y.clamp(r, h - r));
        x >= -1e-9 && y >= -1e-9 && x <= b + 1e-9 && y <= h + 1e-9 && {
            let (dx, dy) = (x - cx, y - cy);
            dx * dx + dy * dy <= (r + 1e-9) * (r + 1e-9)
        }
    }

    #[test]
    fn inseln_bleiben_im_plattenumriss() {
        // Magnet-⌀ 3 (kleinster Wert), 4,8 (Grenze) und die anderen Fälle, Raster 50 × 42.
        for (d, m, sch) in [
            (3.0, true, false),
            (4.8, true, true),
            (8.0, true, false),
            (6.5, false, true),
        ] {
            let w = PlatteWerte {
                raster_x: 50.0,
                raster_y: 42.0,
                magnet_d: d,
                ..schlank(3, 2, m, sch)
            };
            let (b, h) = (150.0, 84.0);
            let (e, k) = schritt(&w, "inseln");
            for o in lagen(&k) {
                for seg in &e.base.profile.outer {
                    // Punkte der Kontur: Linienenden und je Bogen 17 Punkte.
                    let punkte: Vec<(f64, f64)> = match seg {
                        Segment::Line((x1, y1, x2, y2)) => vec![(*x1, *y1), (*x2, *y2)],
                        Segment::Arc((cx, cy, r, a0, a1, _)) => (0..=16)
                            .map(|n| {
                                let a = (a0 + (a1 - a0) * f64::from(n) / 16.0).to_radians();
                                (cx + r * a.cos(), cy + r * a.sin())
                            })
                            .collect(),
                        Segment::Polyline(p) => p.clone(),
                    };
                    for (x, y) in punkte {
                        let (x, y) = (x + o.0, y + o.1);
                        assert!(
                            im_umriss(x, y, b, h, PLATTE_ECKE),
                            "⌀ {d}: ({x}, {y}) außerhalb der Platte"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn inseln_umschliessen_das_loch() {
        // Ungleiches Raster, damit x und y nicht vertauscht sein können.
        for (m, sch) in [(true, false), (false, true), (true, true)] {
            let w = PlatteWerte {
                raster_x: 50.0,
                raster_y: 42.0,
                magnet_d: 8.0,
                ..schlank(2, 3, m, sch)
            };
            let i = insel(&w).unwrap();
            let loch_r = if m { w.magnet_d / 2.0 } else { SENKUNG_D / 2.0 };
            let (insel_e, insel_k) = schritt(&w, "inseln");
            let ecken = lagen(&insel_k);
            let loecher = lochlagen(2, 3, 50.0, 42.0);
            let loecher = lagen(&loecher);
            assert_eq!(ecken.len(), 4 * 2 * 3);
            assert_eq!(ecken[0], (0.0, 0.0, 0.0));
            let boegen: Vec<(f64, f64, f64)> = insel_e
                .base
                .profile
                .outer
                .iter()
                .filter_map(|s| match s {
                    Segment::Arc((cx, cy, r, ..)) => Some((*cx, *cy, *r)),
                    _ => None,
                })
                .collect();
            assert_eq!(boegen.len(), 4);
            for (k, (o, l)) in ecken.iter().zip(loecher).enumerate() {
                let (hx, hy) = (LOCH_RAND + l.0, LOCH_RAND + l.1);
                // Eine Rundung hat ihren Mittelpunkt im Loch: Wand 1,6.
                let um_loch = boegen
                    .iter()
                    .find(|(cx, cy, _)| nahe(cx + o.0, hx) && nahe(cy + o.1, hy));
                let (.., r) = um_loch.unwrap_or_else(|| panic!("Kopie {k}: kein Bogen ums Loch"));
                assert!(nahe(r - loch_r, INSEL_WAND), "Kopie {k}");
                // Eine Ecke des Quadrats liegt in der Zellecke, auf der Seite des Lochs.
                let (zx, zy) = ((hx / 50.0).floor() * 50.0, (hy / 42.0).floor() * 42.0);
                let x_ok = if hx - zx < 25.0 {
                    nahe(o.0, zx)
                } else {
                    nahe(o.0 + i.s, zx + 50.0)
                };
                let y_ok = if hy - zy < 21.0 {
                    nahe(o.1, zy)
                } else {
                    nahe(o.1 + i.s, zy + 42.0)
                };
                assert!(x_ok && y_ok, "Kopie {k}: {o:?} nicht in der Zellecke");
                assert!(o.2 == 0.0);
            }
            // Inseln benachbarter Zellen stoßen an der Zellgrenze aneinander: Zelle (0, 0)
            // rechts vorne (Kopie 1) endet bei x = 50, Zelle (1, 0) links vorne (Kopie 4)
            // beginnt dort; ebenso in y bei 42 (Kopie 2 von Zelle (0, 0), Kopie 8 von (0, 1)).
            assert!(nahe(ecken[1].0 + i.s, 50.0) && nahe(ecken[4].0, 50.0));
            assert!(nahe(ecken[2].1 + i.s, 42.0) && nahe(ecken[8].1, 42.0));
            // Die Insel reicht von z = 0 bis z = t.
            assert_eq!(z_bereich(&insel_e), (0.0, i.t));
        }
    }

    #[test]
    fn loecher_der_schlanken_platte() {
        let w = schlank(2, 2, true, true);
        let i = insel(&w).unwrap();
        let (mag, mk) = schritt(&w, "magnete");
        assert!(nahe(z_bereich(&mag).0, i.t - w.magnet_tiefe) && nahe(z_bereich(&mag).1, i.t));
        assert!(nahe(i.t - w.magnet_tiefe, INSEL_BODEN));
        let (sch, sk) = schritt(&w, "schrauben");
        assert!(z_bereich(&sch).0 < 0.0 && nahe(z_bereich(&sch).1, i.t));
        assert_eq!(lagen(&mk), lagen(&sk));
        assert_eq!(lagen(&sk), lagen(&lochlagen(2, 2, 42.0, 42.0)));
        // Nur Schrauben: Senkung von der Inseloberkante, 1,0 bleibt darunter.
        let w = schlank(2, 2, false, true);
        let i = insel(&w).unwrap();
        let (senk, _) = schritt(&w, "senkung");
        assert_eq!(z_bereich(&senk).1, i.t);
        assert!(nahe(z_bereich(&senk).0, INSEL_SENKUNG_BODEN) && senk.taper == TASCHE_WINKEL);
    }

    #[test]
    fn fuss_passt_in_tasche() {
        // Senkrechter Abschnitt: Tasche 41,9 − 2·2,15 = 37,6, Fuß 41,5 − 2·2,15 = 37,2.
        let tasche = oeffnung(42.0) - 2.0 * FUSS_OBEN;
        let fuss = AUSSEN - 2.0 * FUSS_OBEN;
        assert!(nahe(tasche, 37.6) && nahe(fuss, 37.2));
        assert!(tasche > fuss);
        assert!(nahe(oeffnung(42.0), 41.9) && nahe(OEFFNUNG_ECKE, 3.95));
        // Profilhöhe 2,15 + 1,8 + 0,7 = 4,65; der Fuß (4,75) darf 0,1 überstehen (nicht geprüft).
        assert!(nahe(FUSS_OBEN + FUSS_MITTE + TASCHE_UNTEN, PLATTE_PROFIL));
        // Beide Fasen unter 45°, die senkrechte Stufe ohne Verjüngung.
        let winkel: Vec<(String, f64)> = anleitung(&werte(1, 1))
            .steps
            .into_iter()
            .filter_map(|s| match s {
                CompoundStep::Shape(s) if s.key.starts_with("tasche-") => match s.shape {
                    Shape::Extrude(e) => Some((s.key, e.taper)),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        assert_eq!(
            winkel,
            [
                ("tasche-oben".into(), -45.0),
                ("tasche-mitte".into(), 0.0),
                ("tasche-unten".into(), -45.0)
            ]
        );
        assert!(nahe(SENKUNG_TIEFE, 2.5));
        assert!(nahe(SENKUNG_D - 2.0 * SENKUNG_TIEFE, SCHRAUBE_D));

        // Raster 50 × 42: Tasche und Fuß je Achse aus ihrem eigenen Raster.
        for w in [
            PlatteWerte {
                raster_x: 50.0,
                raster_y: 42.0,
                ..werte(2, 3)
            },
            PlatteWerte {
                raster_x: 50.0,
                raster_y: 42.0,
                ..schlank(2, 3, true, false)
            },
        ] {
            let (platte, _) = schritt(&w, "platte");
            let (px, py) = ausdehnung(&platte.base.profile.outer);
            assert!(nahe(px, 100.0) && nahe(py, 126.0), "{px} {py}");
            let (mitte, kopien) = schritt(&w, "tasche-mitte");
            let (tx, ty) = ausdehnung(&mitte.base.profile.outer);
            for (t, r) in [(tx, 50.0), (ty, 42.0)] {
                let fuss = r - 2.0 * LUFT - 2.0 * FUSS_OBEN;
                assert!(
                    nahe(t, oeffnung(r) - 2.0 * FUSS_OBEN) && t > fuss,
                    "{t} bei {r}"
                );
            }
            assert!(matches!(
                kopien,
                Copies::Grid(GridCopies {
                    count_1: 2,
                    count_2: 3,
                    step_1: 50.0,
                    step_2: 42.0
                })
            ));
        }

        // Mit Inseln: Taschenboden = Oberkante der Inseln = t, die Platte ist 4,65 + t hoch.
        for (m, s) in [(true, false), (false, true), (true, true)] {
            let w = PlatteWerte {
                raster_x: 50.0,
                raster_y: 42.0,
                ..schlank(2, 3, m, s)
            };
            let i = insel(&w).unwrap();
            let (platte, _) = schritt(&w, "platte");
            assert!(nahe(platte.base.depth, PLATTE_PROFIL + i.t));
            let (unten, _) = schritt(&w, "tasche-unten");
            let (inseln, _) = schritt(&w, "inseln");
            assert!(nahe(z_bereich(&unten).0, i.t), "{m} {s}");
            assert!(nahe(z_bereich(&inseln).1, z_bereich(&unten).0), "{m} {s}");
            assert!(nahe(
                z_bereich(&unten).1 + FUSS_MITTE + FUSS_OBEN,
                platte.base.depth
            ));
            // Unter der Tasche ist die Platte je Zelle offen, in der Form des Taschenbodens.
            assert_eq!(platte.base.profile.holes.len(), 6);
            let (lx, ly) = ausdehnung(&platte.base.profile.holes[0]);
            let boden = |r: f64| oeffnung(r) - 2.0 * (FUSS_OBEN + TASCHE_UNTEN);
            assert!(nahe(lx, boden(50.0)) && nahe(ly, boden(42.0)));
        }
    }

    #[test]
    fn mit_boden_schrauben_in_der_zellmitte() {
        let w = PlatteWerte {
            raster_x: 50.0,
            raster_y: 42.0,
            ..werte(2, 1)
        };
        let (sch, k) = schritt(&w, "schrauben");
        match &sch.base.profile.outer[0] {
            Segment::Arc((cx, cy, ..)) => assert!(nahe(*cx, 25.0) && nahe(*cy, 21.0)),
            _ => panic!("Kreis erwartet"),
        }
        assert!(matches!(k, Copies::Grid(g) if g.step_1 == 50.0 && g.step_2 == 42.0));
    }
}
