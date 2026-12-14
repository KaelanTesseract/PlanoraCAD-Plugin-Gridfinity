//! Die Tests des Gridfinity-Plug-ins mit dem Test-Host des SDK. Das Merkmal `kern` (nur als
//! Entwicklungs-Abhängigkeit) lässt den Test-Host die Körper wirklich bauen; das Volumen liest ein
//! Plug-in nur über `bodies::own()` in einem Aufruf des Test-Hosts. Darum umhüllt der Test
//! `Gridfinity` mit `Messbar`, das den Zusatzbefehl `volumen` hat.

use planora_gridfinity::Gridfinity;
use planora_gridfinity::params::{Ausfuehrung, BehaelterWerte, PlatteWerte, Teil};
use planora_plugin::test_host::TestHost;
use planora_plugin::types::{
    Area, BodyProps, CommandContext, CompoundRecipe, CompoundStep, DialogEvent, FieldValue,
    HostInfo, Level, Registration, RequestResult, Right,
};
use planora_plugin::{Plugin, bodies, data, document};

/// `Gridfinity` plus der Befehl `volumen`, der die Volumen der eigenen Körper merkt.
#[derive(Default)]
struct Messbar {
    gridfinity: Gridfinity,
    volumen: Vec<Option<f64>>,
    /// Unterkante (min.z) der eigenen Körper.
    unterkante: Vec<f64>,
    /// Antwort von `on_edit_body` mit kaputten `params` (Befehl `kaputt`).
    kaputt: Option<Result<(), String>>,
    /// Behälter für den Befehl `direkt` (Einfügen ohne Dialog).
    direkt: Option<BehaelterWerte>,
    /// Grundplatte für den Befehl `direkt-platte` (Einfügen ohne Dialog).
    direkt_platte: Option<PlatteWerte>,
    /// Params, die `direkt` dem Körper mitgibt (leer, wenn `None`).
    direkt_params: Option<Vec<u8>>,
    /// Bytes, die der Befehl `zuletzt-setzen` in die Datei `zuletzt` schreibt.
    zuletzt_bytes: Option<Vec<u8>>,
    /// Inhalt der Datei `zuletzt`, wie ihn der Befehl `zuletzt-lesen` fand.
    zuletzt_gelesen: Option<Vec<u8>>,
}

impl Plugin for Messbar {
    fn init(&mut self, info: HostInfo) -> Result<Registration, String> {
        let mut r = self.gridfinity.init(info)?;
        let mut befehl = r.commands[0].clone();
        befehl.id = "volumen".into();
        r.commands.push(befehl.clone());
        befehl.id = "kaputt".into();
        r.commands.push(befehl.clone());
        befehl.id = "direkt".into();
        r.commands.push(befehl.clone());
        befehl.id = "direkt-platte".into();
        r.commands.push(befehl.clone());
        befehl.id = "zuletzt-setzen".into();
        r.commands.push(befehl.clone());
        befehl.id = "zuletzt-lesen".into();
        r.commands.push(befehl);
        Ok(r)
    }

    fn run_command_in(&mut self, id: String, ctx: CommandContext) -> Result<(), String> {
        if id == "volumen" {
            let eigene = bodies::own()?;
            self.volumen = eigene.iter().map(|b| b.volume).collect();
            self.unterkante = eigene.iter().map(|b| b.min.2).collect();
            return Ok(());
        }
        if id == "direkt" {
            let w = self.direkt.take().ok_or("kein Behälter")?;
            let props = BodyProps {
                name: "direkt".into(),
                color: None,
                folder: None,
                note: None,
            };
            let params = self.direkt_params.take().unwrap_or_default();
            document::begin("schritt-behaelter", &[])?;
            bodies::insert_compound(
                &planora_gridfinity::behaelter::anleitung(&w),
                &props,
                &params,
            )?;
            return document::commit();
        }
        if id == "zuletzt-setzen" {
            let b = self.zuletzt_bytes.take().ok_or("keine Bytes")?;
            return data::write(Area::Data, "zuletzt", &b);
        }
        if id == "zuletzt-lesen" {
            self.zuletzt_gelesen = data::read(Area::Data, "zuletzt").ok();
            return Ok(());
        }
        if id == "direkt-platte" {
            let w = self.direkt_platte.take().ok_or("keine Platte")?;
            let props = BodyProps {
                name: "direkt-platte".into(),
                color: None,
                folder: None,
                note: None,
            };
            document::begin("schritt-platte", &[])?;
            bodies::insert_compound(&planora_gridfinity::grundplatte::anleitung(&w), &props, &[])?;
            return document::commit();
        }
        if id == "kaputt" {
            // `tr!` braucht einen laufenden Aufruf des Test-Hosts, darum über einen Befehl.
            self.kaputt = Some(self.gridfinity.on_edit_body(0, vec![9, 9]));
            return Ok(());
        }
        self.gridfinity.run_command_in(id, ctx)
    }

    fn handle_dialog(&mut self, id: String, event: DialogEvent) -> Result<(), String> {
        self.gridfinity.handle_dialog(id, event)
    }

    fn on_edit_body(&mut self, body: u64, params: Vec<u8>) -> Result<(), String> {
        self.gridfinity.on_edit_body(body, params)
    }

    fn on_result(&mut self, id: u64, result: RequestResult) {
        self.gridfinity.on_result(id, result);
    }
}

/// Die Volumen der eigenen Körper (aus `bodies::own`).
fn volumen(host: &mut TestHost) -> Vec<Option<f64>> {
    host.run_command("volumen", ohne_ziel()).unwrap();
    host.plugin::<Messbar>().unwrap().volumen.clone()
}

fn gestartet() -> TestHost {
    let mut host = TestHost::new()
        .with_plugin_id("planora.gridfinity")
        .with_language("en")
        .with_texts("de", include_str!("../languages/de.ftl"))
        .with_texts("en", include_str!("../languages/en.ftl"));
    host.start(Messbar::default()).unwrap();
    host.grant(Right::ModelWrite);
    host
}

fn ohne_ziel() -> CommandContext {
    CommandContext {
        workspace: None,
        target: None,
    }
}

fn waehle(host: &mut TestHost, dialog: &str, feld: &str, id: impl ToString) {
    host.set_field(dialog, feld, FieldValue::Choice(id.to_string()))
        .unwrap();
}

fn schalte(host: &mut TestHost, dialog: &str, feld: &str, an: bool) {
    host.set_field(dialog, feld, FieldValue::Toggle(an))
        .unwrap();
}

