//! Two palette commands that put a checklist in the message box. No permission is needed.

use wraithgrid_plugin::{draft, log, plugin, settings, Message, Plugin};

const DONE: [&str; 4] = [
    "Read your own diff once from top to bottom.",
    "Every changed file belongs to this task.",
    "No debug output, dead code or TODO is left behind.",
    "Say plainly what you did not check.",
];
const REVIEW: [&str; 4] = [
    "Bugs first: wrong results, crashes, lost data.",
    "What happens with empty, huge and strange input?",
    "Does a test fail when the new code is taken out?",
    "Name the file and line of each finding.",
];

#[derive(Default)]
struct Checklist;

fn text(head: &str, points: &[&str], tests: bool, extra: &str) -> String {
    let mut all: Vec<&str> = points.to_vec();
    if tests {
        all.push("Run the tests and show the result.");
    }
    if !extra.trim().is_empty() {
        all.push(extra.trim());
    }
    let list: Vec<String> = all.iter().map(|p| format!("- [ ] {p}")).collect();
    format!("{head}\n\n{}", list.join("\n"))
}

impl Plugin for Checklist {
    fn handle(&mut self, message: Message) {
        let Message::Command { id } = message else {
            return;
        };
        let s = settings();
        let tests = s["tests"].as_bool().unwrap_or(true);
        let extra = s["extra"].as_str().unwrap_or_default();
        let text = match id.as_str() {
            "review" => text("Review the changes in this folder:", &REVIEW, false, extra),
            _ => text("Before you say it is done, check:", &DONE, tests, extra),
        };
        if let Err(e) = draft(&text) {
            log(&format!("The checklist was not put in the box: {e}"));
        }
    }
}

plugin!(Checklist);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_follows_the_settings() {
        let t = text("Check:", &["One."], true, " Two. ");
        assert_eq!(
            t,
            "Check:\n\n- [ ] One.\n- [ ] Run the tests and show the result.\n- [ ] Two."
        );
        assert_eq!(text("Check:", &["One."], false, ""), "Check:\n\n- [ ] One.");
    }
}
