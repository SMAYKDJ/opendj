//! The APC Key 25 mk2's ◀ / ▶ buttons, when mapped to the browser's
//! `[Library],BrowseLeft` / `BrowseRight`, light up to say what they do in
//! the column the browse knob is in (`[Library],browse_column`, which the
//! app publishes: 0 sources, 1 folders, 2 tracks):
//!
//! - in the tracks, both lit (load on deck 1 / deck 2);
//! - in the folders, both blinking (out of / into the folder);
//! - in the sources, ▶ blinking (opens the source), ◀ dark.
//!
//! The SHIFT button has no LED, so while it is held the two show where a
//! column move can go instead: lit when there is a column that way.
//!
//! These are single-colour buttons: velocity 0 off, 1 on, 2 blinking.

use opendj_control::{ControlHandle, ControlRegistry};

use crate::mapping::Mapping;

const OFF: u8 = 0;
const ON: u8 = 1;
const BLINK: u8 = 2;

/// The velocity for a button (`right` or ◀) in `column`, with SHIFT held or not.
pub fn velocity(column: u8, right: bool, shift: bool) -> u8 {
    match (shift, column, right) {
        (true, c, false) => if c > 0 { ON } else { OFF },
        (true, c, true) => if c < 2 { ON } else { OFF },
        (false, 2, _) => ON,
        (false, 1, _) => BLINK,
        (false, _, true) => BLINK,
        (false, _, false) => OFF,
    }
}

#[derive(Default)]
pub struct NavLights {
    /// The notes mapped to ◀ (false) and ▶ (true), off the shift layer.
    notes: Vec<(u8, bool)>,
    column: Option<ControlHandle>,
    last: Vec<Option<u8>>,
}

impl NavLights {
    /// None when the mapping doesn't use BrowseLeft / BrowseRight.
    pub fn of(mapping: &Mapping) -> Option<Self> {
        let mut notes: Vec<(u8, bool)> = mapping
            .inputs
            .iter()
            .filter(|((status, _), _)| status & 0xF0 == 0x90)
            .flat_map(|(&(_, note), list)| {
                list.iter().filter_map(move |i| {
                    if i.group != "[Library]" || !i.layer.is_empty() || i.action.is_some() {
                        return None;
                    }
                    match i.key.as_str() {
                        "BrowseLeft" => Some((note, false)),
                        "BrowseRight" => Some((note, true)),
                        _ => None,
                    }
                })
            })
            .collect();
        notes.sort();
        notes.dedup();
        (!notes.is_empty()).then(|| NavLights {
            last: vec![None; notes.len()],
            notes,
            column: None,
        })
    }

    /// The notes these lights own, so the mapping's own LEDs leave them be.
    pub fn takes(&self, status: u8, note: u8) -> bool {
        status & 0xF0 == 0x90 && self.notes.iter().any(|&(n, _)| n == note)
    }

    pub fn resend(&mut self) {
        self.last.iter_mut().for_each(|l| *l = None);
    }

    pub fn poll(&mut self, registry: &ControlRegistry, shift: bool, sent: &mut Vec<Vec<u8>>) {
        if self.column.is_none() {
            self.column = registry.get("[Library]", "browse_column");
        }
        let Some(column) = &self.column else { return };
        let column = column.get().round().clamp(0.0, 2.0) as u8;
        for (i, &(note, right)) in self.notes.iter().enumerate() {
            let v = velocity(column, right, shift);
            if self.last[i] != Some(v) {
                self.last[i] = Some(v);
                sent.push(vec![0x90, note, v]);
            }
        }
    }

    /// Dark, for shutting down.
    pub fn dark(&self) -> Vec<Vec<u8>> {
        self.notes.iter().map(|&(n, _)| vec![0x90, n, OFF]).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_what_the_buttons_do() {
        // Tracks: load, both lit.
        assert_eq!((velocity(2, false, false), velocity(2, true, false)), (ON, ON));
        // Folders: out of / into, blinking.
        assert_eq!((velocity(1, false, false), velocity(1, true, false)), (BLINK, BLINK));
        // Sources: only ▶ opens.
        assert_eq!((velocity(0, false, false), velocity(0, true, false)), (OFF, BLINK));
        // SHIFT: where a column move can go.
        assert_eq!((velocity(0, false, true), velocity(0, true, true)), (OFF, ON));
        assert_eq!((velocity(2, false, true), velocity(2, true, true)), (ON, OFF));
    }
}