/// Behälterdialog öffnen und die Werte wie ein Nutzer eintragen (nur sichtbare Felder), ohne OK.
fn behaelter_eintragen(host: &mut TestHost, w: &BehaelterWerte) {
    let d = "behaelter";
    let voll = w.ausfuehrung == Ausfuehrung::Voll;
    waehle(host, d, "ausfuehrung", if voll { "voll" } else { "hohl" });
    waehle(host, d, "breite", w.breite);
    waehle(host, d, "tiefe", w.tiefe);
    waehle(host, d, "hoehe", w.hoehe);
    schalte(host, d, "lippe", w.lippe);
    schalte(host, d, "magnete", w.magnete);
    schalte(host, d, "schrauben", w.schrauben);
    if !voll {
        host.set_field(d, "wand", FieldValue::Number((w.wand, String::new())))
            .unwrap();
        waehle(host, d, "faecher_x", w.faecher_x);
        waehle(host, d, "faecher_y", w.faecher_y);
        schalte(host, d, "leiste", w.leiste);
        host.set_field(
            d,
            "leiste_tiefe",
            FieldValue::Number((w.leiste_tiefe, String::new())),
        )
        .unwrap();
        schalte(host, d, "mulde", w.mulde);
    }
}

/// Behälter über den echten Befehl und Dialog einfügen.
fn einfuegen(host: &mut TestHost, w: &BehaelterWerte) -> Result<(), String> {
    host.run_command("behaelter", ohne_ziel())?;
    behaelter_eintragen(host, w);
    host.press_ok("behaelter")
}

/// Grundplatte über den echten Befehl und Dialog einfügen.
fn platte_einfuegen(host: &mut TestHost, w: &PlatteWerte) -> Result<(), String> {
    host.run_command("grundplatte", ohne_ziel())?;
    let d = "grundplatte";
    waehle(
        host,
        d,
        "ausfuehrung",
        if w.mit_boden { "boden" } else { "schlank" },
    );
    waehle(host, d, "breite", w.breite);
    waehle(host, d, "tiefe", w.tiefe);
    schalte(host, d, "magnete", w.magnete);
    schalte(host, d, "schrauben", w.schrauben);
    host.press_ok(d)
}

fn hat_feld(host: &TestHost, dialog: &str, feld: &str) -> bool {
    host.dialogs()
        .iter()
        .find(|d| d.id == dialog)
        .is_some_and(|d| d.fields.iter().any(|f| f.id == feld))
}

fn schluessel(r: &CompoundRecipe) -> Vec<String> {
    r.steps
        .iter()
        .map(|s| match s {
            CompoundStep::Shape(x) => x.key.clone(),
            CompoundStep::Fillet(x) | CompoundStep::Chamfer(x) => x.key.clone(),
        })
        .collect()
}

#[test]
fn registriert_zwei_befehle() {
    let host = gestartet();
    let r = host.registration().expect("Registrierung");
    let echte: Vec<_> = r
        .commands
        .iter()
        .filter(|c| {
            ![
                "volumen",
                "kaputt",
                "direkt",
                "direkt-platte",
                "zuletzt-setzen",
                "zuletzt-lesen",
            ]
            .contains(&c.id.as_str())
        })
        .collect();
    let ids: Vec<&str> = echte.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids, ["behaelter", "grundplatte"]);
    for c in echte {
        assert_eq!(c.places, ["menu.create"], "{}", c.id);
    }
}

/// Behälter mit den Werten einfügen und das Volumen des einzigen Körpers lesen.
fn volumen_von(w: BehaelterWerte) -> f64 {
    let mut host = gestartet();
    einfuegen(&mut host, &w).unwrap();
    assert_eq!(host.bodies().len(), 1);
    volumen(&mut host)[0].expect("Volumen (Merkmal kern)")
}

fn vollblock(b: u8, t: u8, h: u8, magnete: bool, schrauben: bool) -> BehaelterWerte {
    BehaelterWerte {
        breite: b,
        tiefe: t,
        hoehe: h,
        ausfuehrung: Ausfuehrung::Voll,
        lippe: false,
        magnete,
        schrauben,
        ..BehaelterWerte::default()
    }
}

/// Fläche eines Quadrats mit Seite `s` und Eckenradius `r`.
fn flaeche(s: f64, r: f64) -> f64 {
    s * s - (4.0 - std::f64::consts::PI) * r * r
}

/// Eine verjüngte Stufe (45°) nach Simpson, exakt, weil die Fläche quadratisch in der Höhe ist:
/// unten Seite `s` und Radius `r`; über die Höhe `h` wächst die Seite um 2·h, der Radius um h.
fn stufe(s: f64, r: f64, h: f64) -> f64 {
    h / 6.0 * (flaeche(s, r) + 4.0 * flaeche(s + h, r + h / 2.0) + flaeche(s + 2.0 * h, r + h))
}

fn nahe(ist: f64, soll: f64) {
    assert!(((ist - soll) / soll).abs() < 1e-3, "{ist} statt {soll}");
}

#[test]
fn vollblock_1x1x2_volumen() {
    let v_korpus = flaeche(41.5, 3.75) * (14.0 - 4.75);
    // Unten s = 35,6, r = 0,8; nach 0,8 s = 37,2, r = 1,6; senkrecht 1,8; oben s = 41,5, r = 3,75.
    let v_unten = stufe(35.6, 0.8, 0.8);
    let v_mitte = flaeche(37.2, 1.6) * 1.8;
    let v_oben = stufe(37.2, 1.6, 2.15);
    nahe(
        volumen_von(vollblock(1, 1, 2, false, false)),
        v_korpus + v_unten + v_mitte + v_oben,
    );
}

#[test]
fn loecher_kosten_genau_die_zylinder() {
    let pi = std::f64::consts::PI;
    let ohne = volumen_von(vollblock(2, 1, 2, false, false));
    let mit_magneten = volumen_von(vollblock(2, 1, 2, true, false));
    nahe(ohne - mit_magneten, 8.0 * pi * 3.25 * 3.25 * 2.4);
    let mit_beidem = volumen_von(vollblock(2, 1, 2, true, true));
    nahe(
        mit_magneten - mit_beidem,
        8.0 * pi * 1.5 * 1.5 * (6.0 - 2.4),
    );
}

#[test]
fn hohl_ist_leichter_als_voll() {
    let mut w = vollblock(2, 2, 3, false, false);
    w.lippe = true;
    let voll = volumen_von(w);
    w.ausfuehrung = Ausfuehrung::Hohl;
    let hohl = volumen_von(w);
    assert!(hohl > 0.0 && hohl < voll, "{hohl} gegen {voll}");
}

