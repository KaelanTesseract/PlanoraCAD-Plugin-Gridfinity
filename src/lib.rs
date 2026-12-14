//! Gridfinity-Plug-in: erzeugt Behälter und Grundplatten als je einen zusammengesetzten Körper.
//!
//! Zwei Befehle öffnen je einen Dialog; „OK“ prüft die Werte und fügt den Körper ein. Ein
//! Doppelklick auf den Körper öffnet den Dialog wieder und ersetzt ihn. Die Werte stehen in den
//! `params` des Körpers (`params.rs`). Länge in mm, Winkel in Grad.

pub mod behaelter;
pub mod dialog;
pub mod form;
pub mod grundplatte;
pub mod masse;
pub mod params;
pub mod zuletzt;

use params::{Ausfuehrung, Fehler, Teil};
use planora_plugin::types::Area;
use planora_plugin::types::{
    BodyProps, Command, CommandContext, DialogEvent, FieldValue, HostInfo, Level, Registration,
    RequestResult, Right,
};
use planora_plugin::{Plugin, bodies, data, document, i18n, log, rights, tr, ui};
use zuletzt::Zuletzt;

/// Das Plug-in. Der Zustand hält die Werte des offenen Dialogs, auch die der gerade
/// ausgeblendeten Felder.
#[derive(Default)]
pub struct Gridfinity {
    /// Die aktuellen Werte des offenen Dialogs.
    offen: Option<Teil>,
    /// Der Körper, dessen Bearbeiten-Dialog offen ist (`None` beim Einfügen).
    bearbeiten: Option<u64>,
    /// Die Anfrage nach `model-write`, der Zielkörper und die Werte, die danach ausgeführt werden.
    wartet: Option<(u64, Option<u64>, Teil)>,
    /// Das Dezimalzeichen des Programms (`HostInfo::decimal`, im Deutschen „,“); leer heißt „.“.
    dezimal: String,
}

/// Ein Befehl im Menü „Erstellen“; das Symbol `icons/<id>.png` (mit den Varianten) hat denselben Namen.
fn befehl(id: &str, label_key: &str) -> Command {
    Command {
        id: id.into(),
        label_key: label_key.into(),
        icon: Some(id.into()),
        shortcut: None,
        workspace: None,
        places: vec!["menu.create".into()],
    }
}

/// Der übersetzte Text eines Prüffehlers.
fn fehlertext(f: &Fehler) -> String {
    let args: Vec<(String, String)> = f
        .args
        .iter()
        .map(|(k, v)| ((*k).to_string(), v.clone()))
        .collect();
    i18n::text(f.key, &args)
}

/// Ein Maß in mm für die Bemerkung: auf eine Nachkommastelle gerundet, eine „,0“ fällt weg, das
/// Dezimalzeichen kommt vom Programm (leer heißt „.“). `tr!` gibt Zahlen als Text weiter, darum
/// wird hier schon formatiert: 3 · 7,1 ergibt „21,3“ statt „21.299999999999997“.
pub fn mm(x: f64, dezimal: &str) -> String {
    let text = format!("{x:.1}");
    let text = text.strip_suffix(".0").unwrap_or(&text);
    let text = if text == "-0" { "0" } else { text };
    if dezimal.is_empty() {
        text.to_string()
    } else {
        text.replace('.', dezimal)
    }
}

/// Name und Bemerkung des Körpers; `dezimal` ist das Dezimalzeichen für die Maße in mm.
fn eigenschaften(t: &Teil, dezimal: &str) -> BodyProps {
    let (name, note) = match t {
        Teil::Behaelter(w) => {
            let mut name = tr!("name-behaelter", b = w.breite, t = w.tiefe, h = w.hoehe);
            if w.ausfuehrung == Ausfuehrung::Voll {
                name.push_str(&tr!("name-vollblock"));
            }
            let note = tr!(
                "bemerkung-behaelter",
                b = mm(f64::from(w.breite) * w.raster_x, dezimal),
                t = mm(f64::from(w.tiefe) * w.raster_y, dezimal),
                h = mm(f64::from(w.hoehe) * w.einheit, dezimal)
            );
            (name, note)
        }
        Teil::Platte(w) => (
            tr!("name-grundplatte", b = w.breite, t = w.tiefe),
            tr!(
                "bemerkung-grundplatte",
                b = mm(f64::from(w.breite) * w.raster_x, dezimal),
                t = mm(f64::from(w.tiefe) * w.raster_y, dezimal)
            ),
        ),
    };
    BodyProps {
        name,
        color: None,
        folder: None,
        note: Some(note),
    }
}

