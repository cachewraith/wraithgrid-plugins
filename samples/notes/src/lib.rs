//! A side panel with notes, kept in the plugin's own storage. It hears when a turn ends, to
//! count them; without `chats.read` it doesn't learn which chat, or what was said.

use wraithgrid_plugin::{draft, json, log, plugin, set_panel, storage, Message, Plugin, Value};

#[derive(Default)]
struct Notes {
    all: Vec<(String, bool)>,
    /// Turns that ended since the panel was made.
    turns: u32,
    /// The text box is emptied by giving it another id.
    round: u32,
}

impl Notes {
    fn load(&mut self) {
        let saved = storage::get("notes").and_then(|s| parse(&s));
        self.all = saved.unwrap_or_default();
    }

    fn save(&self) {
        let v: Vec<Value> = (self.all.iter())
            .map(|(t, done)| json!({ "text": t, "done": done }))
            .collect();
        if let Err(e) = storage::set("notes", &Value::from(v).to_string()) {
            log(&format!("The notes were not saved: {e}"));
        }
    }

    fn show(&self) {
        if let Err(e) = set_panel(self.parts()) {
            log(&format!("The panel was not shown: {e}"));
        }
    }

    fn parts(&self) -> Vec<Value> {
        let mut out = vec![
            json!({ "kind": "input", "id": format!("new-{}", self.round),
            "label": "New note", "placeholder": "Write a note and press Enter" }),
        ];
        for (title, done) in [("To ask", false), ("Done", true)] {
            let some: Vec<Value> = (self.all.iter().enumerate())
                .filter(|(_, n)| n.1 == done)
                .map(|(i, (text, _))| row(i, text, done))
                .collect();
            if !some.is_empty() {
                out.push(json!({ "kind": "section", "title": title }));
                out.extend(some);
            }
        }
        if self.all.is_empty() {
            out.push(json!({ "kind": "text",
                "text": "Nothing here yet. Notes stay on this computer." }));
        }
        if self.turns > 0 {
            out.push(json!({ "kind": "divider" }));
            let s = if self.turns == 1 { "" } else { "s" };
            out.push(json!({ "kind": "text",
                "text": format!("{} turn{s} finished since you opened Wraithgrid.", self.turns) }));
        }
        out
    }

    /// `ask-3`, `done-3`, `remove-3`.
    fn act(&mut self, id: &str, value: &Value) {
        if id.starts_with("new-") {
            let text = value.as_str().unwrap_or_default().trim();
            if text.is_empty() {
                return;
            }
            self.all.push((text.to_string(), false));
            self.round += 1;
        } else {
            let Some((what, i)) = id.split_once('-') else {
                return;
            };
            let Some(i) = i.parse::<usize>().ok().filter(|i| *i < self.all.len()) else {
                return;
            };
            match what {
                "ask" => {
                    if let Err(e) = draft(&self.all[i].0) {
                        log(&format!("The note was not put in the box: {e}"));
                    }
                    return;
                }
                "done" => self.all[i].1 = !self.all[i].1,
                "remove" => drop(self.all.remove(i)),
                _ => return,
            }
        }
        self.save();
        self.show();
    }
}

fn row(i: usize, text: &str, done: bool) -> Value {
    let mut actions = vec![];
    if !done {
        actions.push(
            json!({ "id": format!("ask-{i}"), "label": "Put in the message box", "icon": "Reply" }),
        );
    }
    let (label, icon) = if done {
        ("Not done", "Undo")
    } else {
        ("Done", "Check")
    };
    actions.push(json!({ "id": format!("done-{i}"), "label": label, "icon": icon }));
    actions.push(json!({ "id": format!("remove-{i}"), "label": "Remove", "icon": "Trash" }));
    let state = if done { "ok" } else { "none" };
    json!({ "kind": "row", "label": text, "state": state, "actions": actions })
}

fn parse(s: &str) -> Option<Vec<(String, bool)>> {
    let v: Value = s.parse().ok()?;
    let all = v.as_array()?.iter();
    Some(
        all.filter_map(|n| Some((n["text"].as_str()?.to_string(), n["done"].as_bool()?)))
            .collect(),
    )
}

impl Plugin for Notes {
    fn handle(&mut self, message: Message) {
        match message {
            Message::Start => self.load(),
            Message::PanelOpened => self.show(),
            Message::Action { id, value } => self.act(&id, &value),
            Message::Command { id } if id == "clear-done" => {
                self.all.retain(|n| !n.1);
                self.save();
                self.show();
            }
            Message::Event(e) if e["event"] == "turn.finished" => {
                self.turns += 1;
                self.show();
            }
            _ => {}
        }
    }
}

plugin!(Notes);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_are_added_ticked_and_removed() {
        let mut n = Notes::default();
        n.act("new-0", &json!(" Why two caches? "));
        n.act("new-1", &json!("  "));
        n.act("new-1", &json!("Rename it"));
        n.act("done-0", &Value::Null);
        assert_eq!(
            n.all,
            [
                ("Why two caches?".into(), true),
                ("Rename it".into(), false)
            ]
        );
        let titles: Vec<_> = n
            .parts()
            .iter()
            .filter_map(|p| p["title"].as_str().map(String::from))
            .collect();
        assert_eq!(titles, ["To ask", "Done"]);
        n.act("remove-0", &Value::Null);
        n.act("remove-9", &Value::Null);
        assert_eq!(n.all.len(), 1);
    }

    #[test]
    fn saved_notes_are_read() {
        let s = r#"[{"text":"a","done":true},{"text":"b","done":false},7]"#;
        assert_eq!(
            parse(s).unwrap(),
            [("a".to_string(), true), ("b".to_string(), false)]
        );
        assert_eq!(parse("x"), None);
    }
}