/// Alle 2^6 Schalter bei zwei Größen und zwei Wandstärken: jeder Bau gelingt mit Volumen > 0.
#[test]
fn alle_kombinationen_bauen() {
    let mut fehler = Vec::new();
    for (b, t, h) in [(1u8, 1u8, 3u8), (2, 1, 4)] {
        for wand in [0.95, 2.4] {
            for bits in 0u32..64 {
                let an = |i: u32| bits & (1 << i) != 0;
                let w = BehaelterWerte {
                    breite: b,
                    tiefe: t,
                    hoehe: h,
                    ausfuehrung: if an(0) {
                        Ausfuehrung::Voll
                    } else {
                        Ausfuehrung::Hohl
                    },
                    lippe: an(1),
                    magnete: an(2),
                    leiste: an(3),
                    mulde: an(4),
                    faecher_x: if an(5) { 2 } else { 1 },
                    faecher_y: if an(5) { 2 } else { 1 },
                    wand,
                    ..BehaelterWerte::default()
                };
                let mut host = gestartet();
                let ergebnis = einfuegen(&mut host, &w);
                let v = ergebnis.and_then(|()| {
                    volumen(&mut host)[0]
                        .filter(|v| *v > 0.0)
                        .ok_or("kein Volumen".into())
                });
                if let Err(e) = v {
                    fehler.push(format!("{b}x{t}x{h} wand {wand} bits {bits:06b}: {e}"));
                }
            }
        }
    }
    assert!(
        fehler.is_empty(),
        "{} Fehler:
{}",
        fehler.len(),
        fehler.join(
            "
"
        )
    );
}

/// Große Behälter (Raster 42, bis 6 × 6 = 252 mm, also mit Innenrundung) mit allen Einbauten
/// bauen auch, und eine tiefe
/// Leiste mit vielen Fächern in y schließt kein Fach zu.
#[test]
fn grosse_und_enge_faelle_bauen() {
    let alles = |b, t, h| BehaelterWerte {
        breite: b,
        tiefe: t,
        hoehe: h,
        mulde: true,
        leiste: true,
        faecher_x: 3,
        faecher_y: 3,
        ..BehaelterWerte::default()
    };
    for (b, t, h) in [(6, 6, 20), (5, 3, 5), (1, 6, 4), (6, 1, 20), (1, 1, 4)] {
        let v = volumen_von(alles(b, t, h));
        assert!(v > 0.0, "{b}x{t}x{h}");
    }
}

/// Bei kleiner Höhe darf die Leistenstütze nicht unter den Fuß ragen (min.z bleibt 0), auch nicht
/// mit Lippe und dicker Wand.
#[test]
fn leiste_bei_hoehe_2_bleibt_im_korpus() {
    for lippe in [false, true] {
        for wand in [0.95, 2.4] {
            let mut host = gestartet();
            let w = BehaelterWerte {
                breite: 2,
                tiefe: 1,
                hoehe: 2,
                lippe,
                leiste: true,
                wand,
                ..BehaelterWerte::default()
            };
            einfuegen(&mut host, &w).unwrap();
            volumen(&mut host);
            let z = host.plugin::<Messbar>().unwrap().unterkante[0];
            assert!(z.abs() < 1e-6, "min.z {z}, lippe {lippe}, wand {wand}");
        }
    }
}

/// Grundplatte mit den Werten einfügen und das Volumen des einzigen Körpers lesen.
fn platten_volumen(w: PlatteWerte) -> f64 {
    let mut host = gestartet();
    platte_einfuegen(&mut host, &w).unwrap();
    assert_eq!(host.bodies().len(), 1);
    volumen(&mut host)[0].expect("Volumen (Merkmal kern)")
}

#[test]
fn schlanke_platte_1x1_volumen() {
    let v_block = flaeche(42.0, 4.0) * 4.65;
    // Tasche von unten nach oben: unten (bei z = 0) s = 36,2, r = 1,1; nach 0,7 s = 37,6,
    // r = 1,8; senkrecht 1,8; oben s = 41,9, r = 3,95. Der Überstand unter z = 0 zählt nicht.
    let v_unten = stufe(36.2, 1.1, 0.7);
    let v_mitte = flaeche(37.6, 1.8) * 1.8;
    let v_oben = stufe(37.6, 1.8, 2.15);
    let w = PlatteWerte {
        breite: 1,
        tiefe: 1,
        ..PlatteWerte::default()
    };
    nahe(platten_volumen(w), v_block - v_unten - v_mitte - v_oben);
}

#[test]
fn platte_mit_boden_und_loechern_baut() {
    let mit = |l: bool| PlatteWerte {
        breite: 3,
        tiefe: 2,
        mit_boden: true,
        magnete: l,
        schrauben: l,
        ..Default::default()
    };
    let ohne = platten_volumen(mit(false));
    let voll = platten_volumen(mit(true));
    assert!(voll > 0.0 && voll < ohne, "{voll} nicht kleiner als {ohne}");
}

/// Grundplatte ohne Dialog einfügen (auch Werte, die der Dialog noch nicht anbietet) und das
/// Volumen des einzigen Körpers lesen.
fn platten_volumen_direkt(w: PlatteWerte) -> f64 {
    let mut host = gestartet();
    host.plugin_mut::<Messbar>().unwrap().direkt_platte = Some(w);
    host.run_command("direkt-platte", ohne_ziel()).unwrap();
    assert_eq!(host.bodies().len(), 1);
    volumen(&mut host)[0].expect("Volumen (Merkmal kern)")
}

#[test]
fn schlanke_platte_mit_inseln_baut() {
    let schlank = |magnete: bool, schrauben: bool| PlatteWerte {
        breite: 2,
        tiefe: 2,
        mit_boden: false,
        magnete,
        schrauben,
        ..Default::default()
    };
    let ohne = platten_volumen_direkt(schlank(false, false));
    for (m, s) in [(true, false), (false, true), (true, true)] {
        let mit = platten_volumen_direkt(schlank(m, s));
        assert!(
            mit > ohne,
            "Magnete {m}, Schrauben {s}: {mit} nicht größer als {ohne}"
        );
        // Über z = t gleichen sich beide Platten; der Unterschied ist die Schicht 0 … t. Sie
        // enthält den Rahmen (Platte ohne die 4 Zelllöcher, Seite 36,2, Radius 1,1), dazu
        // höchstens die 16 Inselquadrate s × s, abzüglich der Löcher.
        let (t, r) = if m {
            (2.4 + 0.6, 6.5 / 2.0 + 1.6)
        } else {
            (3.5, 5.6)
        };
        let rund = |seite: f64, r: f64| seite * seite - (4.0 - std::f64::consts::PI) * r * r;
        let rahmen = rund(84.0, 4.0) - 4.0 * rund(36.2, 1.1);
        let inseln = 16.0 * (8.0 + r) * (8.0 + r);
        assert!(
            (mit - ohne) > rahmen * t && (mit - ohne) < (rahmen + inseln) * t,
            "{m} {s}: {mit} − {ohne}, Rahmen {} … mit Inseln {}",
            rahmen * t,
            (rahmen + inseln) * t
        );
    }
    // Ungleiches Raster mit größtem Magneten baut ebenso.
    let w = PlatteWerte {
        raster_x: 50.0,
        raster_y: 42.0,
        magnet_d: 8.0,
        magnet_tiefe: 4.0,
        ..schlank(true, true)
    };
    assert!(platten_volumen_direkt(w) > 0.0);
}

