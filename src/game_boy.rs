//! The complete emulated console.
//!
//! [`GameBoy`] owns the CPU (and, through it, the memory bus and every
//! peripheral) and keeps them in time with each other. Host concerns such as
//! windows, logging, real-time pacing and deciding when to stop belong to its
//! callers.

use crate::cpu::{CpuTraceState, CPU};

/// Number of T-cycles in one frame: 154 lines of 456 T-cycles each.
pub(crate) const CYCLES_PER_FRAME: u64 = 70224;

/// What happened during one [`GameBoy::step`].
pub struct StepResult {
    /// T-cycles consumed by this step.
    pub t_cycles: u16,
    /// CPU state from just before the opcode ran. `None` if no opcode ran,
    /// because the CPU was halted or servicing an interrupt.
    pub trace: Option<CpuTraceState>,
    /// True if a frame ended during this step.
    pub frame_finished: bool,
}

pub struct GameBoy {
    cpu: CPU,
    cycles_since_frame: u64,
}

impl GameBoy {
    pub fn new(rom_data: Vec<u8>) -> Self {
        GameBoy {
            cpu: CPU::new(rom_data),
            cycles_since_frame: 0,
        }
    }

    /// Run one CPU step, then advance the hardware by the same amount of time.
    ///
    /// The timer and PPU are ticked once per T-cycle, including while the CPU
    /// is halted: that is what lets their interrupts wake it.
    ///
    /// A frame ends at V-Blank, or after a full frame of T-cycles (70224) without
    /// one, so a game that switches the LCD off still produces frames.
    pub fn step(&mut self) -> StepResult {
        let t_cycles = self.cpu.step();

        let mut vblank = false;
        for _ in 0..t_cycles {
            self.cpu.bus.tick_timer();
            vblank |= self.cpu.bus.tick_ppu(1);
        }

        self.cycles_since_frame += u64::from(t_cycles);
        let frame_finished = vblank || self.cycles_since_frame >= CYCLES_PER_FRAME;
        if frame_finished {
            self.cycles_since_frame = 0;
        }

        StepResult {
            t_cycles,
            trace: self.cpu.take_last_trace(),
            frame_finished,
        }
    }

    /// Take the bytes sent over the serial port since the last call, leaving
    /// none pending.
    pub fn take_serial_output(&mut self) -> Vec<u8> {
        self.cpu.bus.take_serial_output()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interrupts::Interrupt;

    /// `JR -2`: jumps to itself forever, 12 T-cycles at a time.
    const LOOP_FOREVER: [u8; 2] = [0x18, 0xFE];
    const HALT: u8 = 0x76;

    fn game_boy_with_program(program: &[u8]) -> GameBoy {
        let mut rom = vec![0u8; 0x200];
        rom[0x100..0x100 + program.len()].copy_from_slice(program);
        GameBoy::new(rom)
    }

    /// Step until a frame ends, returning the T-cycles it took.
    fn cycles_until_frame_end(game_boy: &mut GameBoy) -> u64 {
        let mut cycles = 0;
        while cycles < CYCLES_PER_FRAME * 2 {
            let result = game_boy.step();
            cycles += u64::from(result.t_cycles);
            if result.frame_finished {
                return cycles;
            }
        }
        panic!("no frame finished within {cycles} T-cycles");
    }

    #[test]
    fn frames_end_at_vblank() {
        let mut game_boy = game_boy_with_program(&LOOP_FOREVER);

        // The first frame starts at line 0, so it is only 144 lines long.
        assert_eq!(cycles_until_frame_end(&mut game_boy), 144 * 456);
        // Later frames run from one V-Blank to the next.
        assert_eq!(cycles_until_frame_end(&mut game_boy), CYCLES_PER_FRAME);
        assert_eq!(cycles_until_frame_end(&mut game_boy), CYCLES_PER_FRAME);
    }

    #[test]
    fn frame_ends_without_vblank_after_a_full_frame_of_cycles() {
        let mut game_boy = game_boy_with_program(&LOOP_FOREVER);
        let mut cycles = 0;
        while cycles < CYCLES_PER_FRAME / 2 {
            cycles += u64::from(game_boy.step().t_cycles);
        }

        // Switching the LCD off sends the PPU back to line 0, which puts the
        // next V-Blank more than a frame after this frame began.
        game_boy.cpu.bus.write_byte(0xFF40, 0x11);

        cycles += cycles_until_frame_end(&mut game_boy);
        assert_eq!(cycles, CYCLES_PER_FRAME);
    }

    #[test]
    fn timer_wakes_a_halted_cpu() {
        let mut game_boy = game_boy_with_program(&[HALT, LOOP_FOREVER[0], LOOP_FOREVER[1]]);
        let bus = &mut game_boy.cpu.bus;
        bus.write_byte(0xFFFF, Interrupt::Timer.bit_mask());
        bus.write_byte(0xFF05, 0xFF); // TIMA: overflows on its next increment
        bus.write_byte(0xFF07, 0x05); // TAC: enabled, fastest rate

        assert!(game_boy.step().trace.is_some()); // HALT itself
        assert!(game_boy.step().trace.is_none()); // halted

        let woke = (0..10).any(|_| game_boy.step().trace.is_some());
        assert!(woke, "timer interrupt never woke the CPU");
    }

    #[test]
    fn serial_output_is_taken_only_once() {
        // LD A,'H'; LDH (SB),A; LD A,0x81; LDH (SC),A; then the same for 'i'.
        let mut game_boy = game_boy_with_program(&[
            0x3E, b'H', 0xE0, 0x01, 0x3E, 0x81, 0xE0, 0x02, //
            0x3E, b'i', 0xE0, 0x01, 0x3E, 0x81, 0xE0, 0x02,
        ]);
        assert!(game_boy.take_serial_output().is_empty());

        for _ in 0..8 {
            game_boy.step();
        }

        assert_eq!(game_boy.take_serial_output(), b"Hi");
        assert!(game_boy.take_serial_output().is_empty());
    }
}
