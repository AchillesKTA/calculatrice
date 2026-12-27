wit_bindgen::generate!({
    path: "wit",
    world: "panel-plugin",
});

use crate::craft::plugin::types::{Datum, FieldFailure, PluginError, Value as Cell};
use crate::craft::plugin::ui::{
    self, ButtonSpec, Declarations, DockZone, Field, FieldKind, FormSpec, Layout, Node, PanelSpec,
    Tab, Widget,
};
use crate::craft::plugin::{commands, user_storage};
use crate::exports::craft::plugin::entry::Guest;
use crate::exports::craft::plugin::ui_provider::Guest as UiGuest;
use serde_json::Value;

const MM_PER_INCH: f64 = 25.4;
const PANEL: &str = "calculatrice";

struct Plugin;

export!(Plugin);

impl Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        let params = parse_params(&params);
        match entry.as_str() {
            "ouvrir" => show(),
            "saisir" => type_expression(&params),
            "convertir" => convert(&params),
            "formule" => formula(&params),
            "epingler" => pin_panel(),
            other => press(other),
        }
    }
}

impl UiGuest for Plugin {
    fn describe() -> Declarations {
        Declarations {
            ui_version: 1,
            panels: vec![PanelSpec {
                id: PANEL.to_string(),
                title: "\u{200b}".to_string(),
                zones: vec![DockZone::Right, DockZone::Bottom, DockZone::Left],
                layout: Layout {
                    root: 15,
                    nodes: vec![
                        node(Widget::Tabs(vec![
                            Tab {
                                label: "Calcul".to_string(),
                                child: 1,
                            },
                            Tab {
                                label: "Formulaire".to_string(),
                                child: 11,
                            },
                        ])),
                        node(Widget::Group(vec![2, 3, 4, 5, 6, 7, 8, 9, 10])),
                        node(Widget::Text(
                            "Tape dans Calcul, ou clique les touches. Angles en degrés.".to_string(),
                        )),
                        node(Widget::Form(FormSpec {
                            bind: "/calc".to_string(),
                            fields: vec![
                                text_field("expression", "Calcul", Some("saisir")),
                                text_field("resultat", "Au centième", None),
                            ],
                        })),
                        node(Widget::Toolbar(row(&[
                            ("7", "t7"),
                            ("8", "t8"),
                            ("9", "t9"),
                            ("÷", "tdiv"),
                        ]))),
                        node(Widget::Toolbar(row(&[
                            ("4", "t4"),
                            ("5", "t5"),
                            ("6", "t6"),
                            ("×", "tmul"),
                        ]))),
                        node(Widget::Toolbar(row(&[
                            ("1", "t1"),
                            ("2", "t2"),
                            ("3", "t3"),
                            ("−", "tminus"),
                        ]))),
                        node(Widget::Toolbar(row(&[
                            ("0", "t0"),
                            (",", "tcomma"),
                            ("+", "tplus"),
                            ("=", "tequal"),
                        ]))),
                        node(Widget::Toolbar(row(&[
                            ("(", "tlpar"),
                            (")", "trpar"),
                            ("^", "tpow"),
                            ("⌫", "tback"),
                            ("C", "tclear"),
                        ]))),
                        node(Widget::Toolbar(row(&[
                            ("sin", "tsin"),
                            ("cos", "tcos"),
                            ("tan", "ttan"),
                            ("√", "tsqrt"),
                            ("π", "tpi"),
                        ]))),
                        node(Widget::Form(FormSpec {
                            bind: "/unites".to_string(),
                            fields: vec![
                                text_field("valeur", "Valeur", Some("convertir")),
                                choice_field("depuis", "Depuis", &unit_names()),
                                choice_field("vers", "Vers", &unit_names()),
                                text_field("resultat", "Converti", None),
                            ],
                        })),
                        node(Widget::Group(vec![12, 13])),
                        node(Widget::Text(
                            "L'écriture choisie s'affiche au-dessus de la liste.".to_string(),
                        )),
                        node(Widget::Form(FormSpec {
                            bind: "/formules".to_string(),
                            fields: vec![
                                text_field("ecriture", "Écriture", None),
                                choice_field("formule", "Formule", &formula_names()),
                                text_field("premiere", "a", Some("formule")),
                                text_field("deuxieme", "b", Some("formule")),
                                text_field("detail", "Lecture", None),
                                text_field("resultat", "Résultat", None),
                            ],
                        })),
                        node(Widget::Toolbar(row(&[("Épingler", "epingler")]))),
                        node(Widget::Group(vec![14, 0])),
                    ],
                },
            }],
            workspaces: vec![],
        }
    }