// ---- Dialoge, Einfügen, Bearbeiten ----

fn eigene_koerper(host: &TestHost) -> Vec<planora_plugin::test_host::TestBody> {
    host.bodies()
        .into_iter()
        .filter(|b| b.owner.as_deref() == Some("planora.gridfinity"))
        .collect()
}

#[test]
fn behaelter_einfuegen() {
    let mut host = gestartet();
    host.run_command("behaelter", ohne_ziel()).unwrap();
    host.press_ok("behaelter").unwrap();
    let k = eigene_koerper(&host);
    assert_eq!(k.len(), 1);
    assert_eq!(k[0].props.name, "Gridfinity bin 2×1×3");
    assert!(k[0].compound.is_some());
    assert_eq!(
        Teil::lesen(&k[0].params),
        Some(Teil::Behaelter(BehaelterWerte::default()))
    );
    assert!(host.dialogs().is_empty());
}

#[test]
fn vollblock_name() {
    let mut host = gestartet();
    host.run_command("behaelter", ohne_ziel()).unwrap();
    waehle(&mut host, "behaelter", "ausfuehrung", "voll");
    host.press_ok("behaelter").unwrap();
    assert_eq!(
        eigene_koerper(&host)[0].props.name,
        "Gridfinity bin 2×1×3 solid"
    );
}

#[test]
fn grundplatte_einfuegen() {
    let mut host = gestartet();
    host.run_command("grundplatte", ohne_ziel()).unwrap();
    host.press_ok("grundplatte").unwrap();
    let k = eigene_koerper(&host);
    assert_eq!(k.len(), 1);
    assert_eq!(k[0].props.name, "Gridfinity baseplate 3×3");
    assert!(k[0].compound.is_some());
}

#[test]
fn ausfuehrung_wechseln_zeigt_dialog_neu() {
    let mut host = gestartet();
    host.run_command("behaelter", ohne_ziel()).unwrap();
    host.set_field(
        "behaelter",
        "wand",
        FieldValue::Number((1.5, String::new())),
    )
    .unwrap();
    waehle(&mut host, "behaelter", "ausfuehrung", "voll");
    assert!(!hat_feld(&host, "behaelter", "wand"));
    assert!(!hat_feld(&host, "behaelter", "faecher_x"));
    assert!(!hat_feld(&host, "behaelter", "mulde"));
    waehle(&mut host, "behaelter", "ausfuehrung", "hohl");
    assert!(hat_feld(&host, "behaelter", "wand"));
    let Some(FieldValue::Number((wand, _))) = host.field("behaelter", "wand") else {
        panic!("Feld wand ohne Zahl");
    };
    assert_eq!(*wand, 1.5);
}

#[test]
fn platte_zeigt_loecher_auch_schlank() {
    let mut host = gestartet();
    host.run_command("grundplatte", ohne_ziel()).unwrap();
    assert!(hat_feld(&host, "grundplatte", "magnete"));
    assert!(hat_feld(&host, "grundplatte", "schrauben"));
    waehle(&mut host, "grundplatte", "ausfuehrung", "boden");
    assert!(hat_feld(&host, "grundplatte", "magnete"));
    assert!(hat_feld(&host, "grundplatte", "schrauben"));
}

#[test]
fn ungueltige_wand_laesst_dialog_offen() {
    let mut host = gestartet();
    host.run_command("behaelter", ohne_ziel()).unwrap();
    host.set_field(
        "behaelter",
        "wand",
        FieldValue::Number((3.0, String::new())),
    )
    .unwrap();
    host.press_ok("behaelter").unwrap();
    assert!(eigene_koerper(&host).is_empty());
    assert_eq!(host.dialogs().len(), 1);
    assert!(
        host.messages()
            .iter()
            .any(|(l, t)| *l == Level::Error && t.contains("wall thickness")),
        "{:?}",
        host.messages()
    );
    // Die Eingabe blieb stehen.
    let Some(FieldValue::Number((wand, _))) = host.field("behaelter", "wand") else {
        panic!("Feld wand ohne Zahl");
    };
    assert_eq!(*wand, 3.0);
}

#[test]
fn bearbeiten_ersetzt_und_behaelt_schluessel() {
    let mut host = gestartet();
    let w = BehaelterWerte {
        breite: 1,
        tiefe: 1,
        hoehe: 2,
        ausfuehrung: Ausfuehrung::Voll,
        ..BehaelterWerte::default()
    };
    einfuegen(&mut host, &w).unwrap();
    let alt = eigene_koerper(&host).remove(0);
    host.edit_body(alt.id).unwrap();
    waehle(&mut host, "behaelter", "breite", 3);
    waehle(&mut host, "behaelter", "tiefe", 2);
    waehle(&mut host, "behaelter", "hoehe", 6);
    host.press_ok("behaelter").unwrap();
    let k = eigene_koerper(&host);
    assert_eq!(k.len(), 1);
    assert_eq!(k[0].id, alt.id);
    let Some(Teil::Behaelter(neu)) = Teil::lesen(&k[0].params) else {
        panic!("params nicht lesbar");
    };
    assert_eq!((neu.breite, neu.tiefe, neu.hoehe), (3, 2, 6));
    assert_eq!(neu.ausfuehrung, Ausfuehrung::Voll);
    assert_eq!(k[0].props.name, "Gridfinity bin 3×2×6 solid");
    assert_eq!(
        schluessel(k[0].compound.as_ref().unwrap()),
        schluessel(alt.compound.as_ref().unwrap())
    );
}

#[test]
fn bearbeiten_abbrechen_aendert_nichts() {
    let mut host = gestartet();
    einfuegen(&mut host, &BehaelterWerte::default()).unwrap();
    let alt = eigene_koerper(&host).remove(0);
    host.edit_body(alt.id).unwrap();
    waehle(&mut host, "behaelter", "breite", 5);
    host.press_cancel("behaelter").unwrap();
    let k = eigene_koerper(&host);
    assert_eq!(k.len(), 1);
    assert_eq!(k[0].params, alt.params);
    assert_eq!(k[0].props.name, alt.props.name);
    assert!(host.dialogs().is_empty());
}

#[test]
fn abbruch_einfuegen_hinterlaesst_nichts() {
    let mut host = gestartet();
    host.run_command("behaelter", ohne_ziel()).unwrap();
    host.press_cancel("behaelter").unwrap();
    assert!(host.bodies().is_empty());
    assert!(host.dialogs().is_empty());
    assert!(host.undo_labels().is_empty());
}

