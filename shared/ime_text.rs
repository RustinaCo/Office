//! Turns what the phone's keyboard did to the hidden text box into the events a hardware keyboard
//! would have sent. Shared by the three Android apps.

use egui::{Event, Key, Modifiers};

fn press(key: Key) -> Event {
    Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }
}

/// The events taking the app from `sent` to `now`, which `sent` then holds. `deletes` counts the
/// Backspaces pressed with the box already empty: they delete text the box never held.
pub fn events(sent: &mut String, now: &str, deletes: u32) -> Vec<Event> {
    let common: usize = sent.chars().zip(now.chars()).take_while(|(a, b)| a == b).map(|(a, _)| a.len_utf8()).sum();
    let gone = sent[common..].chars().count() + deletes as usize;
    let mut out = vec![press(Key::Backspace); gone];
    for (k, line) in now[common..].split('\n').enumerate() {
        if k > 0 {
            out.push(press(Key::Enter));
        }
        if !line.is_empty() {
            out.push(Event::Text(line.to_owned()));
        }
    }
    *sent = now.to_owned();
    out
}

static FIELD: std::sync::Mutex<Option<(egui::Id, egui::Rect)>> = std::sync::Mutex::new(None);

/// The focused text and its place, as the last pass left it.
pub fn field() -> Option<(egui::Id, egui::Rect)> {
    *FIELD.lock().unwrap_or_else(|e| e.into_inner())
}

/// Takes the pass's keyboard request for `field`. Left in place it makes winit raise a keyboard of its own, which
/// types past the hidden text box. Add it after the framework's plugin, which writes the request as the pass ends.
pub struct TakeRequest;

impl egui::Plugin for TakeRequest {
    fn debug_name(&self) -> &'static str {
        "rustina_keyboard"
    }

    fn on_end_pass(&mut self, ui: &mut egui::Ui) {
        let asked = ui.ctx().output_mut(|o| o.ime.take()).map(|ime| (ime.owner, ime.rect));
        *FIELD.lock().unwrap_or_else(|e| e.into_inner()) = asked;
    }
}

/// Decides when a focused text shows the keyboard: when the user taps the text itself. A text the
/// app focuses on its own, like the search box of a page just opened, does not, and what the user last
/// chose for a text, open or closed, holds when the focus leaves it for a button and comes back.
pub struct Gate {
    owner: Option<egui::Id>,
    shut: bool,
    tapped: Option<(egui::Pos2, f64)>,
    /// Until then taps belong to the one that opened the text's list.
    quiet: f64,
}

impl Gate {
    pub const fn new() -> Self {
        Gate { owner: None, shut: false, tapped: None, quiet: 0.0 }
    }

    /// `field` is the focused text and its place, `tap` this pass's tap, `closed` that the user has
    /// just closed the keyboard. A text whose tap opens a `list` (the font box) leaves the room to it; the next tap
    /// on the text is for typing.
    pub fn wants(&mut self, field: Option<(egui::Id, egui::Rect)>, tap: Option<egui::Pos2>, closed: bool, list: bool, now: f64) -> bool {
        if let Some(tap) = tap {
            self.tapped = Some((tap, now));
        }
        // Also with no text focused: the pass that hears of it may fall while the focus is away.
        self.shut |= closed;
        let Some((owner, place)) = field else { return false };
        if self.owner.replace(owner) != Some(owner) {
            if list {
                self.quiet = now + 0.3;
            }
            self.shut = closed || list || !self.tapped.is_some_and(|(at, when)| now - when <= 0.6 && place.contains(at));
        }
        if !closed && now >= self.quiet && tap.is_some_and(|tap| place.contains(tap)) {
            self.shut = false;
        }
        !self.shut
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing_correcting_and_deleting() {
        let mut sent = String::new();
        assert_eq!(events(&mut sent, "سلا", 0), [Event::Text("سلا".into())]);
        // Autocorrect rewrites the tail; the shared start stays.
        assert_eq!(events(&mut sent, "سلام\n", 0), [Event::Text("م".into()), press(Key::Enter)]);
        assert_eq!(events(&mut sent, "سل", 0), vec![press(Key::Backspace); 3]);
        assert_eq!(events(&mut sent, "سل", 0), []);
        assert_eq!(events(&mut String::new(), "", 2), vec![press(Key::Backspace); 2]);
    }

    #[test]
    fn the_keyboard_follows_taps_not_focus() {
        let place = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(9.0, 9.0));
        let (page, dialog) = (Some((egui::Id::NULL, place)), Some((egui::Id::NULL.with(1), place)));
        let (on, off) = (Some(egui::pos2(5.0, 5.0)), Some(egui::pos2(50.0, 5.0)));
        let mut gate = Gate::new();
        assert!(!gate.wants(page, None, false, false, 1.0), "focused by the app");
        assert!(!gate.wants(None, off, false, false, 1.5) && !gate.wants(page, None, false, false, 1.6), "a button took the focus and gave it back");
        assert!(gate.wants(page, on, false, false, 2.0));
        assert!(!gate.wants(None, off, false, false, 2.5) && gate.wants(page, None, false, false, 2.6), "still open after a button");
        assert!(!gate.wants(page, None, true, false, 3.0) && !gate.wants(page, off, false, false, 9.0), "closed by the user");
        assert!(gate.wants(page, on, false, false, 11.0));
        assert!(!gate.wants(None, off, false, false, 12.0));
        assert!(!gate.wants(dialog, None, false, false, 12.1), "a tap opened a dialog that focuses its field");
        assert!(gate.wants(dialog, on, false, false, 13.0));
        assert!(!gate.wants(None, None, true, false, 14.0) && !gate.wants(dialog, None, false, false, 14.1), "closed while the focus was away");
        let font = Some((egui::Id::NULL.with(2), place));
        assert!(!gate.wants(font, None, false, true, 20.0) && !gate.wants(font, on, false, true, 20.02), "its tap opened a list");
        assert!(gate.wants(font, on, false, true, 21.0), "tapped again, to type");
    }
}