    fn on_event(
        _event: crate::craft::plugin::ui::UiEvent,
    ) -> Result<(), PluginError> {
        Ok(())
    }

    fn on_enter(_workspace: String) -> Result<(), PluginError> {
        Ok(())
    }

    fn on_exit(_workspace: String) -> Result<(), PluginError> {
        Ok(())
    }
}

fn node(widget: Widget) -> Node {
    Node { widget }
}

fn text_field(key: &str, label: &str, on_change: Option<&str>) -> Field {
    Field {
        key: key.to_string(),
        label: label.to_string(),
        kind: FieldKind::Text,
        choices: vec![],
        on_change: on_change.map(str::to_string),
    }
}

fn choice_field(key: &str, label: &str, choices: &[String]) -> Field {
    Field {
        key: key.to_string(),
        label: label.to_string(),
        kind: FieldKind::Choice,
        choices: choices.to_vec(),
        on_change: Some(if key == "formule" || key == "premiere" || key == "deuxieme" {
            "formule"
        } else {
            "convertir"
        }
        .to_string()),
    }
}

fn unit_names() -> Vec<String> {
    ["millimètres", "centimètres", "mètres", "inch", "foot"]
        .into_iter()
        .map(str::to_string)
        .collect()
}

fn formula_names() -> Vec<String> {
    [
        "a² + b² = c²",
        "a = √(c² − b²)",
        "b = √(c² − a²)",
        "sin θ = opposé / hypoténuse",
        "cos θ = adjacent / hypoténuse",
        "tan θ = opposé / adjacent",
        "θ = arcsin(opposé / hypoténuse)",
        "θ = arccos(adjacent / hypoténuse)",
        "θ = arctan(opposé / adjacent)",
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}

fn row(items: &[(&str, &str)]) -> Vec<ButtonSpec> {
    items
        .iter()
        .map(|(label, entry)| ButtonSpec {
            label: (*label).to_string(),
            icon: None,
            entry: (*entry).to_string(),
        })
        .collect()
}

fn show() -> Result<String, PluginError> {
    ui::show_panel(PANEL, true)?;
    if canonical_unit(&load("u_from")?).is_none() {
        remember("u_from", "millimètres")?;
    }
    if canonical_unit(&load("u_to")?).is_none() {
        remember("u_to", "inch")?;
    }
    if load("f_name")?.is_empty() {
        remember("f_name", "a² + b² = c²")?;
    }
    paint_expression(&load("expr")?)?;
    paint_units()?;
    paint_formula()?;
    Ok(done("Pascaline ouverte."))
}

fn type_expression(params: &Value) -> Result<String, PluginError> {
    let Some(text) = event_text(params) else {
        return Ok(done(""));
    };
    remember("expr", &text)?;
    paint_expression(&text)?;
    Ok(done(&answer(&text).sentence))
}

fn press(entry: &str) -> Result<String, PluginError> {
    let Some(token) = token_of(entry) else {
        return Err(invalid("", "Entrée inconnue."));
    };
    let mut expression = load("expr")?;
    match token {
        "" => expression.clear(),
        "\u{8}" => {
            expression.pop();
        }
        "=" => {}
        other => expression.push_str(other),
    }
    remember("expr", &expression)?;
    paint_expression(&expression)?;
    Ok(done(&answer(&expression).sentence))
}

fn token_of(entry: &str) -> Option<&'static str> {
    Some(match entry {
        "t0" => "0",
        "t1" => "1",
        "t2" => "2",
        "t3" => "3",
        "t4" => "4",
        "t5" => "5",
        "t6" => "6",
        "t7" => "7",
        "t8" => "8",
        "t9" => "9",
        "tcomma" => ",",
        "tplus" => "+",
        "tminus" => "-",
        "tmul" => "*",
        "tdiv" => "/",
        "tpow" => "^",
        "tlpar" => "(",
        "trpar" => ")",
        "tsin" => "sin(",
        "tcos" => "cos(",
        "ttan" => "tan(",
        "tsqrt" => "sqrt(",
        "tpi" => "pi",
        "tback" => "\u{8}",
        "tclear" => "",
        "tequal" => "=",
        _ => return None,
    })
}

fn convert(params: &Value) -> Result<String, PluginError> {
    let path = params.get("path").and_then(Value::as_str).unwrap_or("");
    if let Some(text) = event_text(params) {
        if path.ends_with("/valeur") {
            remember("u_val", &text)?;
        } else if path.ends_with("/depuis") {
            remember("u_from", &text)?;
        } else if path.ends_with("/vers") {
            remember("u_to", &text)?;
        }
    }
    let sentence = paint_units()?;
    Ok(done(&sentence))
}