#[test]
fn kaputte_params_beim_bearbeiten() {
    let mut host = gestartet();
    host.run_command("kaputt", ohne_ziel()).unwrap();
    let antwort = host.plugin::<Messbar>().unwrap().kaputt.clone();
    assert_eq!(
        antwort,
        Some(Err("The stored values of this part cannot be read.".into()))
    );
    assert!(host.dialogs().is_empty());
}

#[test]
fn ausgeblendete_ungueltige_wand_blockiert_vollblock_nicht() {
    let mut host = gestartet();
    host.run_command("behaelter", ohne_ziel()).unwrap();
    host.set_field(
        "behaelter",
        "wand",
        FieldValue::Number((3.0, String::new())),
    )
    .unwrap();
    waehle(&mut host, "behaelter", "ausfuehrung", "voll");
    host.press_ok("behaelter").unwrap();
    assert_eq!(eigene_koerper(&host).len(), 1);
    assert!(host.dialogs().is_empty());
}

#[test]
fn recht_wird_erst_erfragt_dann_eingefuegt() {
    let mut host = TestHost::new()
        .with_plugin_id("planora.gridfinity")
        .with_language("en")
        .with_texts("de", include_str!("../languages/de.ftl"))
        .with_texts("en", include_str!("../languages/en.ftl"));
    host.start(Messbar::default()).unwrap();
    host.run_command("grundplatte", ohne_ziel()).unwrap();
    host.press_ok("grundplatte").unwrap();
    assert!(eigene_koerper(&host).is_empty());
    host.grant(Right::ModelWrite);
    assert_eq!(eigene_koerper(&host).len(), 1);
}

#[test]
fn verweigertes_recht_meldet_fehler() {
    let mut host = TestHost::new()
        .with_plugin_id("planora.gridfinity")
        .with_language("en")
        .with_texts("en", include_str!("../languages/en.ftl"));
    host.start(Messbar::default()).unwrap();
    host.run_command("grundplatte", ohne_ziel()).unwrap();
    host.press_ok("grundplatte").unwrap();
    host.deny(Right::ModelWrite);
    assert!(eigene_koerper(&host).is_empty());
    assert!(host.messages().iter().any(|(l, _)| *l == Level::Error));
}

/// Behälter mit beliebigen Maßen direkt aus der Bauanleitung einfügen und das Volumen lesen.
fn volumen_direkt(w: BehaelterWerte) -> f64 {
    let mut host = gestartet();
    host.plugin_mut::<Messbar>().unwrap().direkt = Some(w);
    host.run_command("direkt", ohne_ziel()).unwrap();
    assert_eq!(host.bodies().len(), 1);
    volumen(&mut host)[0].expect("Volumen (Merkmal kern)")
}

/// Wie `volumen_direkt`, gibt aber den Kernfehler zurück, statt abzubrechen.
fn bau_direkt(w: BehaelterWerte) -> Result<f64, String> {
    let mut host = gestartet();
    host.plugin_mut::<Messbar>().unwrap().direkt = Some(w);
    host.run_command("direkt", ohne_ziel())?;
    volumen(&mut host)
        .first()
        .copied()
        .flatten()
        .filter(|v| *v > 0.0)
        .ok_or_else(|| "kein Volumen".into())
}

/// Kleine Behälter über alle Rasterpaare aus {30, 42, 60, 100} (auch ungleiche wie 60 × 30),
/// hohl mit Mulde, Fächern 2 × 2, Leiste und Lippe, flach (Höhe 3) und hoch (Höhe 20): Jeder
/// Bau gelingt. Hohe, schmale Behälter mit Mulde scheiterten früher am Abstand der Mulde zum
/// Eckbogen (siehe `hohl` in `behaelter.rs`). Eine Größe je Test, damit sie parallel laufen.
fn raster_kombinationen_bauen(breite: u8, tiefe: u8) {
    const RASTER: [f64; 4] = [30.0, 42.0, 60.0, 100.0];
    let mut fehler = Vec::new();
    for rx in RASTER {
        for ry in RASTER {
            for hoehe in [3u8, 20] {
                let w = BehaelterWerte {
                    raster_x: rx,
                    raster_y: ry,
                    breite,
                    tiefe,
                    hoehe,
                    lippe: true,
                    mulde: true,
                    leiste: true,
                    faecher_x: 2,
                    faecher_y: 2,
                    ..BehaelterWerte::default()
                };
                if let Err(e) = bau_direkt(w) {
                    fehler.push(format!("{breite}x{tiefe}x{hoehe} Raster {rx}x{ry}: {e}"));
                }
            }
        }
    }
    assert!(
        fehler.is_empty(),
        "{} Fehler:
{}",
        fehler.len(),
        fehler.join(
            "
"
        )
    );
}

/// Über 252 mm Außenwand entfällt `innen-rundung` (`RUNDUNG_MAX_MM`): 3 × 1 × 3 bei Raster 100
/// (300 mm) baut hohl mit Mulde, Fächern, Leiste und Lippe.
#[test]
fn ueber_252_mm_baut_ohne_innenrundung() {
    let w = BehaelterWerte {
        raster_x: 100.0,
        raster_y: 100.0,
        breite: 3,
        tiefe: 1,
        hoehe: 3,
        lippe: true,
        mulde: true,
        leiste: true,
        faecher_x: 2,
        faecher_y: 2,
        ..BehaelterWerte::default()
    };
    let v = bau_direkt(w).unwrap();
    assert!(v < 300.0 * 100.0 * 21.0, "{v}");
}

/// Ohne Lippe ist die Eckfläche am höchsten, der strengste Fall für den Mulden-Abstand:
/// 1 × 1 × 20 mit Mulde bei Raster 30, 42 und 60 baut.
#[test]
fn hoch_ohne_lippe_mit_mulde_baut() {
    let mut fehler = Vec::new();
    for r in [30.0, 42.0, 60.0] {
        let w = BehaelterWerte {
            raster_x: r,
            raster_y: r,
            breite: 1,
            tiefe: 1,
            hoehe: 20,
            lippe: false,
            mulde: true,
            ..BehaelterWerte::default()
        };
        if let Err(e) = bau_direkt(w) {
            fehler.push(format!("Raster {r}: {e}"));
        }
    }
    assert!(
        fehler.is_empty(),
        "{}",
        fehler.join(
            "
"
        )
    );
}

#[test]
fn raster_kombinationen_1x1() {
    raster_kombinationen_bauen(1, 1);
}

#[test]
fn raster_kombinationen_2x1() {
    raster_kombinationen_bauen(2, 1);
}

#[test]
fn raster_kombinationen_1x2() {
    raster_kombinationen_bauen(1, 2);
}

