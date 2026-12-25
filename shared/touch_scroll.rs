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

/// Whether a menu or a list hangs open over the window.
#[allow(dead_code, reason = "Tables' lists take no focus")]
pub fn list_open(ctx: &egui::Context) -> bool {
    ctx.memory(|m| m.areas().visible_layer_ids().iter().any(|layer| layer.order == egui::Order::Foreground))
}

/// Farther than this, in points, the finger slides instead of pressing.
const SLOP: f32 = 8.0;
/// Points per second under which a flick has ended.
const STILL: f32 = 25.0;
/// Seconds a finger rests before it presses. Menus open on the press, as a mouse wants them to, so a press sent at
/// once would open the one a slide happens to start on.
const REST: f64 = 0.25;

#[derive(Clone, Copy)]
struct Slide {
    axis: Axis,
    finger: Option<TouchId>,
    start: Pos2,
    at: Pos2,
    /// The press is kept back until the finger lifts or rests.
    held: bool,
    /// Past the slop: the finger scrolls and presses nothing.
    on: bool,
    speed: f32,
    time: f64,
}

static SLIDE: Mutex<Option<Slide>> = Mutex::new(None);
/// Where a tap's finger lifted: its release waits a pass, since a menu opens only while the button is seen down.
static LIFTED: Mutex<Option<Pos2>> = Mutex::new(None);

fn button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }
}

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
    let mut lifted = LIFTED.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(pos) = lifted.take() {
        out.extend([button(pos, false), Event::PointerGone]);
    }
    for event in raw.events.drain(..) {
        match &event {
            Event::Touch { id, phase: TouchPhase::Start, pos, .. } => {
                // A second finger, or a new one during a flick, ends the slide.
                let alone = slot.is_none_or(|s| s.finger.is_none());
                if let Some(pos) = lifted.take() {
                    out.push(button(pos, false));
                }
                *slot = axis_at(*pos)
                    .filter(|_| alone)
                    .map(|axis| Slide { axis, finger: Some(*id), start: *pos, at: *pos, held: true, on: false, speed: 0.0, time: now });
            }
            Event::Touch { id, phase: TouchPhase::Move, pos, .. } => {
                if let Some(s) = slot.as_mut().filter(|s| s.finger == Some(*id)) {
                    let moved = *pos - s.start;
                    let along = s.axis.of(moved).abs();
                    if !s.on && along > SLOP && along >= moved.length() * 0.7 {
                        s.on = true;
                        if !std::mem::take(&mut s.held) {
                            // Take the press back: let go of it where nothing is.
                            let away = pos2_away();
                            out.extend([Event::PointerMoved(away), button(away, false)]);
                        }
                        out.push(Event::PointerMoved(s.start));
                    }
                    if !s.on && moved.length() > 2.0 * SLOP {
                        // Across the axis: a slider's or a text selection's own drag.
                        if s.held {
                            out.push(button(s.start, true));
                        }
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
            Event::Touch { id, phase: phase @ (TouchPhase::End | TouchPhase::Cancel), pos, .. } => {
                if let Some(s) = slot.as_mut().filter(|s| s.finger == Some(*id)) {
                    if s.on {
                        s.finger = None;
                        if now - s.time > 0.08 {
                            s.speed = 0.0; // held still before it lifted
                        }
                        s.time = now;
                    } else {
                        if s.held && *phase == TouchPhase::End {
                            out.push(button(s.start, true));
                            *lifted = Some(*pos);
                        }
                        *slot = None;
                    }
                }
            }
            Event::PointerButton { pressed: true, .. } if slot.is_some_and(|s| s.held) => continue,
            Event::PointerButton { pressed: false, .. } | Event::PointerGone if lifted.is_some() => continue,
            // The pointer stays put over the row while it scrolls, and its button is already up.
            Event::PointerMoved(_) | Event::PointerButton { .. } | Event::PointerGone if slot.is_some_and(|s| s.on) => continue,
            _ => {}
        }
        out.push(event);
    }
    if let Some(s) = slot.as_mut().filter(|s| s.held && now - s.time > REST) {
        s.held = false;
        out.push(button(s.start, true));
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
    lifted.is_some() || slot.is_some_and(|s| s.on || s.held)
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

    fn presses(raw: &RawInput) -> Vec<bool> {
        raw.events.iter().filter_map(|e| if let Event::PointerButton { pressed, .. } = e { Some(*pressed) } else { None }).collect()
    }

    /// One test: the slide is one static.
    #[test]
    fn a_slide_scrolls_a_tap_still_presses_and_a_flick_ends() {
        let area = Rect::from_min_max(pos2(0.0, 0.0), pos2(400.0, 100.0));
        let row = |pos: Pos2| area.contains(pos).then_some(Axis::X);
        let run = |mut raw: RawInput| {
            let again = feed(&mut raw, row);
            (again, presses(&raw), scrolled(&raw))
        };
        let idle = |time| RawInput { time: Some(time), ..Default::default() };
        // A tap presses when the finger lifts, and lets go a pass later.
        assert_eq!(run(touch(TouchPhase::Start, 200.0, 0.0)), (true, vec![], 0.0));
        assert_eq!(run(touch(TouchPhase::End, 200.0, 0.05)), (true, vec![true], 0.0));
        assert_eq!(run(idle(0.066)), (false, vec![false], 0.0));
        // A resting finger presses where it is; a slide after that takes the press back.
        assert_eq!(run(touch(TouchPhase::Start, 200.0, 0.2)), (true, vec![], 0.0));
        assert_eq!(run(idle(0.5)), (false, vec![true], 0.0));
        assert_eq!(run(touch(TouchPhase::Move, 170.0, 0.52)), (true, vec![false], -30.0));
        assert_eq!(run(touch(TouchPhase::End, 170.0, 0.9)), (false, vec![], 0.0));
        // Across the row, the drag is the control's own, from where it began.
        assert_eq!(run(touch(TouchPhase::Start, 200.0, 0.95)), (true, vec![], 0.0));
        let mut across = touch(TouchPhase::Move, 200.0, 0.96);
        for e in &mut across.events {
            if let Event::Touch { pos, .. } | Event::PointerMoved(pos) = e {
                pos.y += 30.0;
            }
        }
        assert_eq!(run(across), (false, vec![true], 0.0));
        assert_eq!(run(touch(TouchPhase::End, 200.0, 0.97)), (false, vec![false], 0.0));
        // A slide presses nothing and scrolls with the finger.
        assert_eq!(run(touch(TouchPhase::Start, 200.0, 1.0)), (true, vec![], 0.0));
        assert_eq!(run(touch(TouchPhase::Move, 170.0, 1.016)), (true, vec![], -30.0));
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