fn paint_expression(expression: &str) -> Result<(), PluginError> {
    let answer = answer(expression);
    ui::set_data(
        PANEL,
        &[
            text_cell("/calc/expression", expression),
            text_cell("/calc/resultat", &answer.sentence),
        ],
    )?;
    Ok(())
}

fn formula(params: &Value) -> Result<String, PluginError> {
    let path = params.get("path").and_then(Value::as_str).unwrap_or("");
    if let Some(text) = event_text(params) {
        if path.ends_with("/formule") {
            remember("f_name", &text)?;
        } else if path.ends_with("/premiere") {
            remember("f_a", &text)?;
        } else if path.ends_with("/deuxieme") {
            remember("f_b", &text)?;
        }
    }
    let sentence = paint_formula()?;
    Ok(done(&sentence))
}

fn paint_formula() -> Result<String, PluginError> {
    let stored = load_or("f_name", "a² + b² = c²")?;
    let name = if formula_math(&stored).is_empty() {
        "a² + b² = c²".to_string()
    } else {
        stored
    };
    let first = load("f_a")?;
    let second = load("f_b")?;
    let outcome = formula_outcome(&name, &first, &second);
    ui::set_data(
        PANEL,
        &[
            text_cell("/formules/ecriture", &outcome.math),
            text_cell("/formules/formule", &name),
            text_cell("/formules/premiere", &first),
            text_cell("/formules/deuxieme", &second),
            text_cell("/formules/detail", &outcome.detail),
            text_cell("/formules/resultat", &outcome.result),
        ],
    )?;
    Ok(outcome.result)
}

fn paint_units() -> Result<String, PluginError> {
    let value = load("u_val")?;
    let from_raw = load_or("u_from", "millimètres")?;
    let to_raw = load_or("u_to", "inch")?;
    let from = canonical_unit(&from_raw).unwrap_or("millimètres");
    let to = canonical_unit(&to_raw).unwrap_or("inch");
    let sentence = converted(&value, from, to);
    ui::set_data(
        PANEL,
        &[
            text_cell("/unites/valeur", &value),
            text_cell("/unites/depuis", &from),
            text_cell("/unites/vers", &to),
            text_cell("/unites/resultat", &sentence),
        ],
    )?;
    Ok(sentence)
}

fn converted(value: &str, from: &str, to: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let Some(number) = parse_plain(trimmed) else {
        return "Nombre illisible.".to_string();
    };
    let Some(to_name) = canonical_unit(to) else {
        return "Unité inconnue.".to_string();
    };
    let Some(mm) = length_to_mm(from, number) else {
        return "Unité inconnue.".to_string();
    };
    let Some(out) = length_from_mm(to_name, mm) else {
        return "Unité inconnue.".to_string();
    };
    format!("{} {to_name}", hundredth_text(out))
}

fn parse_plain(text: &str) -> Option<f64> {
    let number: String = text.chars().map(|c| if c == ',' { '.' } else { c }).collect();
    let value = number.parse::<f64>().ok()?;
    value.is_finite().then_some(value)
}

fn canonical_unit(unit: &str) -> Option<&'static str> {
    Some(match unit.trim() {
        "mm" | "millimètre" | "millimètres" | "millimetre" | "millimetres" => "millimètres",
        "cm" | "centimètre" | "centimètres" | "centimetre" | "centimetres" => "centimètres",
        "m" | "mètre" | "mètres" | "metre" | "metres" => "mètres",
        "po" | "in" | "inch" | "inches" | "pouce" | "pouces" => "inch",
        "pied" | "pieds" | "ft" | "foot" | "feet" => "foot",
        _ => return None,
    })
}

fn length_to_mm(unit: &str, value: f64) -> Option<f64> {
    Some(match canonical_unit(unit)? {
        "millimètres" => value,
        "centimètres" => value * 10.0,
        "mètres" => value * 1000.0,
        "inch" => value * MM_PER_INCH,
        "foot" => value * 304.8,
        _ => return None,
    })
}

fn length_from_mm(unit: &str, mm: f64) -> Option<f64> {
    Some(match canonical_unit(unit)? {
        "millimètres" => mm,
        "centimètres" => mm / 10.0,
        "mètres" => mm / 1000.0,
        "inch" => mm / MM_PER_INCH,
        "foot" => mm / 304.8,
        _ => return None,
    })
}

