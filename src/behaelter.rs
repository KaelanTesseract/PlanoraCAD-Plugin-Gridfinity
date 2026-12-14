//! Bauanleitung des Behälters: Korpus, Fuß je Zelle, Löcher im Boden, Innenraum mit Rundung und
//! Mulde, Trennwände, Beschriftungsleiste und Stapellippe. Länge in mm, Winkel in Grad.
//!
//! Die Funktion `anleitung` ist rein (nur Rechnung, kein Aufruf des Programms). Die Schritte
//! stehen von unten nach oben im Körper, der Fuß wird von unten nach oben mit +45° aufgeweitet.

use crate::form::{WAND_VORNE, eben, eingezogen, erstes_loch, gerundet, kreis, lochlagen, voll};
use crate::masse::{
    BODEN, ECKE, FUSS, FUSS_MITTE, FUSS_OBEN, FUSS_UNTEN, INNEN_RUNDUNG, LEISTE_DICKE,
    LEISTE_WINKEL, LIPPE_FLACH, LIPPE_MITTE, LIPPE_OBEN, LIPPE_UNTEN, LUFT, MULDE_MAX, SCHRAUBE_D,
    SCHRAUBE_TIEFE, TRENNWAND,
};
use crate::params::{Ausfuehrung, BehaelterWerte};
use planora_plugin::Compound;
use planora_plugin::types::{
    CompoundRecipe, Copies, EdgePick, ExtrudeDirection, FaceKind, FacePick, GridCopies, Placement,
    Profile, Segment, Shape, StepOp,
};

/// Abstand der Mulde vom Beginn der Eckbögen (mm), Grundwert; je Zelle in x kommt 0,5 dazu.
const MULDE_ABSTAND: f64 = 1.0;

/// Rastermaß, bei dem der Mulden-Abstand je Zelle gemessen wurde (nur dafür, keine Vorgabe).
const MULDE_MESS_RASTER: f64 = 42.0;

/// Anteil der Diagonale, um den der Kern den Hüllquader jeder Fläche vor dem Flächenschnitt
/// erweitert (`BBOX_MARGIN_FRACTION` in `planora-kernel/src/boolean/breaks.rs`); bestimmt den
/// Mindestabstand der Mulde. Ändert der Kern den Wert, muss er hier mit.
const KERN_HUELLE_ANTEIL: f64 = 0.01;

/// Zugabe (mm) auf den aus den Hüllquadern berechneten Mindestabstand der Mulde.
const MULDE_HUELLE_ZUGABE: f64 = 0.02;

/// Längste Außenwand (mm), bei der der Kern die Innenrundung noch baut (6 × 42 = 252 geht;
/// 6 × 45, 3 × 90 und 3 × 100 scheitern).
const RUNDUNG_MAX_MM: f64 = 252.0;

/// Rechteck aus vier Linien (für Trennwände).
fn rechteck(x0: f64, y0: f64, x1: f64, y1: f64) -> Profile {
    voll(vec![
        Segment::Line((x0, y0, x1, y0)),
        Segment::Line((x1, y0, x1, y1)),
        Segment::Line((x1, y1, x0, y1)),
        Segment::Line((x0, y1, x0, y0)),
    ])
}

/// Kante zwischen dem Boden des Innenraums und seiner Seitenfläche `n`.
fn boden_kante(n: u32) -> EdgePick {
    let seite = |face| FacePick {
        key: "innen".into(),
        instance: None,
        face,
    };
    EdgePick {
        a: seite(FaceKind::Bottom),
        b: seite(FaceKind::Side(n)),
    }
}

/// Die Bauanleitung eines Behälters. Ein abgeschalteter Schritt fehlt ganz.
pub fn anleitung(w: &BehaelterWerte) -> CompoundRecipe {
    let (nx, ny) = (u32::from(w.breite), u32::from(w.tiefe));
    let hoehe = w.einheit * f64::from(w.hoehe);
    let mut c = Compound::new();

    // Korpus: von der Oberkante des Fußes bis zur Behälterhöhe.
    c.shape(
        "korpus",
        StepOp::New,
        Shape::extrude(
            eben(FUSS),
            voll(gerundet(
                LUFT,
                LUFT,
                w.raster_x * f64::from(w.breite) - LUFT,
                w.raster_y * f64::from(w.tiefe) - LUFT,
                ECKE,
            )),
            hoehe - FUSS,
        ),
    );

    // Fuß je Zelle: die drei Stufen liegen genau aufeinander.
    let zelle = |einzug: f64| {
        voll(eingezogen(
            LUFT,
            LUFT,
            w.raster_x - LUFT,
            w.raster_y - LUFT,
            ECKE,
            einzug,
        ))
    };
    let raster = Copies::Grid(GridCopies {
        count_1: nx,
        count_2: ny,
        step_1: w.raster_x,
        step_2: w.raster_y,
    });
    c.shape(
        "fuss-oben",
        StepOp::Join,
        Shape::extrude(eben(FUSS_UNTEN + FUSS_MITTE), zelle(FUSS_OBEN), FUSS_OBEN).taper(45.0),
    )
    .copies(raster.clone());
    c.shape(
        "fuss-mitte",
        StepOp::Join,
        Shape::extrude(eben(FUSS_UNTEN), zelle(FUSS_OBEN), FUSS_MITTE),
    )
    .copies(raster.clone());
    c.shape(
        "fuss-unten",
        StepOp::Join,
        Shape::extrude(eben(0.0), zelle(FUSS_OBEN + FUSS_UNTEN), FUSS_UNTEN).taper(45.0),
    )
    .copies(raster);

    // Löcher: `Copies::At` ersetzt die Originallage, die Liste beginnt deshalb mit (0, 0, 0).
    let (lx, ly) = erstes_loch();
    if w.magnete {
        c.shape(
            "magnete",
            StepOp::Cut,
            Shape::extrude(eben(0.0), kreis(lx, ly, w.magnet_d), w.magnet_tiefe),
        )
        .copies(lochlagen(nx, ny, w.raster_x, w.raster_y));
    }
    if w.schrauben {
        c.shape(
            "schrauben",
            StepOp::Cut,
            Shape::extrude(eben(0.0), kreis(lx, ly, SCHRAUBE_D), SCHRAUBE_TIEFE),
        )
        .copies(lochlagen(nx, ny, w.raster_x, w.raster_y));
    }

    if w.ausfuehrung == Ausfuehrung::Hohl {
        hohl(&mut c, w, hoehe);
    }
    if w.lippe {
        lippe(&mut c, w, hoehe);
    }
    c.build()
}

