//! Tastenkürzel für die Sprachansage und einzelne Warnungen. Die Tasten werden nur abgefragt, nicht
//! reserviert: Sie wirken auch, wenn Star Citizen im Vordergrund ist, und das
//! Spiel bekommt sie weiterhin.

use crate::alerts::AlertManager;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

/// Meldet nur den Moment, in dem die Kombination vollständig gedrückt wird.
#[derive(Default)]
struct Edge {
    keys: Vec<u16>,
    down: bool,
}

impl Edge {
    fn update(&mut self, keys: Vec<u16>, pressed: impl Fn(u16) -> bool) -> bool {
        let down = !keys.is_empty() && keys.iter().all(|&k| pressed(k));
        // Ein gerade neu festgelegtes Kürzel löst nicht sofort aus.
        let fired = down && !self.down && keys == self.keys;
        self.keys = keys;
        self.down = down;
        fired
    }
}

/// Welche Kürzel wurden gerade neu gedrückt? Steckt eines in einem größeren
/// gedrückten (F5 in Strg + F5), zählt nur das größere.
fn fired(
    edges: &mut HashMap<String, Edge>,
    bindings: Vec<(String, Vec<u16>)>,
    pressed: impl Fn(u16) -> bool,
) -> Vec<String> {
    edges.retain(|id, _| bindings.iter().any(|(other, _)| other == id));
    let mut out = Vec::new();
    for (id, keys) in &bindings {
        let edge = edges.entry(id.clone()).or_default();
        if !edge.update(keys.clone(), &pressed) {
            continue;
        }
        let covered = bindings.iter().any(|(_, other)| {
            other.len() > keys.len()
                && keys.iter().all(|k| other.contains(k))
                && other.iter().all(|&k| pressed(k))
        });
        if !covered {
            out.push(id.clone());
        }
    }
    out
}

#[cfg(windows)]
pub fn watch(alerts: Arc<AlertManager>, on_toggle: impl Fn() + Send + 'static) {
    use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

    std::thread::spawn(move || {
        let mut edges = HashMap::new();
        loop {
            std::thread::sleep(Duration::from_millis(30));
            // SAFETY: liest nur den Tastenzustand.
            let pressed = |key: u16| unsafe { GetAsyncKeyState(i32::from(key)) } < 0;
            for id in fired(&mut edges, alerts.hotkeys(), pressed) {
                if id.is_empty() {
                    on_toggle();
                } else {
                    alerts.speak_rule(&id);
                }
            }
        }
    });
}

#[cfg(not(windows))]
pub fn watch(_: Arc<AlertManager>, _: impl Fn() + Send + 'static) {}

#[cfg(test)]
mod tests {
    use super::{fired, Edge};
    use std::collections::HashMap;

    #[test]
    fn larger_combination_wins() {
        let bindings = vec![("a".to_string(), vec![116u16]), ("b".to_string(), vec![17, 116])];
        let mut edges = HashMap::new();
        let mut step = |held: &[u16]| fired(&mut edges, bindings.clone(), |k| held.contains(&k));
        assert!(step(&[]).is_empty());
        assert_eq!(step(&[17, 116]), ["b"]);
        assert!(step(&[]).is_empty());
        assert_eq!(step(&[116]), ["a"]);
    }

    #[test]
    fn fires_once_per_press_of_the_whole_combination() {
        let keys = vec![17u16, 112];
        let mut edge = Edge::default();
        let step = |edge: &mut Edge, held: &[u16]| edge.update(keys.clone(), |k| held.contains(&k));
        assert!(!step(&mut edge, &[]));
        assert!(!step(&mut edge, &[17]));
        assert!(step(&mut edge, &[17, 112]));
        assert!(!step(&mut edge, &[17, 112]));
        assert!(!step(&mut edge, &[]));
        assert!(step(&mut edge, &[112, 17]));
    }

    #[test]
    fn new_combination_held_down_does_not_fire() {
        let mut edge = Edge::default();
        assert!(!edge.update(vec![112], |_| true));
        assert!(!edge.update(vec![112], |_| true));
    }
}
