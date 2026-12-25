//! A finger slid over the ribbon, a menu, a dialog or a File page scrolls it. Their controls take
//! every press, so without this a slide only presses what it starts on; here it becomes the
//! wheel's scroll, and a flick keeps going for a moment. Shared by the three Android apps.

use std::sync::Mutex;

use egui::{Event, Modifiers, MouseWheelUnit, PointerButton, Pos2, RawInput, Rect, TouchId, TouchPhase, vec2};

/// The way a place scrolls.
#[derive(Clone, Copy, PartialEq)]
pub enum Axis {
    X,
    Y,
}

/// Which way the finger at `pos` scrolls: the ribbon's `row` sideways; what lies over the document
/// (menus, dialogs) and a `covered` window (a File page) up and down; the document its own way.
pub fn axis_at(ctx: &egui::Context, pos: Pos2, row: Option<Rect>, covered: bool) -> Option<Axis> {
    if covered || ctx.layer_id_at(pos).is_some_and(|layer| layer.order > egui::Order::Background) {
        Some(Axis::Y)
    } else {
        row.filter(|row| row.contains(pos)).map(|_| Axis::X)
    }
}

/// Farther than this, in points, the finger slides instead of pressing.
const SLOP: f32 = 8.0;
/// Points per second under which a flick has ended.
const STILL: f32 = 25.0;

#[derive(Clone, Copy)]
struct Slide {
    axis: Axis,
    finger: Option<TouchId>,
    start: Pos2,
    at: Pos2,
    /// Past the slop: the press was taken back.
    on: bool,
    speed: f32,
    time: f64,
}

static SLIDE: Mutex<Option<Slide>> = Mutex::new(None);

impl Axis {
    fn of(self, v: egui::Vec2) -> f32 {
        if self == Axis::X { v.x } else { v.y }
    }
}

fn wheel(axis: Axis, d: f32) -> Event {
    let delta = if axis == Axis::X { vec2(d, 0.0) } else { vec2(0.0, d) };
    Event::MouseWheel { unit: MouseWheelUnit::Point, source: egui::MouseWheelSource::Trackpad, delta, phase: TouchPhase::Move, modifiers: Modifiers::NONE }
}

