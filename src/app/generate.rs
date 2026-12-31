//! The Generate window (as Source ▸ Generate of the Eclipse): the fields or methods to use,
//! with a box each, for getters and setters, constructors, toString, hashCode and equals and
//! the methods to override. The language server (jdtls) lists them and writes the code.

use glove_config::tr;
use glove_ui::paint::draw::{rgba, rrect, solid};
use glove_ui::{Rect, Ui, WindowOptions};
use serde_json::{json, Value};

pub const WIN: u32 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Accessors,
    Constructors,
    ToString,
    HashCodeEquals,
    Override,
    Delegates,
}

impl Kind {
    /// The kind of a `java.action.*Prompt` command.
    pub fn of_command(c: &str) -> Option<Kind> {
        Some(match c {
            "java.action.generateAccessorsPrompt" => Kind::Accessors,
            "java.action.generateConstructorsPrompt" => Kind::Constructors,
            "java.action.generateToStringPrompt" => Kind::ToString,
            "java.action.hashCodeEqualsPrompt" => Kind::HashCodeEquals,
            "java.action.overrideMethodsPrompt" => Kind::Override,
            "java.action.generateDelegateMethodsPrompt" => Kind::Delegates,
            _ => return None,
        })
    }

    /// The request that lists what can be used.
    pub fn check_method(self) -> &'static str {
        match self {
            Kind::Accessors => "java/resolveUnimplementedAccessors",
            Kind::Constructors => "java/checkConstructorsStatus",
            Kind::ToString => "java/checkToStringStatus",
            Kind::HashCodeEquals => "java/checkHashCodeEqualsStatus",
            Kind::Override => "java/listOverridableMethods",
            Kind::Delegates => "java/checkDelegateMethodsStatus",
        }
    }

    fn generate_method(self) -> &'static str {
        match self {
            Kind::Accessors => "java/generateAccessors",
            Kind::Constructors => "java/generateConstructors",
            Kind::ToString => "java/generateToString",
            Kind::HashCodeEquals => "java/generateHashCodeEquals",
            Kind::Override => "java/addOverridableMethods",
            Kind::Delegates => "java/generateDelegateMethods",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Kind::Accessors => tr!("Gerar Getters e Setters"),
            Kind::Constructors => tr!("Gerar Construtor"),
            Kind::ToString => tr!("Gerar toString()"),
            Kind::HashCodeEquals => tr!("Gerar hashCode() e equals()"),
            Kind::Override => tr!("Sobrescrever ou Implementar Métodos"),
            Kind::Delegates => tr!("Gerar Métodos Delegados"),
        }
    }
}

/// The code action's parameters inside the arguments of its command.
pub fn params_of(args: &Value) -> Option<Value> {
    args.as_array()?.iter().find(|a| a.get("textDocument").is_some()).cloned()
}

pub fn window(kind: Kind) -> WindowOptions {
    WindowOptions { title: kind.title().into(), app_id: "glove.Code".into(), size: (460, 420), fixed: false, min_size: Some((380, 300)) }
}

struct Item {
    label: String,
    detail: String,
    on: bool,
    raw: Value,
}

pub struct GenWin {
    pub kind: Kind,
    pub server: usize,
    pub tab: u64,
    params: Value,
    items: Vec<Item>,
    /// Constructors: those of the superclass (one is called).
    supers: Vec<(String, Value)>,
    sup: usize,
    /// hashCode/equals or toString exist already (they are replaced).
    exists: bool,
    scroll: f32,
    /// The row the keyboard is on (Tab, Shift+Tab and the arrows move it; Space marks it):
    /// the empty constructor first (constructors), then "All", then the items.
    cursor: usize,
    /// The list scrolls to the keyboard's row on the next frame.
    follow: bool,
    /// Constructors: also one with no parameters (off at first: the overload is a choice).
    empty: bool,
}