/// Ein Befehl, ein Schritt: `begin`, die Änderung in `f`, `commit`. Bei einem Fehler `rollback`:
/// Es bleibt nichts zurück.
fn schritt(label_key: &str, f: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
    let ergebnis = document::begin(label_key, &[])
        .and_then(|()| f())
        .and_then(|()| document::commit());
    if ergebnis.is_err() {
        document::rollback();
    }
    ergebnis
}

/// Die zuletzt benutzten Maße; fehlt die Datei oder ist sie kaputt, gelten die Vorgaben.
fn zuletzt_laden() -> Zuletzt {
    data::read(Area::Data, zuletzt::DATEI)
        .map_or_else(|_| Zuletzt::default(), |b| Zuletzt::lesen(&b))
}

/// Merkt die Maße von `t` für den nächsten Dialog. Ein Fehler wird nur protokolliert.
fn zuletzt_merken(t: &Teil) {
    let neu = match t {
        Teil::Behaelter(w) => Zuletzt::aus_behaelter(w),
        Teil::Platte(w) => zuletzt_laden().mit_platte(w),
    };
    if let Err(e) = data::write(Area::Data, zuletzt::DATEI, &neu.kodieren()) {
        log::write(Level::Warning, &format!("zuletzt nicht gespeichert: {e}"));
    }
}

impl Gridfinity {
    /// Öffnet (oder erneuert) den Dialog zu `t`.
    fn dialog_oeffnen(&self, t: &Teil) -> Result<(), String> {
        let bearbeiten = self.bearbeiten.is_some();
        ui::open_dialog(&match t {
            Teil::Behaelter(w) => dialog::behaelter(w, bearbeiten),
            Teil::Platte(w) => dialog::platte(w, bearbeiten),
        })
    }

    /// Fügt `t` ein (`ziel = None`) oder ersetzt den Körper `ziel`: ein Schritt.
    fn ausfuehren(&mut self, ziel: Option<u64>, t: Teil) -> Result<(), String> {
        if !rights::granted(Right::ModelWrite) {
            // Erst fragen; `on_result` führt nach der Antwort aus.
            let id = rights::request(Right::ModelWrite);
            self.wartet = Some((id, ziel, t));
            return Ok(());
        }
        let anleitung = match &t {
            Teil::Behaelter(w) => behaelter::anleitung(w),
            Teil::Platte(w) => grundplatte::anleitung(w),
        };
        let props = eigenschaften(&t, &self.dezimal);
        let params = t.kodieren();
        let ergebnis = match ziel {
            None => {
                let label = match t {
                    Teil::Behaelter(_) => "schritt-behaelter",
                    Teil::Platte(_) => "schritt-grundplatte",
                };
                schritt(label, || {
                    bodies::insert_compound(&anleitung, &props, &params).map(|_| ())
                })
            }
            // Leerer Text: Das Programm nennt den Schritt „<Name> bearbeiten“.
            Some(id) => schritt("", || {
                bodies::replace_compound(id, &anleitung, &props, &params)
            }),
        };
        match ergebnis {
            Err(e) if e.starts_with("cancelled:") => {
                // Die Frist des Programms ist abgelaufen: Dialog mit denselben Werten wieder auf.
                ui::message(Level::Error, &tr!("fehler-zu-gross"));
                self.bearbeiten = ziel;
                self.offen = Some(t);
                self.dialog_oeffnen(&t)
            }
            anderes => anderes,
        }
    }

    /// „OK“ im Dialog: prüfen, dann ausführen. Bei ungültigen Werten geht der Dialog mit den
    /// Eingaben wieder auf und die Meldung nennt den Grund.
    fn ok(&mut self, values: &[(String, FieldValue)], art: &Teil) -> Result<(), String> {
        let t = uebernehmen(art, values);
        let fehler = match &t {
            Teil::Behaelter(w) => w.pruefen(),
            Teil::Platte(w) => w.pruefen(),
        };
        if let Some(f) = fehler {
            ui::message(Level::Error, &fehlertext(&f));
            self.offen = Some(t);
            return self.dialog_oeffnen(&t);
        }
        self.offen = None;
        zuletzt_merken(&t);
        let ziel = self.bearbeiten.take();
        self.ausfuehren(ziel, t)
    }
}