/// Rewrites the pass's input for a slide that starts where `axis_at` names an axis. Returns whether to run another
/// pass soon, for a flick still moving.
pub fn feed(raw: &mut RawInput, axis_at: impl Fn(Pos2) -> Option<Axis>) -> bool {
    let mut slot = SLIDE.lock().unwrap_or_else(|e| e.into_inner());
    let now = raw.time.unwrap_or(0.0);
    let mut out = Vec::with_capacity(raw.events.len());
    for event in raw.events.drain(..) {
        match &event {
            Event::Touch { id, phase: TouchPhase::Start, pos, .. } => {
                // A second finger, or a new one during a flick, ends the slide.
                let alone = slot.is_none_or(|s| s.finger.is_none());
                *slot = axis_at(*pos)
                    .filter(|_| alone)
                    .map(|axis| Slide { axis, finger: Some(*id), start: *pos, at: *pos, on: false, speed: 0.0, time: now });
            }
            Event::Touch { id, phase: TouchPhase::Move, pos, .. } => {
                if let Some(s) = slot.as_mut().filter(|s| s.finger == Some(*id)) {
                    let moved = *pos - s.start;
                    let along = s.axis.of(moved).abs();
                    if !s.on && along > SLOP && along >= moved.length() * 0.7 {
                        s.on = true;
                        // Take the press back: let go of it where nothing is.
                        let away = pos2_away();
                        out.push(Event::PointerMoved(away));
                        out.push(Event::PointerButton { pos: away, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
                        out.push(Event::PointerMoved(s.start));
                    }
                    if !s.on && moved.length() > 2.0 * SLOP {
                        // Across the axis: a slider's or a text selection's own drag.
                        *slot = None;
                    } else if s.on {
                        let d = s.axis.of(*pos - s.at);
                        let dt = (now - s.time).max(1.0 / 240.0) as f32;
                        s.speed = s.speed * 0.4 + d / dt * 0.6;
                        (s.at, s.time) = (*pos, now);
                        out.push(wheel(s.axis, d));
                    }
                }
            }
            Event::Touch { id, phase: TouchPhase::End | TouchPhase::Cancel, .. } => {
                if let Some(s) = slot.as_mut().filter(|s| s.finger == Some(*id)) {
                    if s.on {
                        s.finger = None;
                        if now - s.time > 0.08 {
                            s.speed = 0.0; // held still before it lifted
                        }
                        s.time = now;
                    } else {
                        *slot = None;
                    }
                }
            }
            // The pointer stays put over the row while it scrolls, and its button is already up.
            Event::PointerMoved(_) | Event::PointerButton { .. } | Event::PointerGone if slot.is_some_and(|s| s.on) => continue,
            _ => {}
        }
        out.push(event);
    }
    if let Some(s) = slot.as_mut().filter(|s| s.on && s.finger.is_none()) {
        let dt = ((now - s.time) as f32).clamp(0.0, 0.05);
        s.time = now;
        if s.speed.abs() > STILL {
            out.push(wheel(s.axis, s.speed * dt));
            s.speed *= (-4.5 * dt).exp();
        } else {
            out.push(Event::PointerGone);
            *slot = None;
        }
    }
    raw.events = out;
    slot.is_some_and(|s| s.on)
}

fn pos2_away() -> Pos2 {
    Pos2::new(-1000.0, -1000.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{TouchDeviceId, pos2};

    fn touch(phase: TouchPhase, x: f32, time: f64) -> RawInput {
        let pos = pos2(x, 50.0);
        let mut events = vec![Event::Touch { device_id: TouchDeviceId(0), id: TouchId(1), phase, pos, force: None }];
        match phase {
            TouchPhase::Start => events.push(Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }),
            TouchPhase::Move => events.push(Event::PointerMoved(pos)),
            _ => events.push(Event::PointerButton { pos, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE }),
        }
        RawInput { events, time: Some(time), ..Default::default() }
    }

    fn scrolled(raw: &RawInput) -> f32 {
        raw.events.iter().map(|e| if let Event::MouseWheel { delta, .. } = e { delta.x } else { 0.0 }).sum()
    }

    /// One test: the slide is one static.
    #[test]
    fn a_slide_scrolls_a_tap_still_presses_and_a_flick_ends() {
        let area = Rect::from_min_max(pos2(0.0, 0.0), pos2(400.0, 100.0));
        let row = |pos: Pos2| area.contains(pos).then_some(Axis::X);
        // A tap passes through untouched.
        for (phase, time) in [(TouchPhase::Start, 0.0), (TouchPhase::End, 0.05)] {
            let mut raw = touch(phase, 200.0, time);
            let before = raw.events.len();
            assert!(!feed(&mut raw, row) && raw.events.len() == before);
        }
        // A slide takes the press back, then scrolls with the finger.
        feed(&mut touch(TouchPhase::Start, 200.0, 1.0), row);
        let mut raw = touch(TouchPhase::Move, 170.0, 1.016);
        assert!(feed(&mut raw, row));
        assert_eq!(scrolled(&raw), -30.0);
        assert!(raw.events.iter().any(|e| matches!(e, Event::PointerButton { pressed: false, pos, .. } if pos.x < 0.0)));
        // The flick goes on, slower and slower, and ends.
        let mut raw = touch(TouchPhase::End, 170.0, 1.03);
        assert!(feed(&mut raw, row) && !raw.events.iter().any(|e| matches!(e, Event::PointerButton { .. })));
        let mut time = 1.03;
        let mut passes = 0;
        while feed(&mut RawInput { time: Some({ time += 0.016; time }), ..Default::default() }, row) {
            passes += 1;
            assert!(passes < 400, "the flick must end");
        }
        assert!(passes > 10);
        // Outside the row nothing changes.
        feed(&mut touch(TouchPhase::Start, 900.0, 9.0), row);
        assert!(!feed(&mut touch(TouchPhase::Move, 700.0, 9.02), row));
    }
}
