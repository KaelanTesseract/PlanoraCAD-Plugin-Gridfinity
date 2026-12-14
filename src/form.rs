//! Profil-Bausteine für die Bauanleitungen: Ebenen, gerundete Rechtecke, Kreise, Lochlagen.
//! Winkel in Grad, Länge in mm.

use crate::masse::LOCH_RAND;
use planora_plugin::types::{Copies, Placement, Profile, Segment};

/// Segment 1 der Außenkontur: die Linie vorne (y = y0).
pub const WAND_VORNE: u32 = 1;
/// Segment 3: die Linie rechts (x = x1).
pub const WAND_RECHTS: u32 = 3;
/// Segment 5: die Linie hinten (y = y1).
pub const WAND_HINTEN: u32 = 5;
/// Segment 7: die Linie links (x = x0).
pub const WAND_LINKS: u32 = 7;

/// Waagerechte Ebene auf Höhe `z`: Ursprung (0, 0, z), x-Richtung +x, Normale +z.
pub fn eben(z: f64) -> Placement {
    Placement {
        origin: (0.0, 0.0, z),
        x_dir: (1.0, 0.0, 0.0),
        normal: (0.0, 0.0, 1.0),
    }
}

/// Rechteck mit gerundeten Ecken, gegen den Uhrzeigersinn, immer 8 Segmente in fester Folge
/// (Nutzerbezüge auf Seitenflächen hängen daran, die Folge nie ändern):
/// 1 Linie vorne (beginnt bei (x0 + r, y0)), 2 Bogen rechts vorne, 3 Linie rechts,
/// 4 Bogen rechts hinten, 5 Linie hinten, 6 Bogen links hinten, 7 Linie links, 8 Bogen links vorne.
pub fn gerundet(x0: f64, y0: f64, x1: f64, y1: f64, r: f64) -> Vec<Segment> {
    debug_assert!(
        r > 0.0 && r < (x1 - x0) / 2.0 && r < (y1 - y0) / 2.0,
        "Radius {r} passt nicht in das Rechteck"
    );
    vec![
        Segment::Line((x0 + r, y0, x1 - r, y0)),
        Segment::Arc((x1 - r, y0 + r, r, -90.0, 0.0, true)),
        Segment::Line((x1, y0 + r, x1, y1 - r)),
        Segment::Arc((x1 - r, y1 - r, r, 0.0, 90.0, true)),
        Segment::Line((x1 - r, y1, x0 + r, y1)),
        Segment::Arc((x0 + r, y1 - r, r, 90.0, 180.0, true)),
        Segment::Line((x0, y1 - r, x0, y0 + r)),
        Segment::Arc((x0 + r, y0 + r, r, 180.0, 270.0, true)),
    ]
}

/// Wie `gerundet`, aber um `einzug` nach innen versetzt (Radius um `einzug` kleiner).
pub fn eingezogen(x0: f64, y0: f64, x1: f64, y1: f64, r: f64, einzug: f64) -> Vec<Segment> {
    gerundet(
        x0 + einzug,
        y0 + einzug,
        x1 - einzug,
        y1 - einzug,
        r - einzug,
    )
}

/// Profil ohne Löcher und ohne Schlüssel.
pub fn voll(outer: Vec<Segment>) -> Profile {
    Profile {
        outer,
        holes: Vec::new(),
        key: String::new(),
    }
}

/// Kreisprofil um (`cx`, `cy`) mit Durchmesser `d`: ein Bogen von 0 bis 360 Grad.
pub fn kreis(cx: f64, cy: f64, d: f64) -> Profile {
    voll(vec![Segment::Arc((cx, cy, d / 2.0, 0.0, 360.0, true))])
}

/// Verschiebungen (Weltachsen, mm) aller 4·nx·ny Lochmitten relativ zur ersten Lochmitte
/// (siehe `erstes_loch`). Reihenfolge: zeilenweise, Zelle für Zelle, je Zelle links-vorne,
/// rechts-vorne, links-hinten, rechts-hinten. Der erste Eintrag ist (0, 0, 0), die Liste enthält
/// also auch die Originallage. `rx`/`ry` sind die Rastermaße in x und y; die Löcher einer Zelle
/// liegen je Achse um R − 2·LOCH_RAND auseinander.
pub fn lochlagen(nx: u32, ny: u32, rx: f64, ry: f64) -> Copies {
    zellecken(nx, ny, rx, ry, 2.0 * LOCH_RAND)
}

/// Verschiebungen (Weltachsen, mm) eines Quadrats mit Seitenlänge `seite`, das mit seiner Ecke
/// in der Zellecke (0, 0) liegt, in alle vier Ecken jeder Zelle. Reihenfolge wie bei
/// `lochlagen`, Kopie k gehört also zu Loch k. Der erste Eintrag ist (0, 0, 0).
pub fn inselecken(nx: u32, ny: u32, rx: f64, ry: f64, seite: f64) -> Copies {
    zellecken(nx, ny, rx, ry, seite)
}

/// Gemeinsamer Kern von `lochlagen` und `inselecken`: je Zelle die Ecke vorne links und die drei
/// um R − `seite` verschobenen Ecken.
fn zellecken(nx: u32, ny: u32, rx: f64, ry: f64, seite: f64) -> Copies {
    let (abstand_x, abstand_y) = (rx - seite, ry - seite);
    let mut v = Vec::with_capacity(4 * (nx * ny) as usize);
    for j in 0..ny {
        for i in 0..nx {
            for (dy, dx) in [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)] {
                // dy/dx: 0 = vorne/links, 1 = hinten/rechts
                v.push((
                    f64::from(i) * rx + dx * abstand_x,
                    f64::from(j) * ry + dy * abstand_y,
                    0.0,
                ));
            }
        }
    }
    Copies::At(v)
}