struct FormulaOutcome {
    math: String,
    result: String,
    detail: String,
}

fn formula_math(name: &str) -> &'static str {
    match name {
        "a² + b² = c²" => "a² + b² = c²    →    c = √(a² + b²)",
        "a = √(c² − b²)" => "a = √(c² − b²)",
        "b = √(c² − a²)" => "b = √(c² − a²)",
        "sin θ = opposé / hypoténuse" => "sin θ = opposé / hypoténuse    →    opposé = hypoténuse × sin θ",
        "cos θ = adjacent / hypoténuse" => "cos θ = adjacent / hypoténuse    →    adjacent = hypoténuse × cos θ",
        "tan θ = opposé / adjacent" => "tan θ = opposé / adjacent    →    opposé = adjacent × tan θ",
        "θ = arcsin(opposé / hypoténuse)" => "θ = arcsin(opposé / hypoténuse)",
        "θ = arccos(adjacent / hypoténuse)" => "θ = arccos(adjacent / hypoténuse)",
        "θ = arctan(opposé / adjacent)" => "θ = arctan(opposé / adjacent)",
        _ => "",
    }
}

fn formula_view(name: &str, detail: &str, result: String) -> FormulaOutcome {
    FormulaOutcome {
        math: formula_math(name).to_string(),
        detail: detail.to_string(),
        result,
    }
}

fn formula_outcome(name: &str, first: &str, second: &str) -> FormulaOutcome {
    let detail = match name {
        "a² + b² = c²" => "a et b sont les deux côtés. Le résultat est c.",
        "a = √(c² − b²)" => "a reçoit c. b reçoit l'autre côté. Le résultat est le côté a.",
        "b = √(c² − a²)" => "a reçoit c. b reçoit l'autre côté. Le résultat est le côté b.",
        "sin θ = opposé / hypoténuse" => "a = hypoténuse. b = angle θ, en degrés. Le résultat est l'opposé.",
        "cos θ = adjacent / hypoténuse" => "a = hypoténuse. b = angle θ, en degrés. Le résultat est l'adjacent.",
        "tan θ = opposé / adjacent" => "a = adjacent. b = angle θ, en degrés. Le résultat est l'opposé.",
        "θ = arcsin(opposé / hypoténuse)" => "a = opposé. b = hypoténuse. Le résultat est l'angle θ, en degrés.",
        "θ = arccos(adjacent / hypoténuse)" => "a = adjacent. b = hypoténuse. Le résultat est l'angle θ, en degrés.",
        "θ = arctan(opposé / adjacent)" => "a = opposé. b = adjacent. Le résultat est l'angle θ, en degrés.",
        _ => "Choisis une écriture dans la liste.",
    };
    let Some(a) = parse_plain(first.trim()) else {
        return formula_view(name, detail, String::new());
    };
    let Some(b) = parse_plain(second.trim()) else {
        return formula_view(name, detail, String::new());
    };
    let value = match name {
        "a² + b² = c²" => (a * a + b * b).sqrt(),
        "a = √(c² − b²)" | "b = √(c² − a²)" => {
            let inside = a * a - b * b;
            if inside < 0.0 {
                return formula_view(name, detail, "Le côté c doit être le plus long.".to_string());
            }
            inside.sqrt()
        }
        "sin θ = opposé / hypoténuse" => a * b.to_radians().sin(),
        "cos θ = adjacent / hypoténuse" => a * b.to_radians().cos(),
        "tan θ = opposé / adjacent" => {
            let cos = b.to_radians().cos();
            if cos.abs() < 1e-12 {
                return formula_view(name, detail, "tan n'existe pas à 90 degrés, ni à 270.".to_string());
            }
            a * b.to_radians().tan()
        }
        "θ = arcsin(opposé / hypoténuse)" => {
            if b.abs() < 1e-12 {
                return formula_view(name, detail, "L'hypoténuse ne peut pas être nulle.".to_string());
            }
            let ratio = a / b;
            if !(-1.0..=1.0).contains(&ratio) {
                return formula_view(name, detail, "L'opposé ne peut pas dépasser l'hypoténuse.".to_string());
            }
            ratio.asin().to_degrees()
        }
        "θ = arccos(adjacent / hypoténuse)" => {
            if b.abs() < 1e-12 {
                return formula_view(name, detail, "L'hypoténuse ne peut pas être nulle.".to_string());
            }
            let ratio = a / b;
            if !(-1.0..=1.0).contains(&ratio) {
                return formula_view(name, detail, "L'adjacent ne peut pas dépasser l'hypoténuse.".to_string());
            }
            ratio.acos().to_degrees()
        }
        "θ = arctan(opposé / adjacent)" => {
            if b.abs() < 1e-12 {
                return formula_view(name, detail, "L'adjacent ne peut pas être nul.".to_string());
            }
            (a / b).atan().to_degrees()
        }
        _ => return formula_view(name, detail, "Formule inconnue.".to_string()),
    };
    formula_view(
        name,
        detail,
        if value.is_finite() {
            hundredth_text(value)
        } else {
            "Ce calcul ne donne pas un nombre.".to_string()
        },
    )
}

