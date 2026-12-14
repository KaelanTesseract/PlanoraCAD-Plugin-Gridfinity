//! Zeitmessung der schlimmsten Fälle. Nur im Release-Build sinnvoll und darum `#[ignore]`:
//! `cargo test --profile messung --test messung -- --ignored --nocapture --test-threads=1`
//! (das Profil `messung` ist das Release-Profil ohne LTO). Das Ziel steht in der Spec unter „Geschwindigkeit“: je Fall unter 3 s.

use std::time::{Duration, Instant};

use planora_gridfinity::Gridfinity;
use planora_gridfinity::params::{HOEHE_MAX, ZELLEN_MAX};
use planora_plugin::test_host::TestHost;
use planora_plugin::types::{CommandContext, FieldValue, Right};

const GRENZE: Duration = Duration::from_secs(3);

/// Eigene Grenze der schlanken Platte 6 × 6 mit Inseln: gemessen 4,5 bis 4,8 s, vom Controller
/// so hingenommen (Ausbau-Spec, „Geschwindigkeit“); die Zellgrenzen bleiben.
const GRENZE_INSELN: Duration = Duration::from_secs(5);

fn gestartet() -> TestHost {
    let mut host = TestHost::new()
        .with_plugin_id("planora.gridfinity")
        .with_language("en")
        .with_texts("de", include_str!("../languages/de.ftl"))
        .with_texts("en", include_str!("../languages/en.ftl"));
    host.start(Gridfinity::default()).unwrap();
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

fn zahl(host: &mut TestHost, dialog: &str, feld: &str, x: f64) {
    host.set_field(dialog, feld, FieldValue::Number((x, String::new())))
        .unwrap();
}

/// Behälter mit allem an (Fächer 3×3) über den echten Dialog einfügen; Dauer des Befehls.
fn behaelter_zeit(n: u8, hoehe: u8) -> Duration {
    behaelter_zeit_raster(n, hoehe, 42.0)
}

/// Wie `behaelter_zeit`, aber mit eigenem Raster (x und y gleich).
fn behaelter_zeit_raster(n: u8, hoehe: u8, raster: f64) -> Duration {
    let mut host = gestartet();
    let start = Instant::now();
    host.run_command("behaelter", ohne_ziel()).unwrap();
    let d = "behaelter";
    waehle(&mut host, d, "ausfuehrung", "hohl");
    zahl(&mut host, d, "raster_x", raster);
    zahl(&mut host, d, "raster_y", raster);
    waehle(&mut host, d, "breite", n);
    waehle(&mut host, d, "tiefe", n);
    waehle(&mut host, d, "hoehe", hoehe);
    schalte(&mut host, d, "lippe", true);
    schalte(&mut host, d, "magnete", true);
    schalte(&mut host, d, "schrauben", true);
    waehle(&mut host, d, "faecher_x", 3);
    waehle(&mut host, d, "faecher_y", 3);
    schalte(&mut host, d, "leiste", true);
    schalte(&mut host, d, "mulde", true);
    host.press_ok(d).unwrap();
    let dauer = start.elapsed();
    assert_eq!(host.bodies().len(), 1);
    dauer
}

/// Grundplatte mit Boden und allen Löchern über den echten Dialog einfügen; Dauer des Befehls.
fn platte_zeit(n: u8) -> Duration {
    platte_zeit_raster(n, 42.0)
}

/// Wie `platte_zeit`, aber mit eigenem Raster (x und y gleich).
fn platte_zeit_raster(n: u8, raster: f64) -> Duration {
    let mut host = gestartet();
    let start = Instant::now();
    host.run_command("grundplatte", ohne_ziel()).unwrap();
    let d = "grundplatte";
    waehle(&mut host, d, "ausfuehrung", "boden");
    zahl(&mut host, d, "raster_x", raster);
    zahl(&mut host, d, "raster_y", raster);
    waehle(&mut host, d, "breite", n);
    waehle(&mut host, d, "tiefe", n);
    schalte(&mut host, d, "magnete", true);
    schalte(&mut host, d, "schrauben", true);
    host.press_ok(d).unwrap();
    let dauer = start.elapsed();
    assert_eq!(host.bodies().len(), 1);
    dauer
}

#[test]
#[ignore = "Zeitmessung, nur im Release-Build"]
fn groesster_behaelter() {
    let dauer = behaelter_zeit(ZELLEN_MAX, HOEHE_MAX);
    println!(
        "groesster_behaelter {ZELLEN_MAX}x{ZELLEN_MAX}x{HOEHE_MAX} mit allem, Faecher 3x3: {dauer:?}"
    );
    assert!(dauer < GRENZE, "zu langsam: {dauer:?}");
}

/// Schlanke Platte mit Magneten und Schrauben (also mit Inseln); Dauer des Befehls.
fn schlanke_platte_zeit(n: u8) -> Duration {
    schlanke_platte_zeit_raster(n, 42.0)
}

/// Wie `schlanke_platte_zeit`, aber mit eigenem Raster (x und y gleich).
fn schlanke_platte_zeit_raster(n: u8, raster: f64) -> Duration {
    let mut host = gestartet();
    let start = Instant::now();
    host.run_command("grundplatte", ohne_ziel()).unwrap();
    let d = "grundplatte";
    waehle(&mut host, d, "ausfuehrung", "schlank");
    zahl(&mut host, d, "raster_x", raster);
    zahl(&mut host, d, "raster_y", raster);
    waehle(&mut host, d, "breite", n);
    waehle(&mut host, d, "tiefe", n);
    schalte(&mut host, d, "magnete", true);
    schalte(&mut host, d, "schrauben", true);
    host.press_ok(d).unwrap();
    let dauer = start.elapsed();
    assert_eq!(host.bodies().len(), 1);
    dauer
}

#[test]
#[ignore = "Zeitmessung, nur im Release-Build"]
fn schlanke_platte_mit_inseln() {
    let dauer = schlanke_platte_zeit(ZELLEN_MAX);
    println!(
        "schlanke_platte_mit_inseln {ZELLEN_MAX}x{ZELLEN_MAX}, Magnete und Schrauben: {dauer:?}"
    );
    assert!(dauer < GRENZE_INSELN, "zu langsam: {dauer:?}");
}

/// Größter Behälter bei Raster 100: Die Außenwände sind 600 mm lang, länger als
/// `RUNDUNG_MAX_MM` (252), darum baut er ohne `innen-rundung`.
#[test]
#[ignore = "Zeitmessung, nur im Release-Build"]
fn behaelter_raster_100() {
    let dauer = behaelter_zeit_raster(ZELLEN_MAX, 20, 100.0);
    println!(
        "behaelter_raster_100 {ZELLEN_MAX}x{ZELLEN_MAX}x20 mit allem (inkl. Mulde), Raster 100: {dauer:?}"
    );
    assert!(dauer < GRENZE, "zu langsam: {dauer:?}");
}

#[test]
#[ignore = "Zeitmessung, nur im Release-Build"]
fn behaelter_raster_50_fuenf() {
    let dauer = behaelter_zeit_raster(5, 20, 50.0);
    println!("behaelter_raster_50_fuenf 5x5x20 mit allem (inkl. Mulde), Raster 50: {dauer:?}");
    assert!(dauer < GRENZE, "zu langsam: {dauer:?}");
}

#[test]
#[ignore = "Zeitmessung, nur im Release-Build"]
fn groesste_grundplatte() {
    let dauer = platte_zeit(ZELLEN_MAX);
    println!(
        "groesste_grundplatte {ZELLEN_MAX}x{ZELLEN_MAX} mit Boden und allen Loechern: {dauer:?}"
    );
    assert!(dauer < GRENZE, "zu langsam: {dauer:?}");
}

/// Größte Grundplatte bei Raster 100 (600 × 600 mm) mit Boden und allen Löchern.
#[test]
#[ignore = "Zeitmessung, nur im Release-Build"]
fn grundplatte_raster_100() {
    let dauer = platte_zeit_raster(ZELLEN_MAX, 100.0);
    println!(
        "grundplatte_raster_100 {ZELLEN_MAX}x{ZELLEN_MAX} mit Boden und allen Loechern, Raster 100: {dauer:?}"
    );
    assert!(dauer < GRENZE, "zu langsam: {dauer:?}");
}

/// Schlanke Platte 6 × 6 bei Raster 100 mit Magneten und Schrauben (also mit Inseln).
#[test]
#[ignore = "Zeitmessung, nur im Release-Build"]
fn schlanke_platte_raster_100() {
    let dauer = schlanke_platte_zeit_raster(ZELLEN_MAX, 100.0);
    println!(
        "schlanke_platte_raster_100 {ZELLEN_MAX}x{ZELLEN_MAX}, Magnete und Schrauben, Raster 100: {dauer:?}"
    );
    assert!(dauer < GRENZE_INSELN, "zu langsam: {dauer:?}");
}

/// Keine Prüfung: Dauer über die Größen, als Entscheidungshilfe für die Höchstgrenzen.
#[test]
#[ignore = "Zeitmessung, nur im Release-Build"]
fn tabelle() {
    for n in 4..=ZELLEN_MAX {
        println!("Behaelter {n}x{n}x20: {:?}", behaelter_zeit(n, 20));
    }
    for h in [6, 12, 20] {
        println!("Behaelter 6x6x{h}: {:?}", behaelter_zeit(ZELLEN_MAX, h));
    }
    for n in 4..=ZELLEN_MAX {
        println!("Grundplatte {n}x{n}: {:?}", platte_zeit(n));
    }
}