/// Mitte des ersten Lochs (Zelle (0, 0), links vorne): (LOCH_RAND, LOCH_RAND), vom Raster
/// unabhängig.
pub fn erstes_loch() -> (f64, f64) {
    (LOCH_RAND, LOCH_RAND)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOL: f64 = 1e-9;

    fn nahe(a: f64, b: f64) -> bool {
        (a - b).abs() < TOL
    }

    /// `Segment` hat kein `PartialEq`: Vergleich über die Debug-Darstellung.
    fn gleich(a: &[Segment], b: &[Segment]) -> bool {
        format!("{a:?}") == format!("{b:?}")
    }

    /// Anfangs- und Endpunkt eines Segments.
    fn enden(s: &Segment) -> ((f64, f64), (f64, f64)) {
        match s {
            Segment::Line((a, b, c, d)) => ((*a, *b), (*c, *d)),
            Segment::Arc((cx, cy, r, s0, s1, ccw)) => {
                let p = |w: f64| (cx + r * w.to_radians().cos(), cy + r * w.to_radians().sin());
                assert!(*ccw);
                (p(*s0), p(*s1))
            }
            Segment::Polyline(_) => unreachable!(),
        }
    }

    #[test]
    fn gerundet_hat_acht_segmente_ab_vorne_links() {
        let k = gerundet(1.0, 2.0, 11.0, 12.0, 3.0);
        assert_eq!(k.len(), 8);
        assert!(gleich(&k[..1], &[Segment::Line((4.0, 2.0, 8.0, 2.0))]));
        match k[1] {
            Segment::Arc((cx, cy, r, ..)) => assert_eq!((cx, cy, r), (8.0, 5.0, 3.0)),
            _ => panic!("Segment 2 ist kein Bogen"),
        }
    }

    #[test]
    fn kontur_ist_geschlossen() {
        let k = gerundet(0.25, 0.25, 41.75, 83.75, 3.75);
        for i in 0..k.len() {
            let ende = enden(&k[i]).1;
            let anfang = enden(&k[(i + 1) % k.len()]).0;
            assert!(
                nahe(ende.0, anfang.0) && nahe(ende.1, anfang.1),
                "Lücke nach {i}"
            );
        }
    }

    #[test]
    fn eingezogen_rundet_mit_kleinerem_radius() {
        let k = eingezogen(0.0, 0.0, 10.0, 10.0, 3.0, 1.0);
        assert!(gleich(&k, &gerundet(1.0, 1.0, 9.0, 9.0, 2.0)));
        assert!(gleich(&k[..1], &[Segment::Line((3.0, 1.0, 7.0, 1.0))]));
    }

    #[test]
    fn kreis_ist_ein_vollbogen() {
        let p = kreis(8.0, 8.0, 6.5);
        assert!(gleich(
            &p.outer,
            &[Segment::Arc((8.0, 8.0, 3.25, 0.0, 360.0, true))]
        ));
        assert!(p.holes.is_empty() && p.key.is_empty());
    }

    fn lagen(nx: u32, ny: u32, rx: f64, ry: f64) -> Vec<(f64, f64, f64)> {
        match lochlagen(nx, ny, rx, ry) {
            Copies::At(v) => v,
            _ => panic!("kein At"),
        }
    }

    #[test]
    fn lochlagen_1x1_sind_vier_um_die_zellmitte() {
        let (x, y) = erstes_loch();
        assert_eq!((x, y), (8.0, 8.0));
        let mut mitten: Vec<(f64, f64)> = lagen(1, 1, 42.0, 42.0)
            .iter()
            .map(|(dx, dy, _)| (x + dx, y + dy))
            .collect();
        assert_eq!(lagen(1, 1, 42.0, 42.0)[0], (0.0, 0.0, 0.0));
        mitten.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert_eq!(
            mitten,
            vec![(8.0, 8.0), (8.0, 34.0), (34.0, 8.0), (34.0, 34.0)]
        );
    }

    #[test]
    fn lochlagen_2x1_sind_acht() {
        let v = lagen(2, 1, 42.0, 42.0);
        assert_eq!(v.len(), 8);
        // Zweite Zelle beginnt nach den vier Löchern der ersten.
        assert_eq!(v[4], (42.0, 0.0, 0.0));
        assert_eq!(v[7], (42.0 + 26.0, 26.0, 0.0));
    }

    #[test]
    fn lochlagen_50x42() {
        // Raster 50 × 42: Abstand in x 34, in y 26; zweite Zelle um 50 verschoben.
        let v = lagen(2, 1, 50.0, 42.0);
        assert_eq!(v.len(), 8);
        assert_eq!(v[0], (0.0, 0.0, 0.0));
        assert_eq!(v[1], (34.0, 0.0, 0.0));
        assert_eq!(v[2], (0.0, 26.0, 0.0));
        assert_eq!(v[3], (34.0, 26.0, 0.0));
        assert_eq!(v[4], (50.0, 0.0, 0.0));
        assert_eq!(v[7], (50.0 + 34.0, 26.0, 0.0));
        // Das erste Loch bleibt bei (8, 8), egal wie groß das Raster ist.
        assert_eq!(erstes_loch(), (8.0, 8.0));
    }
}