fn pin_panel() -> Result<String, PluginError> {
    let list = panel_layout()?;
    let id = instance_id();
    let target = serde_json::json!({"type": "instance", "id": id});
    if is_floating(&list, &id) {
        let destination = if let Some(anchor) = docked_section(&list, &id) {
            serde_json::json!({
                "type": "relative",
                "section": anchor,
                "placement": "after_column",
                "new_section": "calculatrice-epingle",
                "new_column": "calculatrice-colonne",
                "size": {"width": 460, "height": 760}
            })
        } else {
            serde_json::json!({
                "type": "new_section",
                "section": "calculatrice-epingle",
                "index": 0,
                "location": {"type": "dock", "zone": "right"},
                "size": {"width": 460, "height": 760}
            })
        };
        if let Err(error) = commands::run(
            "panel.move",
            &serde_json::json!({
                "activate": true,
                "target": target,
                "destination": destination
            })
            .to_string(),
        ) {
            return Ok(done(&explain(error)));
        }
    }
    let mut wide = serde_json::json!({"target": {"type": "instance", "id": id}});
    wide["size"] = serde_json::json!({"width": 460, "height": 760});
    wide["thickness_only"] = serde_json::json!(true);
    if let Err(error) = commands::run("panel.resize", &wide.to_string()) {
        return Ok(done(&explain(error)));
    }
    let mut tall = serde_json::json!({"target": {"type": "instance", "id": id}});
    tall["size"] = serde_json::json!({"width": 460, "height": 760});
    if let Err(error) = commands::run("panel.resize", &tall.to_string()) {
        return Ok(done(&explain(error)));
    }
    Ok(done("Pascaline épinglée. Tu peux encore tirer le bord."))
}

fn panel_layout() -> Result<Value, PluginError> {
    let raw = commands::run("panel.list", "{}")?;
    Ok(serde_json::from_str(&raw).unwrap_or(Value::Null))
}

fn is_floating(list: &Value, id: &str) -> bool {
    let Some(instances) = list.pointer("/layout/instances").and_then(Value::as_array) else {
        return true;
    };
    instances.iter().any(|instance| {
        instance.get("id").and_then(Value::as_str) == Some(id)
            && instance.pointer("/memory/location/type").and_then(Value::as_str) != Some("dock")
    })
}

fn docked_section(list: &Value, own_id: &str) -> Option<String> {
    let sections = list.pointer("/layout/sections")?.as_array()?;
    sections.iter().find_map(|section| {
        let docked = section.pointer("/location/type").and_then(Value::as_str) == Some("dock");
        let tabs = section.get("tabs").and_then(Value::as_array)?;
        let ours = tabs.iter().any(|tab| tab.as_str() == Some(own_id));
        if docked && !ours {
            section.get("id").and_then(Value::as_str).map(str::to_string)
        } else {
            None
        }
    })
}

fn instance_id() -> String {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    hash.update(b"calculatrice");
    hash.update([0]);
    hash.update(PANEL.as_bytes());
    hash.update([0]);
    // Same order as the panel zones: right, bottom, left.
    hash.update([1, 2, 0]);
    let mut name = String::from("plugin.");
    let mut buffer = 0_u32;
    let mut bits = 0_u32;
    let letter = |value: u8| char::from(if value < 26 { b'a' + value } else { b'2' + value - 26 });
    for byte in hash.finalize() {
        buffer = (buffer << 8) | u32::from(byte);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            name.push(letter(((buffer >> bits) & 31) as u8));
        }
    }
    if bits > 0 {
        name.push(letter(((buffer << (5 - bits)) & 31) as u8));
    }
    name
}

fn explain(error: PluginError) -> String {
    match error {
        PluginError::CommandFailed(failure) => failure.reason,
        PluginError::PermissionDenied(text)
        | PluginError::LimitExceeded(text)
        | PluginError::Trap(text)
        | PluginError::Unsupported(text) => text,
        PluginError::InvalidInput(failure) | PluginError::InvalidManifest(failure) => failure.reason,
        PluginError::Cancelled => "Annulé.".to_string(),
    }
}