/// Innenraum, Rundung, Mulde, Trennwände und Leiste (nur bei „Hohl“).
fn hohl(c: &mut Compound, w: &BehaelterWerte, hoehe: f64) {
    let (x1, y1) = (
        w.raster_x * f64::from(w.breite) - LUFT,
        w.raster_y * f64::from(w.tiefe) - LUFT,
    );
    let (ix0, iy0, ix1, iy1) = (LUFT + w.wand, LUFT + w.wand, x1 - w.wand, y1 - w.wand);
    // Mit Lippe endet der gerade Innenraum früher; darüber verengt die Stütze (45°) die Wand
    // bis zum Einzug der Lippe, so dass der Lippenring aufliegt.
    let stuetze_hoehe = if w.lippe {
        LIPPE_EINZUG_UNTEN - w.wand
    } else {
        0.0
    };
    // Die Stütze kommt zuerst: Ein `innen`, das oben nicht offen ist, wäre ein Hohlraum.
    if w.lippe {
        c.shape(
            "innen-stuetze",
            StepOp::Cut,
            Shape::extrude(
                eben(hoehe - stuetze_hoehe),
                voll(eingezogen(LUFT, LUFT, x1, y1, ECKE, w.wand)),
                stuetze_hoehe,
            )
            .taper(-45.0),
        );
    }
    c.shape(
        "innen",
        StepOp::Cut,
        Shape::extrude(
            eben(hoehe - stuetze_hoehe),
            voll(eingezogen(LUFT, LUFT, x1, y1, ECKE, w.wand)),
            hoehe - stuetze_hoehe - BODEN,
        )
        .direction(ExtrudeDirection::Reverse),
    );

    // Rundung Boden zu Wand rundum. Der Kern rundet nur eine ganze, glatt anschließende Kette
    // ab (Wand 1 geht tangential in Wand 2 und 8 über), darum immer alle acht Kanten. Er verlangt
    // außerdem Radius < halber Innen-Eckradius (Kugelbahn um die Drehachse).
    let radius = INNEN_RUNDUNG.min((ECKE - w.wand) / 2.0 - 0.1);
    let kanten: Vec<EdgePick> = (WAND_VORNE..=8).map(boden_kante).collect();
    // Ist eine Außenwand länger als `RUNDUNG_MAX_MM`, lehnt der Kern ab („Wand 2 kommt der neuen
    // Fläche nahe“: Seine Stichproben sind dann gröber als der Eckbogen). Es zählt die Länge in mm,
    // nicht die Zellenzahl (bei Raster 42 sind das genau die alten 6 Zellen). Dort bleibt der
    // Boden ohne Rundung.
    let laengste = (w.raster_x * f64::from(w.breite)).max(w.raster_y * f64::from(w.tiefe));
    if laengste <= RUNDUNG_MAX_MM {
        c.fillet("innen-rundung", &kanten, radius);
    }

    // Griffmulde: die Verrundung Boden/Vorderwand ginge nur mit der ganzen Kette (siehe oben),
    // ein großer Radius passt aber nicht um die Ecken. Darum als Körper über die gerade
    // Vorderwand: Viertelkreis-Auffüllung der Ecke, Breite von Eckbogen zu Eckbogen.
    if w.mulde {
        // Abstand zum Eckbogen: Dort berührt der Mulden-Zylinder die Eckfläche tangential, das
        // lehnt der Kern ab. Gemessen: Der nötige Abstand wächst mit der Breite (4 Zellen: 3 mm
        // geht, 1,5 nicht; 6 Zellen: 4 mm geht, 3 nicht).
        // Gemessen bei Raster 42: 0,5 mm je Zelle. Bei größerem Raster wächst der Wert mit der
        // Breite in mm mit, bei kleinerem bleibt der gemessene Wert (nie darunter).
        let r = MULDE_MAX.min(hoehe - BODEN - 1.0).min((iy1 - iy0) / 2.0);
        let eckbogen = ECKE - w.wand;
        let gemessen =
            MULDE_ABSTAND + 0.5 * f64::from(w.breite) * (w.raster_x / MULDE_MESS_RASTER).max(1.0);
        // Ursache der Grenze: Der Mulden-Zylinder (Achse x) und der senkrechte Zylinder des
        // vorderen Eckbogens liegen beide an der Vorderwand an. Ihre ganzen Flächen berühren sich
        // darum im Punkt (Eckbogen-Ende, Vorderwand, BODEN + r) tangential. Der Kern rechnet das
        // Paar nur, wenn sich die Hüllquader der beiden Flächen überlappen; jeden Quader erweitert
        // er um 1 % seiner Diagonale. Die Eckfläche ist so hoch wie der Innenraum, die
        // Muldenfläche so lang wie die Mulde: Bei hohen, schmalen Behältern (z. B. 1 × 1 ab Höhe
        // 18) reicht der gemessene Abstand nicht mehr. Darum mindestens die Summe beider Ränder.
        let lang = ix1 - ix0 - 2.0 * (eckbogen + gemessen);
        let eckflaeche =
            (2.0 * eckbogen * eckbogen + (hoehe - stuetze_hoehe - BODEN).powi(2)).sqrt();
        let muldenflaeche = (lang * lang + 2.0 * r * r).sqrt();
        let huellen = KERN_HUELLE_ANTEIL * (eckflaeche + muldenflaeche) + MULDE_HUELLE_ZUGABE;
        let eck = eckbogen + gemessen.max(huellen);
        let (ya, yb, zb) = (iy0 - w.wand / 2.0, iy0 + r, BODEN - 1.0);
        let ebene = Placement {
            origin: (ix0 + eck, 0.0, 0.0),
            x_dir: (0.0, 1.0, 0.0),
            normal: (1.0, 0.0, 0.0),
        };
        c.shape(
            "mulde",
            StepOp::Join,
            Shape::extrude(
                ebene,
                voll(vec![
                    Segment::Line((ya, zb, ya, BODEN + r)),
                    Segment::Line((ya, BODEN + r, iy0, BODEN + r)),
                    Segment::Arc((yb, BODEN + r, r, 180.0, 270.0, true)),
                    Segment::Line((yb, BODEN, yb, zb)),
                    Segment::Line((yb, zb, ya, zb)),
                ]),
                ix1 - ix0 - 2.0 * eck,
            ),
        );
    }

    // Trennwände: Gitter der Breite 1,2 mit gleich breiten Fächern.
    let fach = |innen: f64, n: u8| (innen - f64::from(n - 1) * TRENNWAND) / f64::from(n);
    let z0 = BODEN - 1.0;
    let z_oben = einbau_oben(w, hoehe);
    if w.faecher_x > 1 {
        let fb = fach(ix1 - ix0, w.faecher_x);
        c.shape(
            "trenn-x",
            StepOp::Join,
            Shape::extrude(
                eben(z0),
                rechteck(
                    ix0 + fb,
                    iy0 - w.wand / 2.0,
                    ix0 + fb + TRENNWAND,
                    iy1 + w.wand / 2.0,
                ),
                z_oben - z0,
            ),
        )
        .copies(Copies::Grid(GridCopies {
            count_1: u32::from(w.faecher_x) - 1,
            count_2: 1,
            step_1: fb + TRENNWAND,
            // Bei einer Reihe ohne Wirkung, muss aber positiv sein.
            step_2: w.raster_y,
        }));
    }
    if w.faecher_y > 1 {
        let fb = fach(iy1 - iy0, w.faecher_y);
        c.shape(
            "trenn-y",
            StepOp::Join,
            Shape::extrude(
                eben(z0),
                rechteck(
                    ix0 - w.wand / 2.0,
                    iy0 + fb,
                    ix1 + w.wand / 2.0,
                    iy0 + fb + TRENNWAND,
                ),
                z_oben - z0,
            ),
        )
        .copies(Copies::Grid(GridCopies {
            count_1: 1,
            count_2: u32::from(w.faecher_y) - 1,
            step_1: w.raster_x,
            step_2: fb + TRENNWAND,
        }));
    }

    // Beschriftungsleiste an der Rückwand: Profil in (y, z) auf der Ebene x = ix0.
    if w.leiste {
        // Reicht die Leiste über eine Trennwand in y, schließt sie das hintere Fach zu einem
        // Hohlraum, und der Körper zerfällt. Darum höchstens bis kurz vor die letzte Trennwand.
        let fach_y = (iy1 - iy0 - f64::from(w.faecher_y - 1) * TRENNWAND) / f64::from(w.faecher_y);
        let t = if w.faecher_y > 1 {
            w.leiste_tiefe.min(fach_y - 0.5)
        } else {
            w.leiste_tiefe
        };
        let (ebene, ende, oben, t) = leiste_mass(w, hoehe, t);
        let stuetze = oben - LEISTE_DICKE - t * LEISTE_WINKEL.to_radians().tan();
        c.shape(
            "leiste",
            StepOp::Join,
            Shape::extrude(
                ebene,
                voll(vec![
                    Segment::Line((iy1, oben, iy1 - t, oben)),
                    Segment::Line((iy1 - t, oben, iy1 - t, oben - LEISTE_DICKE)),
                    Segment::Line((iy1 - t, oben - LEISTE_DICKE, iy1, stuetze)),
                    Segment::Line((iy1, stuetze, iy1, oben)),
                ]),
                ende,
            ),
        );
    }
}

