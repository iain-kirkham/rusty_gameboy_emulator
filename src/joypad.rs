//! Game Boy joypad (P1/JOYP) register.
//! Reference: <https://gbdev.io/pandocs/Joypad_Input.html>
//!
//! P1 (0xFF00) multiplexes 8 buttons onto 4 read-only, active-low bits:
//! bits 5/4 (written by the game) select which group of 4 is currently
//! readable - direction keys or action buttons - and bits 3-0 report that
//! group's state (0 = pressed). Bits 6/7 are unused and always read 1.

const SELECT_DIRECTION_BIT: u8 = 0x10; // bit 4: 0 = direction keys selected
const SELECT_ACTION_BIT: u8 = 0x20; // bit 5: 0 = action buttons selected
const SELECT_MASK: u8 = SELECT_DIRECTION_BIT | SELECT_ACTION_BIT;
const UNUSED_BITS: u8 = 0xC0; // bits 6-7, always read as 1

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Right,
    Left,
    Up,
    Down,
    A,
    B,
    Select,
    Start,
}

pub struct Joypad {
    select: u8, // raw bits 5/4 as last written by the game
    // Each `true` means pressed. Direction and action buttons share the same
    // 4 output bit positions, so they're tracked separately.
    direction: [bool; 4], // Right, Left, Up, Down
    action: [bool; 4],    // A, B, Select, Start
}

impl Default for Joypad {
    fn default() -> Self {
        Self::new()
    }
}

impl Joypad {
    pub fn new() -> Self {
        Joypad {
            select: SELECT_MASK,
            direction: [false; 4],
            action: [false; 4],
        }
    }

    pub fn read(&self) -> u8 {
        let direction_selected = self.select & SELECT_DIRECTION_BIT == 0;
        let action_selected = self.select & SELECT_ACTION_BIT == 0;

        let mut pressed_bits = 0u8;
        if direction_selected {
            pressed_bits |= Self::pack(self.direction);
        }
        if action_selected {
            pressed_bits |= Self::pack(self.action);
        }
        // Neither group selected -> pressed_bits stays 0 -> all bits read
        // as "not pressed" (1), regardless of actual button state.

        UNUSED_BITS | self.select | (!pressed_bits & 0x0F)
    }

    pub fn write(&mut self, value: u8) {
        self.select = value & SELECT_MASK;
    }

    /// Update a button's pressed state. Returns `true` if this was a
    /// 0->1 transition (a new press), which is what should raise the
    /// joypad interrupt.
    pub fn set_button(&mut self, button: Button, pressed: bool) -> bool {
        let slot = match button {
            Button::Right => &mut self.direction[0],
            Button::Left => &mut self.direction[1],
            Button::Up => &mut self.direction[2],
            Button::Down => &mut self.direction[3],
            Button::A => &mut self.action[0],
            Button::B => &mut self.action[1],
            Button::Select => &mut self.action[2],
            Button::Start => &mut self.action[3],
        };

        let was_pressed = *slot;
        *slot = pressed;
        pressed && !was_pressed
    }

    /// Pack 4 button-pressed bools into bits 0-3 (index 0 = bit 0).
    fn pack(buttons: [bool; 4]) -> u8 {
        buttons
            .iter()
            .enumerate()
            .fold(0u8, |acc, (i, &pressed)| acc | ((pressed as u8) << i))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_buttons_pressed_reads_all_ones() {
        let mut joypad = Joypad::new();
        joypad.write(0x00); // select both groups
        assert_eq!(joypad.read() & 0x0F, 0x0F);
    }

    #[test]
    fn direction_group_reports_pressed_buttons_active_low() {
        let mut joypad = Joypad::new();
        joypad.set_button(Button::Right, true);
        joypad.set_button(Button::Down, true);

        joypad.write(SELECT_ACTION_BIT); // select direction keys only (bit 4 = 0)

        // Right (bit 0) and Down (bit 3) pressed -> those bits low, rest high.
        assert_eq!(joypad.read() & 0x0F, 0b0110);
    }

    #[test]
    fn action_group_reports_pressed_buttons_active_low() {
        let mut joypad = Joypad::new();
        joypad.set_button(Button::A, true);

        joypad.write(SELECT_DIRECTION_BIT); // select action buttons only (bit 5 = 0)

        assert_eq!(joypad.read() & 0x0F, 0b1110);
    }

    #[test]
    fn deselecting_both_groups_reads_all_ones_even_if_pressed() {
        let mut joypad = Joypad::new();
        joypad.set_button(Button::A, true);
        joypad.set_button(Button::Up, true);

        joypad.write(SELECT_MASK); // neither group selected

        assert_eq!(joypad.read() & 0x0F, 0x0F);
    }

    #[test]
    fn switching_selected_group_does_not_bleed_into_other_groups_bits() {
        let mut joypad = Joypad::new();
        joypad.set_button(Button::A, true); // action bit 0
        joypad.set_button(Button::Right, true); // direction bit 0 (different group)

        joypad.write(SELECT_ACTION_BIT); // direction group selected
        assert_eq!(joypad.read() & 0x0F, 0b1110); // only Right shows as pressed

        joypad.write(SELECT_DIRECTION_BIT); // action group selected
        assert_eq!(joypad.read() & 0x0F, 0b1110); // only A shows as pressed
    }

    #[test]
    fn unused_bits_always_read_as_one() {
        let joypad = Joypad::new();
        assert_eq!(joypad.read() & UNUSED_BITS, UNUSED_BITS);
    }

    #[test]
    fn select_bits_are_readable_back() {
        let mut joypad = Joypad::new();
        joypad.write(SELECT_DIRECTION_BIT);
        assert_eq!(joypad.read() & SELECT_MASK, SELECT_DIRECTION_BIT);
    }

    #[test]
    fn write_ignores_lower_bits() {
        let mut joypad = Joypad::new();
        joypad.write(0xFF);
        // Only bits 5/4 are storable; the rest must not affect select state.
        assert_eq!(joypad.select, SELECT_MASK);
    }

    #[test]
    fn set_button_reports_press_only_on_rising_edge() {
        let mut joypad = Joypad::new();
        assert!(joypad.set_button(Button::Start, true)); // 0 -> 1: a new press
        assert!(!joypad.set_button(Button::Start, true)); // still held: no new press
        assert!(!joypad.set_button(Button::Start, false)); // release: not a press
        assert!(joypad.set_button(Button::Start, true)); // pressed again: new press
    }
}