fn text_cell(path: &str, text: &str) -> Datum {
    Datum {
        path: path.to_string(),
        value: Cell::Text(text.to_string()),
    }
}

fn load(key: &str) -> Result<String, PluginError> {
    match user_storage::get(key)? {
        Some(stored) => Ok(serde_json::from_str(&stored).unwrap_or_default()),
        None => Ok(String::new()),
    }
}

fn load_or(key: &str, default: &str) -> Result<String, PluginError> {
    let value = load(key)?;
    if value.is_empty() {
        Ok(default.to_string())
    } else {
        Ok(value)
    }
}

fn remember(key: &str, value: &str) -> Result<(), PluginError> {
    user_storage::set(key, &serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_string()))?;
    Ok(())
}

fn parse_params(params: &str) -> Value {
    let mut value: Value = serde_json::from_str(params).unwrap_or(Value::Null);
    for _ in 0..2 {
        if let Some(text) = value.as_str() {
            value = serde_json::from_str(text).unwrap_or(Value::Null);
        }
    }
    value
}

fn event_text(params: &Value) -> Option<String> {
    let value = params.get("value").unwrap_or(params);
    if let Some(text) = value.as_str() {
        return Some(text.to_string());
    }
    for key in ["text", "Text"] {
        if let Some(text) = value.get(key).and_then(Value::as_str) {
            return Some(text.to_string());
        }
    }
    None
}

fn done(message: &str) -> String {
    serde_json::json!({ "message": message }).to_string()
}

struct Answer {
    sentence: String,
}

fn answer(expression: &str) -> Answer {
    let trimmed = expression.trim();
    if trimmed.is_empty() {
        return Answer {
            sentence: String::new(),
        };
    }
    match evaluate(trimmed) {
        Ok(result) => Answer {
            sentence: result.sentence,
        },
        Err(reason) => Answer {
            sentence: if reason == "Signe inattendu."
                || reason == "Parenthèse fermante manquante."
            {
                String::new()
            } else {
                reason
            },
        },
    }
}

struct Outcome {
    sentence: String,
    hint: String,
}

fn evaluate(input: &str) -> Result<Outcome, String> {
    let mut parser = Parser {
        chars: input.chars().collect(),
        index: 0,
        saw_unit: false,
        saw_bare: false,
        in_function: 0,
    };
    let value = parser.parse_expression()?;
    parser.skip();
    if parser.index != parser.chars.len() {
        return Err("Il reste un signe en trop à la fin.".to_string());
    }
    if parser.saw_unit && parser.saw_bare {
        return Err("Avec mm ou po, chaque nombre doit avoir son unité.".to_string());
    }
    if !value.is_finite() {
        return Err("Ce calcul ne donne pas un nombre.".to_string());
    }
    Ok(if parser.saw_unit {
        length_outcome(value)
    } else {
        number_outcome(value)
    })
}

fn length_outcome(mm: f64) -> Outcome {
    let inches = mm / MM_PER_INCH;
    Outcome {
        sentence: format!("{} mm = {} po", hundredth_text(mm), hundredth_text(inches)),
        hint: format!(
            "Calcul : {} mm. À recopier, au centième : {} mm.",
            full_text(mm),
            hundredth_text(mm)
        ),
    }
}

fn number_outcome(value: f64) -> Outcome {
    Outcome {
        sentence: hundredth_text(value),
        hint: format!(
            "Calcul : {}. À recopier, au centième : {}. Angles en degrés.",
            full_text(value),
            hundredth_text(value)
        ),
    }
}

fn hundredth_text(value: f64) -> String {
    format_comma((value * 100.0).round() / 100.0, 2)
}

fn full_text(value: f64) -> String {
    let mut text = format!("{value:.8}");
    while text.contains('.') && text.ends_with('0') {
        text.pop();
    }
    if text.ends_with('.') {
        text.pop();
    }
    text.replace('.', ",")
}

fn format_comma(value: f64, decimals: usize) -> String {
    format!("{value:.prec$}", prec = decimals).replace('.', ",")
}

struct Parser {
    chars: Vec<char>,
    index: usize,
    saw_unit: bool,
    saw_bare: bool,
    in_function: u32,
}

impl Parser {
    fn parse_expression(&mut self) -> Result<f64, String> {
        let mut value = self.parse_term()?;
        loop {
            self.skip();
            if self.eat('+') {
                value += self.parse_term()?;
            } else if self.eat('-') {
                value -= self.parse_term()?;
            } else {
                break;
            }
        }
        Ok(value)
    }