/// `t` mit den Werten aus `values`.
fn uebernehmen(t: &Teil, values: &[(String, FieldValue)]) -> Teil {
    match t {
        Teil::Behaelter(w) => Teil::Behaelter(dialog::behaelter_aus(values, w)),
        Teil::Platte(w) => Teil::Platte(dialog::platte_aus(values, w)),
    }
}

impl Plugin for Gridfinity {
    fn init(&mut self, info: HostInfo) -> Result<Registration, String> {
        self.dezimal = info.decimal;
        Ok(Registration {
            commands: vec![
                befehl("behaelter", "befehl-behaelter"),
                befehl("grundplatte", "befehl-grundplatte"),
            ],
            workspaces: Vec::new(),
            settings: None,
        })
    }

    fn run_command_in(&mut self, id: String, _ctx: CommandContext) -> Result<(), String> {
        let t = match id.as_str() {
            "behaelter" => Teil::Behaelter(zuletzt_laden().behaelter()),
            "grundplatte" => Teil::Platte(zuletzt_laden().platte()),
            _ => return Err(format!("unknown command: {id}")),
        };
        self.bearbeiten = None;
        self.offen = Some(t);
        self.dialog_oeffnen(&t)
    }

    fn handle_dialog(&mut self, id: String, event: DialogEvent) -> Result<(), String> {
        if id != dialog::DIALOG_BEHAELTER && id != dialog::DIALOG_PLATTE {
            return Ok(());
        }
        let Some(aktuell) = self.offen else {
            return Ok(());
        };
        match event {
            DialogEvent::Changed((feld, wert)) => {
                let neu = uebernehmen(&aktuell, &[(feld.clone(), wert)]);
                self.offen = Some(neu);
                // Ausführung und Magnetschalter bestimmen, welche Felder da sind: Dialog neu aufbauen.
                if feld == "ausfuehrung" || feld == "magnete" {
                    return self.dialog_oeffnen(&neu);
                }
                Ok(())
            }
            DialogEvent::Ok(values) => self.ok(&values, &aktuell),
            DialogEvent::Cancel => {
                // Abbrechen: nichts geändert.
                self.offen = None;
                self.bearbeiten = None;
                Ok(())
            }
        }
    }

    fn on_result(&mut self, id: u64, result: RequestResult) {
        let Some((_, ziel, t)) = self.wartet.take_if(|(r, _, _)| *r == id) else {
            return;
        };
        let ergebnis = if matches!(result, RequestResult::Granted) {
            self.ausfuehren(ziel, t)
        } else {
            Err(tr!("recht-schreiben"))
        };
        if let Err(e) = ergebnis {
            ui::message(Level::Error, &e);
        }
    }

    fn on_edit_body(&mut self, body: u64, params: Vec<u8>) -> Result<(), String> {
        let Some(t) = Teil::lesen(&params) else {
            return Err(tr!("fehler-parameter"));
        };
        self.bearbeiten = Some(body);
        self.offen = Some(t);
        self.dialog_oeffnen(&t)
    }
}

planora_plugin::export!(Gridfinity);

#[cfg(test)]
mod tests {
    use super::mm;

    #[test]
    fn mm_hoechstens_eine_nachkommastelle_ohne_null() {
        // 3 · 7,1 ist in f64 21,299999999999997.
        assert_eq!(mm(3.0 * 7.1, ","), "21,3");
        assert_eq!(mm(3.0 * 7.1, "."), "21.3");
        assert_eq!(mm(3.0 * 7.1, ""), "21.3");
        assert_eq!(mm(42.0, ","), "42");
        assert_eq!(mm(6.0 * 42.0, "."), "252");
        // 3 · 41,1 ist 123,30000000000001; 2 · 30,04 wird auf 60,1 gerundet, 41,96 auf 42.
        assert_eq!(mm(3.0 * 41.1, ","), "123,3");
        assert_eq!(mm(2.0 * 30.04, ","), "60,1");
        assert_eq!(mm(41.96, ","), "42");
    }
}
