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
}