    fn parse_term(&mut self) -> Result<f64, String> {
        let mut value = self.parse_power()?;
        loop {
            self.skip();
            if self.eat('*') || self.eat('×') {
                value *= self.parse_power()?;
            } else if self.eat('/') || self.eat('÷') {
                let right = self.parse_power()?;
                if right == 0.0 {
                    return Err("Division par zéro.".to_string());
                }
                value /= right;
            } else {
                break;
            }
        }
        Ok(value)
    }

    fn parse_power(&mut self) -> Result<f64, String> {
        self.skip();
        if self.eat('+') {
            return self.parse_power();
        }
        if self.eat('-') {
            return Ok(-self.parse_power()?);
        }
        let base = self.parse_primary()?;
        self.skip();
        if self.eat('^') || self.eat_star_star() {
            let exponent = self.parse_power()?;
            let value = base.powf(exponent);
            if !value.is_finite() {
                return Err("Cette puissance ne donne pas un nombre.".to_string());
            }
            return Ok(value);
        }
        Ok(base)
    }

    fn parse_primary(&mut self) -> Result<f64, String> {
        self.skip();
        if self.eat('(') {
            let value = self.parse_expression()?;
            self.skip();
            if !self.eat(')') {
                return Err("Parenthèse fermante manquante.".to_string());
            }
            return Ok(value);
        }
        if self.peek().is_some_and(|c| c.is_ascii_digit() || c == '.' || c == ',') {
            return self.parse_number();
        }
        let name = self.parse_name()?;
        self.skip();
        if name == "pi" {
            return Ok(std::f64::consts::PI);
        }
        if !self.eat('(') {
            return Err(format!("Fonction inconnue : {name}."));
        }
        self.in_function += 1;
        let argument = self.parse_expression()?;
        self.in_function -= 1;
        self.skip();
        if !self.eat(')') {
            return Err("Parenthèse fermante manquante.".to_string());
        }
        apply(&name, argument)
    }

    fn parse_number(&mut self) -> Result<f64, String> {
        let start = self.index;
        let mut saw_separator = false;
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() {
                self.index += 1;
            } else if (c == '.' || c == ',') && !saw_separator {
                saw_separator = true;
                self.index += 1;
            } else {
                break;
            }
        }
        let text: String = self.chars[start..self.index]
            .iter()
            .map(|c| if *c == ',' { '.' } else { *c })
            .collect();
        let value = text
            .parse::<f64>()
            .map_err(|_| "Nombre illisible.".to_string())?;
        if !value.is_finite() {
            return Err("Nombre illisible.".to_string());
        }
        self.skip();
        if self.eat('"') {
            if self.in_function > 0 {
                return Err("Pas d'unité dans une fonction. sin(30) veut dire 30 degrés.".to_string());
            }
            self.saw_unit = true;
            return Ok(value * MM_PER_INCH);
        }
        let mark = self.index;
        if let Ok(unit) = self.parse_name() {
            match unit.as_str() {
                "mm" | "millimetre" | "millimetres" => {
                    if self.in_function > 0 {
                        return Err("Pas d'unité dans une fonction. sin(30) veut dire 30 degrés.".to_string());
                    }
                    self.saw_unit = true;
                    return Ok(value);
                }
                "po" | "in" | "pouce" | "pouces" => {
                    if self.in_function > 0 {
                        return Err("Pas d'unité dans une fonction. sin(30) veut dire 30 degrés.".to_string());
                    }
                    self.saw_unit = true;
                    return Ok(value * MM_PER_INCH);
                }
                _ => self.index = mark,
            }
        }
        if self.in_function == 0 {
            self.saw_bare = true;
        }
        Ok(value)
    }

    fn parse_name(&mut self) -> Result<String, String> {
        self.skip();
        if self.peek() == Some('π') {
            self.index += 1;
            return Ok("pi".to_string());
        }
        let start = self.index;
        while self.peek().is_some_and(|c| c.is_ascii_alphabetic()) {
            self.index += 1;
        }
        if start == self.index {
            return Err("Signe inattendu.".to_string());
        }
        Ok(self.chars[start..self.index]
            .iter()
            .collect::<String>()
            .to_ascii_lowercase())
    }

    fn eat_star_star(&mut self) -> bool {
        if self.peek() == Some('*') && self.chars.get(self.index + 1) == Some(&'*') {
            self.index += 2;
            true
        } else {
            false
        }
    }

    fn eat(&mut self, expected: char) -> bool {
        if self.peek() == Some(expected) {
            self.index += 1;
            true
        } else {
            false
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.index).copied()
    }

    fn skip(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.index += 1;
        }
    }
}