/// Hohl mit allem (Lippe, Magnete, Schrauben, Fächer 2 × 2, Leiste, Mulde) bei Raster 42 und
/// Höheneinheit `einheit`: Der Kern baut. Bei Einheit 15 und Höhe 20 ist der Innenraum 300 mm
/// hoch, mehr als doppelt so hoch wie bei der Vorgabe 7.
fn einheit_bauen(breite: u8, tiefe: u8, hoehe: u8, einheit: f64) {
    let w = BehaelterWerte {
        breite,
        tiefe,
        hoehe,
        einheit,
        lippe: true,
        magnete: true,
        schrauben: true,
        faecher_x: 2,
        faecher_y: 2,
        leiste: true,
        mulde: true,
        ..BehaelterWerte::default()
    };
    let v =
        bau_direkt(w).unwrap_or_else(|e| panic!("{breite}x{tiefe}x{hoehe} Einheit {einheit}: {e}"));
    let quader = f64::from(breite) * 42.0 * f64::from(tiefe) * 42.0 * f64::from(hoehe) * einheit;
    assert!(v < quader, "{v} nicht kleiner als {quader}");
}

#[test]
fn einheit_15_hoehe_20_1x1() {
    einheit_bauen(1, 1, 20, 15.0);
}

#[test]
fn einheit_15_hoehe_20_6x1() {
    einheit_bauen(6, 1, 20, 15.0);
}

#[test]
fn einheit_15_hoehe_20_6x6() {
    einheit_bauen(6, 6, 20, 15.0);
}

#[test]
fn einheit_15_hoehe_20_2x3() {
    einheit_bauen(2, 3, 20, 15.0);
}

/// Die kleinste Einheit mit der kleinsten erlaubten Höhe (3 × 5 = 15 mm ≥ 14 mm).
#[test]
fn einheit_5_hoehe_3_1x1() {
    einheit_bauen(1, 1, 3, 5.0);
}

/// Grundplatte direkt aus der Bauanleitung; gibt den Kernfehler zurück, statt abzubrechen.
fn bau_platte_direkt(w: PlatteWerte) -> Result<f64, String> {
    let mut host = gestartet();
    host.plugin_mut::<Messbar>().unwrap().direkt_platte = Some(w);
    host.run_command("direkt-platte", ohne_ziel())?;
    volumen(&mut host)
        .first()
        .copied()
        .flatten()
        .filter(|v| *v > 0.0)
        .ok_or_else(|| "kein Volumen".into())
}

/// Grundplatten über alle Rasterpaare aus {30, 42, 60, 100} (auch ungleiche): Jeder Bau gelingt.
/// `vorlage` legt Ausführung, Löcher und Magnetmaß fest, Raster und Größe setzt die Schleife. Bei
/// Raster 30 bleiben zwischen den Inseln einer Zelle nur wenige Millimeter. Ein Fall je Test,
/// damit sie parallel laufen.
fn platten_raster_bauen(breite: u8, tiefe: u8, vorlage: PlatteWerte) {
    const RASTER: [f64; 4] = [30.0, 42.0, 60.0, 100.0];
    let mut fehler = Vec::new();
    for rx in RASTER {
        for ry in RASTER {
            let w = PlatteWerte {
                breite,
                tiefe,
                raster_x: rx,
                raster_y: ry,
                ..vorlage
            };
            match bau_platte_direkt(w) {
                Ok(v) if v >= f64::from(breite) * rx * f64::from(tiefe) * ry * 20.0 => {
                    fehler.push(format!(
                        "{breite}x{tiefe} Raster {rx}x{ry}: Volumen {v} zu groß"
                    ));
                }
                Ok(_) => {}
                Err(e) => fehler.push(format!("{breite}x{tiefe} Raster {rx}x{ry}: {e}")),
            }
        }
    }
    assert!(
        fehler.is_empty(),
        "{} Fehler:\n{}",
        fehler.len(),
        fehler.join("\n")
    );
}

/// Vorlage einer Grundplatte für `platten_raster_bauen`.
fn platte(mit_boden: bool, magnete: bool, schrauben: bool, magnet: (f64, f64)) -> PlatteWerte {
    PlatteWerte {
        mit_boden,
        magnete,
        schrauben,
        magnet_d: magnet.0,
        magnet_tiefe: magnet.1,
        ..PlatteWerte::default()
    }
}

const MAGNET_VORGABE: (f64, f64) = (6.5, 2.4);

#[test]
fn platte_raster_schlank_magnete_1x1() {
    platten_raster_bauen(1, 1, platte(false, true, false, MAGNET_VORGABE));
}

#[test]
fn platte_raster_schlank_magnete_2x1() {
    platten_raster_bauen(2, 1, platte(false, true, false, MAGNET_VORGABE));
}

/// Kleinster Magnet (⌀ 3, 1 tief): die kleinsten Inseln.
#[test]
fn platte_raster_schlank_magnet_klein_2x1() {
    platten_raster_bauen(2, 1, platte(false, true, false, (3.0, 1.0)));
}

#[test]
fn platte_raster_schlank_schrauben_1x1() {
    platten_raster_bauen(1, 1, platte(false, false, true, MAGNET_VORGABE));
}

#[test]
fn platte_raster_schlank_schrauben_2x1() {
    platten_raster_bauen(2, 1, platte(false, false, true, MAGNET_VORGABE));
}

/// Magnete und Schrauben mit dem größten Magneten (⌀ 8, 4 tief): die größten Inseln.
#[test]
fn platte_raster_schlank_beide_1x1() {
    platten_raster_bauen(1, 1, platte(false, true, true, (8.0, 4.0)));
}

#[test]
fn platte_raster_schlank_beide_2x1() {
    platten_raster_bauen(2, 1, platte(false, true, true, (8.0, 4.0)));
}

#[test]
fn platte_raster_schlank_ohne_1x1() {
    platten_raster_bauen(1, 1, platte(false, false, false, MAGNET_VORGABE));
}

#[test]
fn platte_raster_schlank_ohne_2x1() {
    platten_raster_bauen(2, 1, platte(false, false, false, MAGNET_VORGABE));
}

#[test]
fn platte_raster_boden_alle_1x1() {
    platten_raster_bauen(1, 1, platte(true, true, true, (8.0, 4.0)));
}

#[test]
fn platte_raster_boden_alle_2x1() {
    platten_raster_bauen(2, 1, platte(true, true, true, MAGNET_VORGABE));
}

/// Raster 50 × 50: der Körper baut und ist kleiner als der volle Quader.
#[test]
fn behaelter_50x50_baut() {
    let w = BehaelterWerte {
        raster_x: 50.0,
        raster_y: 50.0,
        ..vollblock(2, 1, 3, true, true)
    };
    let v = volumen_direkt(w);
    assert!(v > 0.0);
    assert!(v < 2.0 * 50.0 * 50.0 * 21.0, "{v}");
}

