//! Tastenkürzel für die Sprachansage. Die Tasten werden nur abgefragt, nicht
//! reserviert: Sie wirken auch, wenn Star Citizen im Vordergrund ist, und das
//! Spiel bekommt sie weiterhin.

use crate::alerts::AlertManager;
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

#[cfg(windows)]
pub fn watch(alerts: Arc<AlertManager>, on_press: impl Fn() + Send + 'static) {
    use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

    std::thread::spawn(move || {
        let mut edge = Edge::default();
        loop {
            std::thread::sleep(Duration::from_millis(30));
            // SAFETY: liest nur den Tastenzustand.
            let pressed = |key: u16| unsafe { GetAsyncKeyState(i32::from(key)) } < 0;
            if edge.update(alerts.hotkey(), pressed) {
                on_press();
            }
        }
    });
}

#[cfg(not(windows))]
pub fn watch(_: Arc<AlertManager>, _: impl Fn() + Send + 'static) {}

#[cfg(test)]
mod tests {
    use super::Edge;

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