fn apply(name: &str, degrees_or_value: f64) -> Result<f64, String> {
    let radians = degrees_or_value.to_radians();
    let value = match name {
        "sin" => radians.sin(),
        "cos" => radians.cos(),
        "tan" => {
            let cos = radians.cos();
            if cos.abs() < 1e-12 {
                return Err("tan n'existe pas à 90 degrés, ni à 270.".to_string());
            }
            radians.tan()
        }
        "asin" => {
            if !(-1.0..=1.0).contains(&degrees_or_value) {
                return Err("asin demande un nombre entre -1 et 1.".to_string());
            }
            degrees_or_value.asin().to_degrees()
        }
        "acos" => {
            if !(-1.0..=1.0).contains(&degrees_or_value) {
                return Err("acos demande un nombre entre -1 et 1.".to_string());
            }
            degrees_or_value.acos().to_degrees()
        }
        "atan" => degrees_or_value.atan().to_degrees(),
        "sqrt" => {
            if degrees_or_value < 0.0 {
                return Err("sqrt refuse un nombre négatif.".to_string());
            }
            degrees_or_value.sqrt()
        }
        "abs" => degrees_or_value.abs(),
        "ln" => {
            if degrees_or_value <= 0.0 {
                return Err("ln demande un nombre plus grand que zéro.".to_string());
            }
            degrees_or_value.ln()
        }
        "log" => {
            if degrees_or_value <= 0.0 {
                return Err("log demande un nombre plus grand que zéro.".to_string());
            }
            degrees_or_value.log10()
        }
        _ => return Err(format!("Fonction inconnue : {name}.")),
    };
    if !value.is_finite() {
        return Err("Ce calcul ne donne pas un nombre.".to_string());
    }
    Ok(value)
}

fn invalid(field: &str, reason: &str) -> PluginError {
    PluginError::InvalidInput(FieldFailure {
        field: field.to_string(),
        reason: reason.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::evaluate;

    fn sentence(input: &str) -> String {
        evaluate(input).unwrap().sentence
    }

    #[test]
    fn parentheses_and_hundredth() {
        assert_eq!(sentence("(2+3)*4"), "20,00");
        assert_eq!(sentence("1/8"), "0,13");
        assert_eq!(sentence("sqrt(2)"), "1,41");
    }

    #[test]
    fn trigonometry_in_degrees() {
        assert_eq!(sentence("sin(30)"), "0,50");
        assert_eq!(sentence("cos(60)"), "0,50");
        assert_eq!(sentence("tan(45)"), "1,00");
        assert_eq!(sentence("asin(0,5)"), "30,00");
        assert_eq!(sentence("-2^2"), "-4,00");
    }

    #[test]
    fn mixed_units() {
        assert_eq!(sentence("(4,92 po + 3 mm) * sin(30)"), "63,98 mm = 2,52 po");
    }

    #[test]
    fn refuses_a_bare_number_next_to_a_unit() {
        assert!(evaluate("4,92 po + 3").is_err());
    }

    #[test]
    fn converts_length() {
        assert_eq!(super::converted("1", "inch", "millimètres"), "25,40 millimètres");
        assert_eq!(super::converted("1", "foot", "millimètres"), "304,80 millimètres");
        assert_eq!(super::converted("25,4", "millimètres", "inch"), "1,00 inch");
        assert_eq!(super::converted("1", "mètres", "centimètres"), "100,00 centimètres");
        assert_eq!(super::converted("1", "po", "mm"), "25,40 millimètres");
    }

    #[test]
    fn formulas() {
        let hypotenuse = super::formula_outcome("a² + b² = c²", "3", "4");
        assert_eq!(hypotenuse.math, "a² + b² = c²    →    c = √(a² + b²)");
        assert_eq!(hypotenuse.result, "5,00");
        let side = super::formula_outcome("a = √(c² − b²)", "5", "4");
        assert_eq!(side.result, "3,00");
        let opposite = super::formula_outcome("sin θ = opposé / hypoténuse", "10", "30");
        assert_eq!(opposite.result, "5,00");
        let angle = super::formula_outcome("θ = arctan(opposé / adjacent)", "1", "1");
        assert_eq!(angle.result, "45,00");
        assert_eq!(
            super::instance_id(),
            "plugin.xyysu7kj5lqg4r5qdwteqqvougsjyou3e3ob77zdsnavsggc3a2a"
        );
    }
}