/// What the window asks: the request that writes the code (method, params).
pub enum Done {
    None,
    Cancel,
    /// The requests, in order (the empty constructor and the one with the fields).
    Generate(Vec<(&'static str, Value)>),
}

fn params_text(p: &Value) -> String {
    p.as_array().map(|a| a.iter().filter_map(Value::as_str).map(|t| t.rsplit('.').next().unwrap_or(t)).collect::<Vec<_>>().join(", ")).unwrap_or_default()
}

impl GenWin {
    /// From the answer of the check request. None when there is nothing to choose.
    pub fn new(kind: Kind, server: usize, tab: u64, params: Value, answer: &Value) -> Result<Self, String> {
        let mut w = GenWin { kind, server, tab, params, items: Vec::new(), supers: Vec::new(), sup: 0, exists: false, scroll: 0.0, cursor: 0, follow: false, empty: false };
        // A field, or a method without parameters (toString can show `getX()`).
        let var = |v: &Value, on: bool| {
            let name = v["name"].as_str().unwrap_or("");
            let label = if v["isField"].as_bool().unwrap_or(true) { name.to_string() } else { format!("{name}()") };
            Item { label, detail: v["type"].as_str().unwrap_or("").to_string(), on, raw: v.clone() }
        };
        match kind {
            Kind::Accessors => {
                for f in answer.as_array().into_iter().flatten() {
                    let what = match (f["generateGetter"].as_bool().unwrap_or(false), f["generateSetter"].as_bool().unwrap_or(false)) {
                        (true, true) => tr!("getter e setter"),
                        (true, false) => "getter",
                        _ => "setter",
                    };
                    let st = if f["isStatic"].as_bool().unwrap_or(false) { " static" } else { "" };
                    w.items.push(Item { label: f["fieldName"].as_str().unwrap_or("").to_string(), detail: format!("{}{st} — {what}", f["typeName"].as_str().unwrap_or("")), on: true, raw: f.clone() });
                }
                if w.items.is_empty() {
                    return Err(tr!("Todos os campos já têm getters e setters.").to_string());
                }
            }
            Kind::Constructors => {
                for c in answer["constructors"].as_array().into_iter().flatten() {
                    w.supers.push((format!("{}({})", c["name"].as_str().unwrap_or(""), params_text(&c["parameters"])), c.clone()));
                }
                // All the fields, as the Eclipse.
                for f in answer["fields"].as_array().into_iter().flatten() {
                    w.items.push(var(f, true));
                }
            }
            Kind::ToString | Kind::HashCodeEquals => {
                for f in answer["fields"].as_array().into_iter().flatten() {
                    // hashCode/equals: every field, as the Eclipse (the server marks none);
                    // toString: those the server marks (the fields, not the getters).
                    let on = if kind == Kind::HashCodeEquals { f["isField"].as_bool().unwrap_or(true) } else { f["isSelected"].as_bool().unwrap_or(true) };
                    w.items.push(var(f, on));
                }
                w.exists = answer["exists"].as_bool().unwrap_or(false) || answer["existingMethods"].as_array().is_some_and(|a| !a.is_empty());
                if w.items.is_empty() && kind == Kind::HashCodeEquals {
                    return Err(tr!("A classe não tem campos para usar no hashCode() e no equals().").to_string());
                }
            }
            Kind::Override => {
                for m in answer["methods"].as_array().into_iter().flatten() {
                    let unimpl = m["unimplemented"].as_bool().unwrap_or(false);
                    w.items.push(Item { label: format!("{}({})", m["name"].as_str().unwrap_or(""), params_text(&m["parameters"])), detail: m["declaringClass"].as_str().unwrap_or("").to_string(), on: unimpl, raw: m.clone() });
                }
                if w.items.is_empty() {
                    return Err(tr!("Não há métodos para sobrescrever.").to_string());
                }
            }
            // A method of a field that the class answers by calling the field's.
            Kind::Delegates => {
                for f in answer["delegateFields"].as_array().into_iter().flatten() {
                    let field = &f["field"];
                    let fname = field["name"].as_str().unwrap_or("");
                    for m in f["delegateMethods"].as_array().into_iter().flatten() {
                        w.items.push(Item { label: format!("{fname}.{}({})", m["name"].as_str().unwrap_or(""), params_text(&m["parameters"])), detail: field["type"].as_str().unwrap_or("").to_string(), on: false, raw: json!({ "field": field, "delegateMethod": m }) });
                    }
                }
                if w.items.is_empty() {
                    return Err(tr!("A classe não tem campos com métodos para delegar.").to_string());
                }
            }
        }
        // The keyboard starts on the first item.
        w.cursor = w.lead();
        Ok(w)
    }

    /// The rows before the items: the empty constructor (constructors) and "All".
    fn lead(&self) -> usize {
        if self.kind == Kind::Constructors { 2 } else { 1 }
    }

    /// The requests that write the code: for constructors, the empty one if asked and then
    /// the one with the fields (sent after the first is written: it goes below it).
    fn requests(&self) -> Vec<(&'static str, Value)> {
        let m = self.kind.generate_method();
        let mut v = Vec::new();
        if self.kind == Kind::Constructors && self.empty {
            let mut r = self.request();
            r["fields"] = json!([]);
            v.push((m, r));
        }
        let with_fields = self.kind != Kind::Constructors || self.items.iter().any(|i| i.on) || !self.empty;
        if with_fields {
            v.push((m, self.request()));
        }
        v
    }

    /// Space on the row of the keyboard (or a click on it).
    fn toggle(&mut self, row: usize) {
        let lead = self.lead();
        if self.kind == Kind::Constructors && row == 0 {
            self.empty = !self.empty;
        } else if row == lead - 1 {
            let to = self.items.iter().any(|i| !i.on);
            for it in &mut self.items {
                it.on = to;
            }
        } else if let Some(it) = self.items.get_mut(row - lead) {
            it.on = !it.on;
        }
    }

    /// The keys of the list: Tab and Down to the next row, Shift+Tab and Up to the one
    /// before, Home and End, Space marks or unmarks.
    fn keys(&mut self, ui: &mut Ui) {
        let n = self.lead() + self.items.len();
        let mut moved = false;
        for k in ui.keys().to_vec() {
            match k.combo.as_str() {
                "Tab" => self.cursor = (self.cursor + 1) % n,
                "Shift+Tab" | "Shift+ISO_Left_Tab" => self.cursor = (self.cursor + n - 1) % n,
                "Down" => self.cursor = (self.cursor + 1).min(n - 1),
                "Up" => self.cursor = self.cursor.saturating_sub(1),
                "Home" => self.cursor = 0,
                "End" => self.cursor = n - 1,
                "space" => self.toggle(self.cursor),
                _ => continue,
            }
            moved = true;
        }
        if moved {
            ui.redraw = true;
            self.follow = true;
        }
    }

    fn request(&self) -> Value {
        let chosen: Vec<Value> = self.items.iter().filter(|i| i.on).map(|i| i.raw.clone()).collect();
        let ctx = self.params.clone();
        match self.kind {
            Kind::Accessors => json!({ "context": ctx, "accessors": chosen }),
            Kind::Constructors => json!({ "context": ctx, "constructors": self.supers.get(self.sup).map(|s| vec![s.1.clone()]).unwrap_or_default(), "fields": chosen }),
            Kind::ToString => json!({ "context": ctx, "fields": chosen }),
            Kind::HashCodeEquals => json!({ "context": ctx, "fields": chosen, "regenerate": self.exists }),
            Kind::Override => json!({ "context": ctx, "overridableMethods": chosen }),
            Kind::Delegates => json!({ "context": ctx, "delegateEntries": chosen }),
        }
    }

    pub fn ui(&mut self, ui: &mut Ui) -> Done {
        let (w, h) = (ui.c.w, ui.c.h);
        let dark = ui.theme.dark;
        let text = ui.theme.text;
        let dim = if dark { rgba(150, 154, 160, 255) } else { rgba(110, 114, 120, 255) };
        let mut y = 14.0;
        let note = match self.kind {
            Kind::Accessors => tr!("Os campos que ganham getter e setter:"),
            Kind::Constructors => tr!("Os campos que o construtor recebe:"),
            Kind::ToString => tr!("Os campos que o toString() mostra:"),
            Kind::HashCodeEquals => tr!("Os campos que contam no hashCode() e no equals():"),
            Kind::Override => tr!("Os métodos (os que faltam implementar já vêm marcados):"),
            Kind::Delegates => tr!("Os métodos que a classe passa ao campo:"),
        };
        self.keys(ui);
        let accent = ui.theme.accent;
        let ring = |ui: &mut Ui, r: Rect| {
            // The row of the keyboard: a tint and a thin line of the accent.
            ui.c.fill(rrect(r.x, r.y, r.w, r.h, 4.0), &solid(glove_ui::paint::draw::with_alpha(accent, 0.14)));
            ui.c.stroke(rrect(r.x + 0.5, r.y + 0.5, r.w - 1.0, r.h - 1.0, 4.0), &solid(accent), 1.0);
        };
        let border = if dark { rgba(70, 72, 78, 255) } else { rgba(200, 202, 208, 255) };
        let field = if dark { rgba(30, 31, 34, 255) } else { rgba(255, 255, 255, 255) };
        let check = |ui: &mut Ui, bx: Rect, state: u8| {
            // 0 off, 1 on, 2 some.
            ui.c.fill(rrect(bx.x, bx.y, bx.w, bx.h, 3.0), &solid(if state > 0 { accent } else { border }));
            match state {
                1 => ui.fonts.draw(ui.c, "✓", bx.x + 2.0, bx.y + 11.5, 11.0, true, rgba(255, 255, 255, 255)),
                2 => ui.c.fill_rect(bx.x + 3.5, bx.y + 6.0, bx.w - 7.0, 2.0, &solid(rgba(255, 255, 255, 255))),
                _ => ui.c.fill(rrect(bx.x + 1.0, bx.y + 1.0, bx.w - 2.0, bx.h - 2.0, 2.0), &solid(field)),
            }
        };
        if self.kind == Kind::Constructors {
            // The empty constructor, apart from the fields (an overload made with them).
            let rr = Rect::new(12.0, y, w - 24.0, 26.0);
            if self.cursor == 0 {
                ring(ui, rr);
            }
            let hit = ui.hit(rr);
            check(ui, Rect::new(rr.x + 6.0, rr.y + 6.0, 14.0, 14.0), self.empty as u8);
            ui.fonts.draw(ui.c, tr!("Criar também um construtor vazio"), rr.x + 28.0, rr.y + 17.5, 12.5, false, text);
            if hit.clicked {
                self.cursor = 0;
                self.toggle(0);
            }
            y += 30.0;
            ui.c.fill_rect(16.0, y, w - 32.0, 1.0, &solid(border));
            y += 9.0;
        }
        ui.fonts.draw(ui.c, note, 16.0, y + 12.0, 12.5, false, text);
        y += 24.0;
        if self.kind == Kind::Constructors && self.supers.len() > 1 {
            let mut sup = self.sup;
            let opts: Vec<String> = self.supers.iter().map(|s| s.0.clone()).collect();
            ui.area(Rect::new(16.0, y, w - 32.0, 26.0), |ui| {
                ui.horizontal(|ui| {
                    ui.label(tr!("Chamar:"));
                    ui.popup(&mut sup, &opts, 260.0);
                });
            });
            self.sup = sup;
            y += 32.0;
        }
        if self.exists {
            ui.fonts.draw(ui.c, tr!("A classe já tem: o código novo fica no lugar do antigo."), 16.0, y + 11.0, 11.5, false, dim);
            y += 20.0;
        }
        // The buttons: on the dialog's bottom, against the same right margin as the list.
        let by = h - 16.0 - 22.0;
        // The list, with the "all" row on top (a mixed box when only some are on).
        let list = Rect::new(16.0, y, w - 32.0, (by - 16.0 - y).max(80.0));
        let head_bg = if dark { rgba(40, 41, 45, 255) } else { rgba(246, 246, 248, 255) };
        ui.c.fill(rrect(list.x, list.y, list.w, list.h, 5.0), &solid(border));
        ui.c.fill(rrect(list.x + 1.0, list.y + 1.0, list.w - 2.0, list.h - 2.0, 4.0), &solid(field));
        let lead = self.lead();
        let head = Rect::new(list.x + 1.0, list.y + 1.0, list.w - 2.0, 26.0);
        let on = self.items.iter().filter(|i| i.on).count();
        let total = self.items.len();
        ui.c.fill(rrect(head.x, head.y, head.w, head.h, 4.0), &solid(head_bg));
        ui.c.fill_rect(head.x, head.y + head.h - 4.0, head.w, 4.0, &solid(head_bg));
        ui.c.fill_rect(head.x, head.y + head.h, head.w, 1.0, &solid(border));
        if self.cursor == lead - 1 {
            ring(ui, Rect::new(head.x + 1.0, head.y + 1.0, head.w - 2.0, head.h - 2.0));
        }
        let hh = ui.hit(head);
        check(ui, Rect::new(head.x + 9.0, head.y + 6.0, 14.0, 14.0), if on == 0 { 0 } else if on == total { 1 } else { 2 });
        ui.fonts.draw(ui.c, tr!("Todos"), head.x + 31.0, head.y + 17.5, 12.5, true, text);
        let count = tr!("{} de {}", on, total);
        let cw = ui.fonts.measure(&count, 11.5, false);
        ui.fonts.draw(ui.c, &count, head.x + head.w - 10.0 - cw, head.y + 17.5, 11.5, false, dim);
        if hh.clicked {
            self.cursor = lead - 1;
            self.toggle(lead - 1);
        }
        let body = Rect::new(list.x, head.y + head.h + 1.0, list.w, list.y + list.h - (head.y + head.h + 1.0));
        let row = 24.0;
        let content = self.items.len() as f32 * row + 4.0;
        if std::mem::take(&mut self.follow) && self.cursor >= lead {
            // The row of the keyboard in sight.
            let top = (self.cursor - lead) as f32 * row;
            if top < self.scroll {
                self.scroll = top;
            } else if top + row + 4.0 > self.scroll + body.h {
                self.scroll = top + row + 4.0 - body.h;
            }
        }
        self.scroll = (self.scroll + ui.scroll_in(body)).clamp(0.0, (content - body.h).max(0.0));
        let s = ui.c.scale;
        let old = ui.c.clip();
        ui.c.set_clip(Some([(body.x * s) as i32, (body.y * s) as i32, ((body.x + body.w) * s) as i32, ((body.y + body.h - 1.0) * s) as i32]));
        for i in 0..self.items.len() {
            let ry = body.y + 2.0 + i as f32 * row - self.scroll;
            if ry + row < body.y || ry > body.y + body.h {
                continue;
            }
            let rr = Rect::new(body.x + 2.0, ry, body.w - 4.0, row);
            let hit = ui.hit(rr);
            if self.cursor == lead + i {
                ring(ui, rr);
            } else if hit.hover {
                ui.c.fill_rect(rr.x, rr.y, rr.w, rr.h, &solid(rgba(128, 128, 128, 25)));
            }
            let it = &self.items[i];
            check(ui, Rect::new(rr.x + 8.0, rr.y + 5.0, 14.0, 14.0), it.on as u8);
            let name = format!("{}  ", it.label);
            ui.fonts.draw(ui.c, &name, rr.x + 30.0, rr.y + 16.5, 12.5, false, text);
            let nw = ui.fonts.measure(&name, 12.5, false);
            let det = ui.fonts.ellipsize(&it.detail, 11.5, false, (rr.w - 40.0 - nw).max(0.0));
            ui.fonts.draw(ui.c, &det, rr.x + 30.0 + nw, rr.y + 16.5, 11.5, false, dim);
            if hit.clicked {
                self.cursor = lead + i;
                self.toggle(lead + i);
            }
        }
        ui.c.set_clip(old);
        let mut out = Done::None;
        let none = !self.items.iter().any(|i| i.on);
        // Nothing to make with no field marked (a constructor with none is still one).
        let can = !(none && matches!(self.kind, Kind::Accessors | Kind::Override | Kind::Delegates));
        let mut go = ui.keys().iter().any(|k| k.combo == "Return" || k.combo == "KP_Enter");
        if ui.keys().iter().any(|k| k.combo == "Escape") {
            out = Done::Cancel;
        }
        let bw = |ui: &Ui, t: &str| (ui.fonts.measure(t, 13.0, false) + 32.0).max(70.0).ceil();
        let (cancel, gerar) = (tr!("Cancelar"), tr!("Gerar"));
        let row_w = bw(ui, &cancel) + 8.0 + bw(ui, &gerar);
        ui.area(Rect::new(w - 16.0 - row_w, by, row_w + 1.0, 22.0), |ui| {
            ui.horizontal(|ui| {
                if ui.button(&cancel) {
                    out = Done::Cancel;
                }
                go |= ui.default_button_on(&gerar, can);
            });
        });
        if go && can {
            out = Done::Generate(self.requests());
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_answers() {
        let a = json!([{ "fieldName": "nome", "isStatic": false, "generateGetter": true, "generateSetter": true, "typeName": "String" }]);
        let mut w = GenWin::new(Kind::Accessors, 0, 1, json!({ "textDocument": { "uri": "file:///x" } }), &a).unwrap();
        assert_eq!(w.items[0].label, "nome");
        let r = w.request();
        assert_eq!(r["accessors"][0]["fieldName"], "nome");
        w.items[0].on = false;
        assert_eq!(w.request()["accessors"].as_array().unwrap().len(), 0);
        let c = json!({ "constructors": [{ "bindingKey": "k", "name": "Object", "parameters": [] }], "fields": [{ "bindingKey": "f", "name": "idade", "type": "int", "isField": true, "isSelected": true }] });
        let w = GenWin::new(Kind::Constructors, 0, 1, json!({}), &c).unwrap();
        assert_eq!(w.request()["constructors"][0]["name"], "Object");
        assert!(GenWin::new(Kind::Accessors, 0, 1, json!({}), &json!([])).is_err());
        assert_eq!(params_of(&json!(["x", { "textDocument": {} }])).unwrap()["textDocument"], json!({}));
    }

    #[test]
    fn the_keyboard_marks_and_the_empty_constructor_comes_apart() {
        let c = json!({ "constructors": [{ "name": "Object", "parameters": [] }], "fields": [{ "name": "id", "type": "Long", "isField": true }, { "name": "nome", "type": "String", "isField": true }] });
        let mut w = GenWin::new(Kind::Constructors, 0, 1, json!({}), &c).unwrap();
        // The empty one off, the fields on, the keyboard on "All".
        assert!(!w.empty && w.items.iter().all(|i| i.on));
        assert_eq!(w.requests().len(), 1);
        w.toggle(0);
        let r = w.requests();
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].1["fields"].as_array().unwrap().len(), 0);
        assert_eq!(r[1].1["fields"].as_array().unwrap().len(), 2);
        // Only the empty one: one request.
        w.toggle(1);
        assert_eq!(w.requests().len(), 1);
        w.toggle(1);
        w.toggle(2 + 1);
        assert_eq!(w.request()["fields"].as_array().unwrap().len(), 1);
    }
}