/// Wie weit Trennwände und Leiste mit Lippe unter der Behälterhöhe enden: Der Fuß eines
/// gestapelten Behälters taucht 0,35 mm unter die Höhe, 0,15 mm bleiben als Spiel.
const STAPEL_FREI: f64 = 0.5;

/// Oberkante von Trennwänden und Leiste: Mit Lippe `STAPEL_FREI` unter der Höhe, sonst bündig.
/// Beim Vollblock mit Lippe gibt es keine Einbauten; dort bleibt die ebene Fläche bei der Höhe
/// (der obere Behälter steht 0,35 mm höher und wird seitlich vom senkrechten Teil geführt).
fn einbau_oben(w: &BehaelterWerte, hoehe: f64) -> f64 {
    if w.lippe { hoehe - STAPEL_FREI } else { hoehe }
}

/// Lage der Leiste: Ebene, Länge in x, Oberkante und wirksame Tiefe `t`. In x endet sie je Seite
/// um den Innen-Eckradius früher (sonst ragt sie an den Ecken über die Außenkontur). Die Stütze
/// reicht nie unter z = 7,5 (sonst durchstößt sie bei kleinem h den Boden). Mit Lippe endet die
/// Oberkante dort, wo die Stütze unter der Lippe beginnt.
fn leiste_mass(w: &BehaelterWerte, hoehe: f64, t: f64) -> (Placement, f64, f64, f64) {
    let x1 = w.raster_x * f64::from(w.breite) - LUFT;
    let (ix0, ix1) = (LUFT + w.wand, x1 - w.wand);
    let eck = ECKE - w.wand;
    let oben = if w.lippe {
        (hoehe - (LIPPE_EINZUG_UNTEN - w.wand)).min(einbau_oben(w, hoehe))
    } else {
        hoehe
    };
    let t = t.min((oben - LEISTE_DICKE - LEISTE_UNTEN_MIN) / LEISTE_WINKEL.to_radians().tan());
    let ebene = Placement {
        origin: (ix0 + eck, 0.0, 0.0),
        x_dir: (0.0, 1.0, 0.0),
        normal: (1.0, 0.0, 0.0),
    };
    (ebene, ix1 - ix0 - 2.0 * eck, oben, t)
}