/// Ungleiches Raster, andere Einheit, anderes Magnetmaß: Das Loch-Volumen folgt den Werten.
#[test]
fn behaelter_50x42_magnetmass_im_volumen() {
    let pi = std::f64::consts::PI;
    let w = |magnete| BehaelterWerte {
        raster_x: 50.0,
        raster_y: 42.0,
        einheit: 9.0,
        magnet_d: 8.0,
        magnet_tiefe: 3.0,
        ..vollblock(2, 1, 2, magnete, false)
    };
    let ohne = volumen_direkt(w(false));
    let mit = volumen_direkt(w(true));
    nahe(ohne - mit, 8.0 * pi * 4.0 * 4.0 * 3.0);
}

/// Hohl mit Lippe, Fächern, Leiste und Mulde bei Raster 50 × 42 und Einheit 9: Der Kern baut.
#[test]
fn behaelter_hohl_50x42_baut() {
    let w = BehaelterWerte {
        raster_x: 50.0,
        raster_y: 42.0,
        einheit: 9.0,
        breite: 2,
        tiefe: 2,
        hoehe: 4,
        lippe: true,
        faecher_x: 2,
        faecher_y: 2,
        leiste: true,
        mulde: true,
        ..BehaelterWerte::default()
    };
    let v = volumen_direkt(w);
    assert!(v > 0.0 && v < 100.0 * 84.0 * 36.0, "{v}");
}

fn zahl(host: &TestHost, dialog: &str, feld: &str) -> f64 {
    match host.field(dialog, feld) {
        Some(FieldValue::Number((x, _))) => *x,
        a => panic!("Feld {feld} ohne Zahl: {a:?}"),
    }
}

fn setze(host: &mut TestHost, dialog: &str, feld: &str, x: f64) {
    host.set_field(dialog, feld, FieldValue::Number((x, String::new())))
        .unwrap();
}

/// Die Datei `zuletzt` mit `b` füllen (über einen Befehl, denn `data` braucht einen Aufruf).
fn zuletzt_setzen(host: &mut TestHost, b: Vec<u8>) {
    host.plugin_mut::<Messbar>().unwrap().zuletzt_bytes = Some(b);
    host.run_command("zuletzt-setzen", ohne_ziel()).unwrap();
}

fn zuletzt_lesen(host: &mut TestHost) -> Option<Vec<u8>> {
    host.run_command("zuletzt-lesen", ohne_ziel()).unwrap();
    host.plugin::<Messbar>().unwrap().zuletzt_gelesen.clone()
}

/// Raster 50 im Dialog eingeben und OK: Der Körper trägt die Werte und baut.
#[test]
fn raster_eingabe_baut_50er_behaelter() {
    let mut host = gestartet();
    host.run_command("behaelter", ohne_ziel()).unwrap();
    assert_eq!(zahl(&host, "behaelter", "raster_x"), 42.0);
    assert_eq!(zahl(&host, "behaelter", "einheit"), 7.0);
    setze(&mut host, "behaelter", "raster_x", 50.0);
    setze(&mut host, "behaelter", "raster_y", 50.0);
    host.press_ok("behaelter").unwrap();
    let k = eigene_koerper(&host);
    assert_eq!(k.len(), 1);
    let Some(Teil::Behaelter(w)) = Teil::lesen(&k[0].params) else {
        panic!("params nicht lesbar");
    };
    assert_eq!((w.raster_x, w.raster_y), (50.0, 50.0));
    assert_eq!(k[0].props.note.as_deref(), Some("Grid 100 × 50 × 21 mm"));
    let v = volumen(&mut host)[0].expect("Volumen (Merkmal kern)");
    assert!(v > 0.0 && v < 2.0 * 50.0 * 50.0 * 21.0, "{v}");
}

/// Krumme Maße in der Bemerkung: höchstens eine Nachkommastelle, mit dem Dezimalzeichen der
/// Sprache (3 · 7,1 = 21,299999999999997 erscheint als „21,3“ bzw. „21.3“).
#[test]
fn bemerkung_mit_dezimalzeichen_der_sprache() {
    for (sprache, erwartet) in [
        ("de", "Raster 82,2 × 41,1 × 21,3 mm"),
        ("en", "Grid 82.2 × 41.1 × 21.3 mm"),
    ] {
        let mut host = TestHost::new()
            .with_plugin_id("planora.gridfinity")
            .with_language(sprache)
            .with_texts("de", include_str!("../languages/de.ftl"))
            .with_texts("en", include_str!("../languages/en.ftl"));
        host.start(Messbar::default()).unwrap();
        host.grant(Right::ModelWrite);
        host.run_command("behaelter", ohne_ziel()).unwrap();
        setze(&mut host, "behaelter", "raster_x", 41.1);
        setze(&mut host, "behaelter", "raster_y", 41.1);
        setze(&mut host, "behaelter", "einheit", 7.1);
        host.press_ok("behaelter").unwrap();
        let k = eigene_koerper(&host);
        assert_eq!(k[0].props.note.as_deref(), Some(erwartet), "{sprache}");
    }
}

/// Die Magnetmaße stehen nur bei eingeschalteten Magnetlöchern im Dialog, in jeder Ausführung.
#[test]
fn magnetfelder_erscheinen_nur_mit_magneten() {
    let mut host = gestartet();
    let felder =
        |h: &TestHost, d: &str| (hat_feld(h, d, "magnet_d"), hat_feld(h, d, "magnet_tiefe"));
    host.run_command("behaelter", ohne_ziel()).unwrap();
    assert_eq!(felder(&host, "behaelter"), (false, false));
    schalte(&mut host, "behaelter", "magnete", true);
    assert_eq!(felder(&host, "behaelter"), (true, true));
    waehle(&mut host, "behaelter", "ausfuehrung", "voll");
    assert_eq!(felder(&host, "behaelter"), (true, true));
    waehle(&mut host, "behaelter", "ausfuehrung", "hohl");
    setze(&mut host, "behaelter", "magnet_d", 5.0);
    schalte(&mut host, "behaelter", "magnete", false);
    assert_eq!(felder(&host, "behaelter"), (false, false));
    // Beim Wiedereinschalten ist der eingegebene Wert noch da.
    schalte(&mut host, "behaelter", "magnete", true);
    assert_eq!(zahl(&host, "behaelter", "magnet_d"), 5.0);
    host.press_cancel("behaelter").unwrap();

    host.run_command("grundplatte", ohne_ziel()).unwrap();
    assert_eq!(felder(&host, "grundplatte"), (false, false));
    schalte(&mut host, "grundplatte", "magnete", true);
    assert_eq!(felder(&host, "grundplatte"), (true, true));
    waehle(&mut host, "grundplatte", "ausfuehrung", "boden");
    assert_eq!(felder(&host, "grundplatte"), (true, true));
    schalte(&mut host, "grundplatte", "magnete", false);
    assert_eq!(felder(&host, "grundplatte"), (false, false));
}

