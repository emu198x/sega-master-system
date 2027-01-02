//! Sega's Paddle Control, HPD-200, sold in Japan in 1987.
//!
//! The paddle turns its knob into a number from 0, fully anticlockwise, to 255,
//! fully clockwise. It has no selection input: it sends the two halves of the
//! number in turn on the direction lines, for ever, and says on TR which half
//! is there. Both its buttons are on TL (SMS Power!, *Paddle Control*).
//!
//! It uses neither TH nor port `$3F`, so it works the same way on every
//! console. Paddle games do not. On a console they take for an export one they
//! look for a paddle that lets TH choose the half, which Sega never sold.

use serde::{Deserialize, Serialize};

/// Microseconds from one sample of the knob to the next, and for how many of
/// them TR is high. Measured from a logic analyser capture of an HPD-200
/// (raphnet, *Sega Master System paddle*, capture of 16 August 2022): TR is
/// high for 55.5 and rises every 123. The data lines there move 10 to 25
/// microseconds before TR does, which is not modelled: a game that waits for TR
/// to change sees the same number either way.
const SAMPLE_US: u32 = 123;
const TR_HIGH_US: u32 = 55;

/// A Paddle Control: where its knob is, and whether a button is held.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaddleControl {
    position: u8,
    pressed: bool,
    /// The sample during which the knob last moved, and where it was before.
    /// The paddle is still sending that sample, so both halves come from it.
    sending: Option<(u64, u8)>,
}

impl Default for PaddleControl {
    /// Centred, with no button held.
    fn default() -> Self {
        Self::new(0x80, false)
    }
}

impl PaddleControl {
    /// A paddle with its knob at `position`: 0 is fully anticlockwise, 255
    /// fully clockwise.
    #[must_use]
    pub const fn new(position: u8, pressed: bool) -> Self {
        Self {
            position,
            pressed,
            sending: None,
        }
    }

    /// Where the knob is.
    #[must_use]
    pub const fn position(&self) -> u8 {
        self.position
    }

    /// Whether a button is held.
    #[must_use]
    pub const fn pressed(&self) -> bool {
        self.pressed
    }

    pub(crate) fn set_pressed(&mut self, pressed: bool) {
        self.pressed = pressed;
    }

    /// Turn the knob at `tstates` on a Z80 clock of `clock_hz`. The paddle
    /// sends the new position from its next sample on.
    pub(crate) fn turn(&mut self, position: u8, tstates: u64, clock_hz: u32) {
        let (sample, _) = phase(tstates, clock_hz);
        if self.sending.is_none_or(|(sending, _)| sending != sample) {
            self.sending = Some((sample, self.position));
        }
        self.position = position;
    }

    /// The port's six lines at `tstates`, in a pad's order: up, down, left,
    /// right, TL, TR.
    pub(crate) fn lines(&self, tstates: u64, clock_hz: u32) -> u8 {
        let (sample, tr) = phase(tstates, clock_hz);
        let position = match self.sending {
            Some((sending, before)) if sending == sample => before,
            _ => self.position,
        };
        let half = if tr { position >> 4 } else { position & 0x0F };
        half | u8::from(!self.pressed) << 4 | u8::from(tr) << 5
    }
}

/// Which sample the paddle is sending, and whether TR is high. The low half
/// goes first, with TR low.
fn phase(tstates: u64, clock_hz: u32) -> (u64, bool) {
    let length = |us: u32| u64::from(clock_hz / 1000 * us / 1000);
    let sample = length(SAMPLE_US);
    (
        tstates / sample,
        tstates % sample >= sample - length(TR_HIGH_US),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const CLOCK: u32 = 3_579_545;

    fn halves(paddle: &PaddleControl, sample: u64) -> [u8; 2] {
        // Well inside each half of a 440 T-state sample.
        [100, 350].map(|at| paddle.lines(sample * 440 + at, CLOCK))
    }

    #[test]
    fn sends_the_low_half_with_tr_low_and_the_high_half_with_tr_high() {
        for position in 0..=255 {
            let paddle = PaddleControl::new(position, false);
            let [low, high] = halves(&paddle, 7);
            assert_eq!(low, 0x10 | position & 0x0F);
            assert_eq!(high, 0x30 | position >> 4);
        }
        assert_eq!(halves(&PaddleControl::new(0xA5, true), 0), [0x05, 0x2A]);
    }

    #[test]
    fn tr_keeps_the_measured_time_on_either_clock() {
        for (clock, expected) in [(3_579_545, 8130), (3_546_893, 8130)] {
            let paddle = PaddleControl::default();
            let tr: Vec<bool> = (0..u64::from(clock))
                .map(|at| paddle.lines(at, clock) & 0x20 != 0)
                .collect();
            let rises = tr.windows(2).filter(|pair| pair == &[false, true]).count();
            assert!(rises.abs_diff(expected) < 30, "{rises} samples a second");
            let high = tr.iter().filter(|&&high| high).count() * 100 / tr.len();
            assert_eq!(high, 44, "percent of the time that TR is high");
        }
    }

    /// Turning from $1F to $20 must never read as $10 or $2F.
    #[test]
    fn a_turn_waits_for_the_next_sample() {
        let mut paddle = PaddleControl::new(0x1F, false);
        paddle.turn(0x77, 3 * 440 + 10, CLOCK);
        paddle.turn(0x20, 3 * 440 + 200, CLOCK);
        assert_eq!(halves(&paddle, 3), [0x1F, 0x31]);
        assert_eq!(halves(&paddle, 4), [0x10, 0x32]);
    }
}