/// Tiefster Punkt der Leistenstütze.
const LEISTE_UNTEN_MIN: f64 = 7.5;

/// Einzug der Lippe an der Unterkante (von der Außenkante nach innen) und die Stufen darüber:
/// 45° um 0,7 bis 1,9, senkrecht 1,8, 45° um 1,3 bis 0,6. Zusammen 3,8 hoch: Die Spitze des
/// Gridfinity-Profils (4,4) ist auf 0,6 Breite abgeflacht. Eine senkrechte Kante nach innen
/// darf oben nicht stehen, sonst liegt ein aufgesetzter Behälter auf ihr statt auf der Schräge.
const LIPPE_EINZUG_UNTEN: f64 = LIPPE_OBEN + LIPPE_UNTEN;
/// Einzug der senkrechten Lippe: Der senkrechte Fuß (Einzug 2,15) passt mit 0,25 Spiel hinein.
const LIPPE_EINZUG_MITTE: f64 = LIPPE_OBEN;

/// Stapelrand: Ring über der Oberkante, dann drei Schnitte von unten nach oben.
fn lippe(c: &mut Compound, w: &BehaelterWerte, hoehe: f64) {
    let (x1, y1) = (
        w.raster_x * f64::from(w.breite) - LUFT,
        w.raster_y * f64::from(w.tiefe) - LUFT,
    );
    let profil = |einzug: f64| voll(eingezogen(LUFT, LUFT, x1, y1, ECKE, einzug));
    let gesamt = LIPPE_UNTEN + LIPPE_MITTE + LIPPE_OBEN - LIPPE_FLACH;
    c.shape(
        "lippe",
        StepOp::Join,
        Shape::extrude(
            eben(hoehe),
            Profile {
                outer: gerundet(LUFT, LUFT, x1, y1, ECKE),
                holes: vec![eingezogen(LUFT, LUFT, x1, y1, ECKE, LIPPE_EINZUG_UNTEN)],
                key: String::new(),
            },
            gesamt,
        ),
    );
    let mut z = hoehe;
    c.shape(
        "lippe-unten",
        StepOp::Cut,
        Shape::extrude(eben(z), profil(LIPPE_EINZUG_UNTEN), LIPPE_UNTEN).taper(45.0),
    );
    z += LIPPE_UNTEN;
    c.shape(
        "lippe-mitte",
        StepOp::Cut,
        Shape::extrude(eben(z), profil(LIPPE_EINZUG_MITTE), LIPPE_MITTE),
    );
    z += LIPPE_MITTE;
    c.shape(
        "lippe-oben",
        StepOp::Cut,
        Shape::extrude(
            eben(z),
            profil(LIPPE_EINZUG_MITTE),
            LIPPE_OBEN - LIPPE_FLACH,
        )
        .taper(45.0),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::params::Ausfuehrung;
    use planora_plugin::types::CompoundStep;

    fn werte(b: u8, t: u8, h: u8) -> BehaelterWerte {
        BehaelterWerte {
            breite: b,
            tiefe: t,
            hoehe: h,
            ausfuehrung: Ausfuehrung::Voll,
            lippe: false,
            magnete: true,
            schrauben: true,
            ..BehaelterWerte::default()
        }
    }

    /// Maßvarianten (Raster x, Raster y, Höheneinheit): die Vorgaben und ein ungleiches Raster
    /// mit anderer Einheit. Bei 50 × 42 darf x nirgends mit y vertauscht sein.
    const VARIANTEN: [(f64, f64, f64); 2] = [(42.0, 42.0, 7.0), (50.0, 42.0, 9.0)];

    /// `w` mit den Maßen einer Variante.
    fn mit_mass(w: BehaelterWerte, (rx, ry, e): (f64, f64, f64)) -> BehaelterWerte {
        BehaelterWerte {
            raster_x: rx,
            raster_y: ry,
            einheit: e,
            ..w
        }
    }

    /// Schlüssel und Segmentzahl der Außenkontur je Formschritt.
    fn gestalt(w: &BehaelterWerte) -> Vec<(String, usize)> {
        anleitung(w)
            .steps
            .iter()
            .filter_map(|s| match s {
                CompoundStep::Shape(s) => match &s.shape {
                    Shape::Extrude(e) => Some((s.key.clone(), e.base.profile.outer.len())),
                    _ => None,
                },
                _ => None,
            })
            .collect()
    }

    #[test]
    fn schluessel_und_segmente_bleiben_bei_anderer_groesse() {
        let klein = gestalt(&werte(1, 1, 2));
        let gross = gestalt(&werte(4, 3, 9));
        assert_eq!(klein, gross);
        // Andere Maße ändern an Schlüsseln und Segmenten nichts.
        for v in VARIANTEN {
            assert_eq!(klein, gestalt(&mit_mass(werte(1, 1, 2), v)));
            assert_eq!(klein, gestalt(&mit_mass(werte(4, 3, 9), v)));
        }
        let schluessel: Vec<&str> = klein.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(
            schluessel,
            [
                "korpus",
                "fuss-oben",
                "fuss-mitte",
                "fuss-unten",
                "magnete",
                "schrauben"
            ]
        );
    }

    /// Alle Schritte (auch Rundungen) mit Schlüssel und Segmentzahl der Außenkontur (0 bei
    /// Rundungen).
    fn alle_schritte(w: &BehaelterWerte) -> Vec<(String, usize)> {
        anleitung(w)
            .steps
            .iter()
            .map(|s| match s {
                CompoundStep::Shape(s) => match &s.shape {
                    Shape::Extrude(e) => (s.key.clone(), e.base.profile.outer.len()),
                    _ => unreachable!(),
                },
                CompoundStep::Fillet(b) | CompoundStep::Chamfer(b) => {
                    (b.key.clone(), b.edges.len())
                }
            })
            .collect()
    }

    #[test]
    fn hohl_schluessel_stabil() {
        // Ist eine Außenwand länger als 252 mm, fehlt der Schritt `innen-rundung` (Kerngrenze,
        // siehe `RUNDUNG_MAX_MM`): Dort fehlen auch seine Rollen `innen-rundung/…`. Darum
        // vergleicht dieser Test nur Größen, deren Wände alle höchstens 252 mm lang sind (5 × 50 =
        // 250 bei der zweiten Variante).
        let alles = |b, t, h, v| {
            mit_mass(
                BehaelterWerte {
                    breite: b,
                    tiefe: t,
                    hoehe: h,
                    ausfuehrung: Ausfuehrung::Hohl,
                    lippe: true,
                    magnete: true,
                    schrauben: true,
                    faecher_x: 2,
                    faecher_y: 2,
                    leiste: true,
                    mulde: true,
                    ..BehaelterWerte::default()
                },
                v,
            )
        };
        let klein = alle_schritte(&alles(2, 2, 3, VARIANTEN[0]));
        for v in VARIANTEN {
            assert_eq!(klein, alle_schritte(&alles(5, 4, 10, v)));
            assert_eq!(klein, alle_schritte(&alles(2, 2, 3, v)));
        }
        let schluessel: Vec<&str> = klein.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(
            schluessel,
            [
                "korpus",
                "fuss-oben",
                "fuss-mitte",
                "fuss-unten",
                "magnete",
                "schrauben",
                "innen-stuetze",
                "innen",
                "innen-rundung",
                "mulde",
                "trenn-x",
                "trenn-y",
                "leiste",
                "lippe",
                "lippe-unten",
                "lippe-mitte",
                "lippe-oben"
            ]
        );
    }

    #[test]
    fn abgeschaltete_schritte_fehlen() {
        let mut w = werte(1, 1, 2);
        w.magnete = false;
        w.schrauben = false;
        assert_eq!(gestalt(&w).len(), 4);
    }

    /// Der Formschritt mit diesem Schlüssel.
    fn extrusion(w: &BehaelterWerte, key: &str) -> planora_plugin::types::TaperedExtrude {
        anleitung(w)
            .steps
            .into_iter()
            .find_map(|s| match s {
                CompoundStep::Shape(s) if s.key == key => match s.shape {
                    Shape::Extrude(e) => Some(e),
                    _ => None,
                },
                _ => None,
            })
            .unwrap_or_else(|| panic!("Schritt {key} fehlt"))
    }

    /// Einzug von der Außenkante (Linie vorne) am Anfang des Schritts.
    fn einzug(e: &planora_plugin::types::TaperedExtrude) -> f64 {
        match e.base.profile.outer[0] {
            Segment::Line((_, y, _, _)) => y - LUFT,
            _ => panic!("Segment 1 ist keine Linie"),
        }
    }

    /// Einzug am Ende des Schritts: Positive Verjüngung weitet den Querschnitt (Einzug sinkt).
    fn einzug_ende(e: &planora_plugin::types::TaperedExtrude) -> f64 {
        einzug(e) - e.base.depth * e.taper.to_radians().tan()
    }

    /// Wie tief der Fuß eines aufgesetzten Behälters unter die Höhe taucht: so weit, bis seine
    /// obere Schräge auf der oberen Schräge der Lippe liegt (beide 45°).
    fn eintauchen(w: &BehaelterWerte) -> f64 {
        let hoehe = w.einheit * f64::from(w.hoehe);
        let fuss = extrusion(w, "fuss-oben");
        let lippe = extrusion(w, "lippe-oben");
        (einzug(&fuss) + fuss.base.plane.origin.2)
            - (einzug(&lippe) + lippe.base.plane.origin.2 - hoehe)
    }

    /// Einzug der Fläche eines Schrittes in der Höhe `z` (innerhalb des Schrittes).
    fn einzug_bei(e: &planora_plugin::types::TaperedExtrude, z: f64) -> Option<f64> {
        let z0 = e.base.plane.origin.2;
        (z >= z0 - 1e-9 && z <= z0 + e.base.depth + 1e-9)
            .then(|| einzug(e) - (z - z0) * e.taper.to_radians().tan())
    }

    fn nahe(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-9, "{a} statt {b}");
    }

    #[test]
    fn mit_lippe_ragt_kein_einbau_in_den_fussbereich() {
        for ((hoehe, wand), v) in [(3, 0.95), (3, 2.4), (2, 0.8), (6, 1.5)]
            .into_iter()
            .flat_map(|p| VARIANTEN.map(|v| (p, v)))
        {
            let w = mit_mass(
                BehaelterWerte {
                    hoehe,
                    wand,
                    lippe: true,
                    faecher_x: 3,
                    faecher_y: 2,
                    leiste: true,
                    mulde: true,
                    ..BehaelterWerte::default()
                },
                v,
            );
            // Lippenring und Fußtiefe kommen aus dem Rezept: Der Ring beginnt bei der Höhe, der
            // Fuß des oberen Behälters taucht um `eintauch` darunter ein.
            let ring = extrusion(&w, "lippe");
            let hoehe_z = ring.base.plane.origin.2;
            nahe(hoehe_z, w.einheit * f64::from(hoehe));
            let eintauch = eintauchen(&w);
            assert!(eintauch > 0.0);
            assert!(STAPEL_FREI > eintauch, "Spiel fehlt");
            let grenze = hoehe_z - STAPEL_FREI;
            let mut geprueft = 0;
            for s in anleitung(&w).steps {
                let CompoundStep::Shape(s) = s else { continue };
                let Shape::Extrude(e) = s.shape else { continue };
                if s.key == "korpus" || s.key.starts_with("lippe") || s.op != StepOp::Join {
                    continue;
                }
                // Liegt die Ebene senkrecht (Mulde, Leiste), steht z im Profil (y, z).
                let oben = if e.base.plane.normal.2 > 0.5 {
                    e.base.plane.origin.2 + e.base.depth
                } else {
                    let mut m = f64::MIN;
                    for seg in &e.base.profile.outer {
                        match seg {
                            Segment::Line((_, za, _, zb)) => m = m.max(*za).max(*zb),
                            // Bögen (Mulde) enden in Linien, die schon zählen.
                            Segment::Arc(_) | Segment::Polyline(_) => {}
                        }
                    }
                    m
                };
                assert!(
                    oben <= grenze + 1e-9,
                    "{} endet bei {oben}, erlaubt {grenze}",
                    s.key
                );
                geprueft += 1;
            }
            // Fuß (3), Mulde, Trennwände (2), Leiste: nichts wurde übersprungen.
            assert!(geprueft >= 7, "nur {geprueft} Schritte geprüft");
        }
    }

    #[test]
    fn lippe_schliesst_nahtlos_und_passt_zum_fuss() {
        for v in VARIANTEN {
            lippe_schliesst(&mit_mass(
                BehaelterWerte {
                    lippe: true,
                    ..BehaelterWerte::default()
                },
                v,
            ));
        }
    }

    fn lippe_schliesst(w: &BehaelterWerte) {
        let stufen: Vec<_> = ["lippe-unten", "lippe-mitte", "lippe-oben"]
            .iter()
            .map(|k| extrusion(w, k))
            .collect();
        let hoehe = w.einheit * f64::from(w.hoehe);
        let mut z = hoehe;
        let mut vorher = match &extrusion(w, "lippe").base.profile.holes[0][0] {
            Segment::Line((_, y, _, _)) => y - LUFT,
            _ => panic!(),
        };
        for e in &stufen {
            nahe(e.base.plane.origin.2, z);
            nahe(einzug(e), vorher);
            z += e.base.depth;
            vorher = einzug_ende(e);
        }
        let ring = extrusion(w, "lippe");
        nahe(z, hoehe + ring.base.depth);
        nahe(ring.base.depth, 3.8);
        nahe(einzug(&stufen[0]), 2.6);
        nahe(vorher, 0.6);
        // Senkrechte Lippe (1,9) liegt weiter außen als der senkrechte Fuß (2,15): 0,25 Spiel.
        let fuss = einzug(&extrusion(w, "fuss-mitte"));
        nahe(fuss, 2.15);
        nahe(fuss - einzug(&stufen[1]), 0.25);
    }

    #[test]
    fn gestapelt_beruehrt_der_fuss_die_lippe_nur_an_der_schraege() {
        for ((b, t, h), v) in [(1, 1, 2), (2, 1, 3), (3, 2, 6)]
            .into_iter()
            .flat_map(|p| VARIANTEN.map(|v| (p, v)))
        {
            let w = mit_mass(
                BehaelterWerte {
                    lippe: true,
                    ..werte(b, t, h)
                },
                v,
            );
            let hoehe = w.einheit * f64::from(h);
            let d = eintauchen(&w);
            nahe(d, 0.35);
            let ring = extrusion(&w, "lippe");
            let lippe: Vec<_> = ["lippe-unten", "lippe-mitte", "lippe-oben"]
                .iter()
                .map(|k| extrusion(&w, k))
                .collect();
            let fuss: Vec<_> = ["fuss-unten", "fuss-mitte", "fuss-oben"]
                .iter()
                .map(|k| extrusion(&w, k))
                .collect();
            let fuss_oben = fuss
                .iter()
                .map(|e| e.base.plane.origin.2 + e.base.depth)
                .fold(0.0, f64::max);
            let mut beruehrt = false;
            // Von der Unterkante der Lippe bis zu ihrer Oberkante in Schritten von 0,01 mm.
            for i in 0..=((ring.base.depth * 100.0).round() as i32) {
                let z = hoehe + f64::from(i) / 100.0;
                // Material der Lippe reicht von der Außenkante bis zu diesem Einzug.
                let e = lippe
                    .iter()
                    .find_map(|s| einzug_bei(s, z))
                    .expect("Lippe lückenlos");
                // Der obere Fuß, um d eingetaucht; darüber beginnt der volle Korpus (Einzug 0).
                let zf = z - (hoehe - d);
                let f = if zf > fuss_oben + 1e-9 {
                    0.0
                } else {
                    fuss.iter()
                        .find_map(|s| einzug_bei(s, zf))
                        .expect("Fuß lückenlos")
                };
                assert!(
                    e <= f + 1e-9,
                    "{b}x{t}x{h} {v:?}: bei z {z} Lippe {e}, Fuß {f}"
                );
                beruehrt |= (e - f).abs() < 1e-6;
            }
            assert!(beruehrt, "Fuß liegt nicht auf der Schräge auf");
            // Der Korpus des oberen Behälters bleibt über der Oberkante der Lippe.
            assert!(hoehe - d + fuss_oben > hoehe + ring.base.depth);
        }
    }

    #[test]
    fn leiste_stuetze_nicht_unter_7_5_und_in_der_aussenkontur() {
        for v in VARIANTEN {
            for hoehe in [2, 3, 5] {
                for lippe in [false, true] {
                    for wand in [0.8, 0.95, 2.4] {
                        let w = mit_mass(
                            BehaelterWerte {
                                hoehe,
                                lippe,
                                wand,
                                leiste: true,
                                ..BehaelterWerte::default()
                            },
                            v,
                        );
                        let e = extrusion(&w, "leiste");
                        let (x0, x1) =
                            (e.base.plane.origin.0, e.base.plane.origin.0 + e.base.depth);
                        let (ax, ay) = (
                            w.raster_x * f64::from(w.breite) - LUFT,
                            w.raster_y * f64::from(w.tiefe) - LUFT,
                        );
                        let mut tiefster = f64::MAX;
                        for seg in &e.base.profile.outer {
                            let Segment::Line((ya, za, yb, zb)) = seg else {
                                panic!()
                            };
                            for (y, z) in [(*ya, *za), (*yb, *zb)] {
                                tiefster = tiefster.min(z);
                                for x in [x0, x1] {
                                    assert!(
                                        innen_kontur(x, y, LUFT, LUFT, ax, ay, ECKE),
                                        "({x}, {y}) liegt außerhalb, h {hoehe} wand {wand}"
                                    );
                                }
                            }
                        }
                        assert!(
                            tiefster >= 7.5 - 1e-9,
                            "Unterkante {tiefster}, h {hoehe} lippe {lippe}"
                        );
                        if lippe {
                            let oben = (w.einheit * f64::from(hoehe) - (2.6 - wand))
                                .min(w.einheit * f64::from(hoehe) - STAPEL_FREI);
                            let hoechster = e
                                .base
                                .profile
                                .outer
                                .iter()
                                .map(|s| match s {
                                    Segment::Line((_, za, _, zb)) => za.max(*zb),
                                    _ => 0.0,
                                })
                                .fold(0.0, f64::max);
                            nahe(hoechster, oben);
                        }
                    }
                }
            }
        }
    }

    /// Liegt (x, y) im gerundeten Rechteck?
    fn innen_kontur(x: f64, y: f64, x0: f64, y0: f64, x1: f64, y1: f64, r: f64) -> bool {
        let (cx, cy) = (x.clamp(x0 + r, x1 - r), y.clamp(y0 + r, y1 - r));
        (x - cx).hypot(y - cy) <= r + 1e-9 && x >= x0 && x <= x1 && y >= y0 && y <= y1
    }

    #[test]
    fn stuetze_unter_der_lippe_endet_beim_einzug_der_lippe() {
        for v in VARIANTEN {
            let w = mit_mass(BehaelterWerte::default(), v);
            let e = extrusion(&w, "innen-stuetze");
            let hoehe = w.einheit * f64::from(w.hoehe);
            nahe(e.base.plane.origin.2 + e.base.depth, hoehe);
            nahe(einzug(&e), w.wand);
            nahe(einzug_ende(&e), 2.6);
            // `innen` endet dort, wo die Stütze beginnt.
            let innen = extrusion(&w, "innen");
            nahe(innen.base.plane.origin.2, e.base.plane.origin.2);
        }
    }

    /// Außenmaße bei Raster 50 × 42: x und y bleiben getrennt.
    #[test]
    fn behaelter_50x42_aussenmasse() {
        let w = BehaelterWerte {
            raster_x: 50.0,
            raster_y: 42.0,
            ..werte(2, 1, 3)
        };
        let korpus = extrusion(&w, "korpus");
        // Höhe 3 · 6 (Einheit 6): Der Korpus beginnt über dem Fuß.
        let w6 = BehaelterWerte { einheit: 6.0, ..w };
        let korpus6 = extrusion(&w6, "korpus");
        nahe(korpus6.base.plane.origin.2 + korpus6.base.depth, 3.0 * 6.0);
        nahe(korpus.base.plane.origin.2 + korpus.base.depth, 3.0 * 7.0);
        // Außenkontur: 0,25 … 2·50 − 0,25 in x, 0,25 … 42 − 0,25 in y.
        let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        for seg in &korpus6.base.profile.outer {
            let punkte: Vec<(f64, f64)> = match seg {
                Segment::Line((a, b, c, d)) => vec![(*a, *b), (*c, *d)],
                Segment::Arc((cx, cy, r, ..)) => vec![(cx - r, cy - r), (cx + r, cy + r)],
                Segment::Polyline(_) => unreachable!(),
            };
            for (x, y) in punkte {
                (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
            }
        }
        nahe(x0, 0.25);
        nahe(y0, 0.25);
        nahe(x1, 2.0 * 50.0 - 0.25);
        nahe(y1, 42.0 - 0.25);
        // Fuß-Kopien: 2 × 1 Zellen, Schritt 50 in x und 42 in y.
        match anleitung(&w6).steps.iter().find_map(|s| match s {
            CompoundStep::Shape(s) if s.key == "fuss-oben" => Some(s.copies.clone()),
            _ => None,
        }) {
            Some(Copies::Grid(g)) => {
                assert_eq!((g.count_1, g.count_2), (2, 1));
                nahe(g.step_1, 50.0);
                nahe(g.step_2, 42.0);
            }
            _ => panic!("fuss-oben ohne Raster"),
        }
        // Die Fußzelle misst 50 − 0,5 in x und 42 − 0,5 in y.
        let fuss = extrusion(&w6, "fuss-unten");
        match (&fuss.base.profile.outer[0], &fuss.base.profile.outer[2]) {
            (Segment::Line((xa, ya, xb, _)), Segment::Line((_, yc, _, yd))) => {
                // Linie vorne: x0 + r … x1 − r bei Einzug e und Radius ECKE − e.
                let e = ya - LUFT;
                nahe(*xb - *xa, 50.0 - 2.0 * LUFT - 2.0 * ECKE);
                nahe(*yd - *yc, 42.0 - 2.0 * LUFT - 2.0 * ECKE);
                nahe(e, FUSS_OBEN + FUSS_UNTEN);
            }
            _ => panic!("Segmente 1 und 3 sind Linien"),
        }
    }

    /// Magnetloch: Durchmesser und Tiefe kommen aus den Werten.
    #[test]
    fn magnetloch_nimmt_mass() {
        let w = BehaelterWerte {
            magnet_d: 8.0,
            magnet_tiefe: 3.0,
            ..werte(1, 1, 2)
        };
        let e = extrusion(&w, "magnete");
        nahe(e.base.depth, 3.0);
        match e.base.profile.outer[0] {
            Segment::Arc((cx, cy, r, ..)) => {
                nahe(r, 4.0);
                nahe(cx, 8.0);
                nahe(cy, 8.0);
            }
            _ => panic!("Loch ist kein Kreis"),
        }
    }

    /// Bei Raster 42 bis Höhe 15 bleibt die Mulde, wo sie war (Abstand 1 + 0,5 mm je Zelle);
    /// bei 1 × 1 und Höhe 20 rückt sie weiter vom Eckbogen ab, als der gemessene Wert verlangt
    /// (Hüllquader des Kerns, siehe `hohl`).
    #[test]
    fn mulde_abstand_folgt_den_huellquadern() {
        let mit = |b, h, lippe| BehaelterWerte {
            breite: b,
            tiefe: 1,
            hoehe: h,
            lippe,
            mulde: true,
            ..BehaelterWerte::default()
        };
        let abstand = |w: &BehaelterWerte| {
            extrusion(w, "mulde").base.plane.origin.0 - (LUFT + w.wand) - (ECKE - w.wand)
        };
        for b in 1..=6 {
            for h in 2..=15 {
                for lippe in [false, true] {
                    let w = mit(b, h, lippe);
                    nahe(abstand(&w), MULDE_ABSTAND + 0.5 * f64::from(b));
                }
            }
        }
        // 1 × 1 × 20 bei Raster 42, Wand 0,95: Eckbogen 2,8; Innenraum 133 hoch (mit Lippe ohne
        // die Stütze von 2,6 − 0,95 = 1,65); Mulde 39,6 − 2 · 4,3 = 31 lang, Radius 10.
        for (lippe, eckhoehe) in [(false, 133.0_f64), (true, 133.0 - 1.65)] {
            let eckflaeche = (2.0 * 2.8 * 2.8 + eckhoehe * eckhoehe).sqrt();
            let muldenflaeche = (31.0 * 31.0 + 2.0 * 10.0 * 10.0_f64).sqrt();
            nahe(
                abstand(&mit(1, 20, lippe)),
                0.01 * (eckflaeche + muldenflaeche) + 0.02,
            );
        }
    }

    /// `innen-rundung` gibt es nur bis 252 mm längster Außenwand, in x wie in y.
    #[test]
    fn innen_rundung_nach_laenge() {
        let hat_rundung = |b, t, rx, ry| {
            let w = BehaelterWerte {
                breite: b,
                tiefe: t,
                raster_x: rx,
                raster_y: ry,
                ..BehaelterWerte::default()
            };
            alle_schritte(&w).iter().any(|(k, _)| k == "innen-rundung")
        };
        assert!(hat_rundung(6, 1, 42.0, 42.0), "6 × 42 = 252");
        assert!(hat_rundung(1, 6, 42.0, 42.0), "6 × 42 in y");
        assert!(hat_rundung(4, 4, 63.0, 63.0), "4 × 63 = 252");
        assert!(!hat_rundung(3, 1, 100.0, 42.0), "3 × 100 = 300");
        assert!(!hat_rundung(6, 1, 45.0, 42.0), "6 × 45 = 270");
        assert!(!hat_rundung(1, 6, 42.0, 45.0), "6 × 45 in y");
    }
}