/// Nach einem OK zeigt der nächste Dialog (auch der andere) die Maße vorbelegt; Abbrechen merkt nichts.
#[test]
fn zuletzt_fuellt_naechsten_dialog_vor() {
    let mut host = gestartet();
    host.run_command("behaelter", ohne_ziel()).unwrap();
    setze(&mut host, "behaelter", "raster_x", 50.0);
    setze(&mut host, "behaelter", "einheit", 9.0);
    schalte(&mut host, "behaelter", "magnete", true);
    setze(&mut host, "behaelter", "magnet_d", 5.0);
    setze(&mut host, "behaelter", "magnet_tiefe", 3.0);
    host.press_ok("behaelter").unwrap();

    host.run_command("behaelter", ohne_ziel()).unwrap();
    assert_eq!(zahl(&host, "behaelter", "raster_x"), 50.0);
    assert_eq!(zahl(&host, "behaelter", "raster_y"), 42.0);
    assert_eq!(zahl(&host, "behaelter", "einheit"), 9.0);
    // Die Schalter kommen nicht mit; die Magnetmaße sind erst mit dem Schalter zu sehen.
    assert!(!hat_feld(&host, "behaelter", "magnet_d"));
    schalte(&mut host, "behaelter", "magnete", true);
    assert_eq!(zahl(&host, "behaelter", "magnet_d"), 5.0);
    assert_eq!(zahl(&host, "behaelter", "magnet_tiefe"), 3.0);
    setze(&mut host, "behaelter", "raster_x", 60.0);
    host.press_cancel("behaelter").unwrap();

    host.run_command("grundplatte", ohne_ziel()).unwrap();
    assert_eq!(zahl(&host, "grundplatte", "raster_x"), 50.0);
    // Die Platte schreibt die Einheit nicht um.
    setze(&mut host, "grundplatte", "raster_x", 45.0);
    host.press_ok("grundplatte").unwrap();
    host.run_command("behaelter", ohne_ziel()).unwrap();
    assert_eq!(zahl(&host, "behaelter", "raster_x"), 45.0);
    assert_eq!(zahl(&host, "behaelter", "einheit"), 9.0);
}

/// Auch ein Bearbeiten-OK merkt die Maße.
#[test]
fn bearbeiten_ok_schreibt_zuletzt() {
    let mut host = gestartet();
    einfuegen(&mut host, &BehaelterWerte::default()).unwrap();
    let alt = eigene_koerper(&host).remove(0);
    host.edit_body(alt.id).unwrap();
    setze(&mut host, "behaelter", "raster_y", 55.0);
    host.press_ok("behaelter").unwrap();
    host.run_command("behaelter", ohne_ziel()).unwrap();
    assert_eq!(zahl(&host, "behaelter", "raster_y"), 55.0);
}

/// Kaputte, falsch lange oder teilweise ungültige Datei: Vorgaben, teilweise nur je Wert.
#[test]
fn zuletzt_kaputt_ergibt_vorgaben() {
    let mut host = gestartet();
    zuletzt_setzen(&mut host, vec![1, 2, 3]);
    host.run_command("behaelter", ohne_ziel()).unwrap();
    assert_eq!(zahl(&host, "behaelter", "raster_x"), 42.0);
    assert_eq!(zahl(&host, "behaelter", "einheit"), 7.0);
    host.press_cancel("behaelter").unwrap();

    // Richtige Länge, aber Rx = 500 (ungültig), Ry = 50 (gültig), Einheit NaN.
    let mut b = vec![1u8];
    for v in [500.0, 50.0, f64::NAN, 5.0, 3.0] {
        b.extend(f64::to_le_bytes(v));
    }
    zuletzt_setzen(&mut host, b);
    host.run_command("behaelter", ohne_ziel()).unwrap();
    assert_eq!(zahl(&host, "behaelter", "raster_x"), 42.0);
    assert_eq!(zahl(&host, "behaelter", "raster_y"), 50.0);
    assert_eq!(zahl(&host, "behaelter", "einheit"), 7.0);
    host.press_cancel("behaelter").unwrap();

    // Unbekannte Formatnummer: alles Vorgabe.
    let mut b = vec![7u8];
    for v in [50.0, 50.0, 9.0, 5.0, 3.0] {
        b.extend(f64::to_le_bytes(v));
    }
    zuletzt_setzen(&mut host, b);
    host.run_command("grundplatte", ohne_ziel()).unwrap();
    assert_eq!(zahl(&host, "grundplatte", "raster_x"), 42.0);
}

/// Ein Körper im Format 1 öffnet den Dialog mit 42 / 7 / 6,5.
#[test]
fn format1_teil_bearbeiten() {
    let mut host = gestartet();
    let mut b = Teil::Behaelter(BehaelterWerte::default()).kodieren();
    b.truncate(24);
    b[0] = 1;
    let m = host.plugin_mut::<Messbar>().unwrap();
    m.direkt = Some(BehaelterWerte::default());
    m.direkt_params = Some(b);
    host.run_command("direkt", ohne_ziel()).unwrap();
    let k = eigene_koerper(&host).remove(0);
    host.edit_body(k.id).unwrap();
    assert_eq!(zahl(&host, "behaelter", "raster_x"), 42.0);
    assert_eq!(zahl(&host, "behaelter", "raster_y"), 42.0);
    assert_eq!(zahl(&host, "behaelter", "einheit"), 7.0);
    schalte(&mut host, "behaelter", "magnete", true);
    assert_eq!(zahl(&host, "behaelter", "magnet_d"), 6.5);
    assert_eq!(zahl(&host, "behaelter", "magnet_tiefe"), 2.4);
}

/// Ungültige Magnetmaße blockieren nicht, wenn die Magnetlöcher aus sind (die Felder fehlen dann).
#[test]
fn ungueltiger_magnet_bei_aus_blockiert_nicht() {
    let mut host = gestartet();
    host.run_command("behaelter", ohne_ziel()).unwrap();
    schalte(&mut host, "behaelter", "magnete", true);
    setze(&mut host, "behaelter", "magnet_d", 1.0);
    // Mit Magneten an blockiert der ungültige Wert.
    host.press_ok("behaelter").unwrap();
    assert!(eigene_koerper(&host).is_empty());
    assert!(
        host.messages()
            .iter()
            .any(|(l, t)| *l == Level::Error && t.contains("magnet"))
    );
    schalte(&mut host, "behaelter", "magnete", false);
    host.press_ok("behaelter").unwrap();
    assert_eq!(eigene_koerper(&host).len(), 1);

    // Die ungültige Eingabe wird nicht gemerkt: Der nächste Dialog hat den Vorgabewert.
    host.run_command("behaelter", ohne_ziel()).unwrap();
    schalte(&mut host, "behaelter", "magnete", true);
    assert_eq!(zahl(&host, "behaelter", "magnet_d"), 6.5);
    host.press_cancel("behaelter").unwrap();
    assert_eq!(zuletzt_lesen(&mut host).map(|b| b.len()), Some(41));
}
