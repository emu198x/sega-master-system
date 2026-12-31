//! Port `$06` pans the Game Gear's sound, from the guest's `OUT` to the packets
//! the host receives.

use emu198x_runtime_sega_game_gear::{Model, SmsRuntime};
use emu198x_shell::{
    AudioPacket, AudioSink, HostIo, MachineCore, MachineError, NullFrameSink, NullTraceSink,
};

#[derive(Default)]
struct Heard {
    left: Vec<f32>,
    right: Vec<f32>,
}

impl AudioSink for Heard {
    fn push_audio(&mut self, packet: AudioPacket<'_>) -> Result<(), MachineError> {
        assert_eq!(packet.channels, 2);
        for pair in packet.samples.as_chunks::<2>().0 {
            self.left.push(pair[0]);
            self.right.push(pair[1]);
        }
        Ok(())
    }
}

/// Plays tone 0 with one panning value, and changes to another during the
/// third frame.
fn playing(first: u8, then: u8) -> SmsRuntime {
    let mut rom = vec![0; 0x8000];
    let program = [
        0xF3, // DI
        0x3E, 0x8E, 0xD3, 0x7F, // tone 0 period, low bits
        0x3E, 0x07, 0xD3, 0x7F, // and high bits
        0x3E, 0x90, 0xD3, 0x7F, // full volume
        0x3E, first, 0xD3, 0x06, // panning
        0x11, 0x00, 0x18, // LD DE,$1800
        0x1B, 0x7A, 0xB3, 0x20, 0xFB, // DEC DE, and loop until it is 0
        0x3E, then, 0xD3, 0x06, // panning
        0x18, 0xFE, // stop here
    ];
    rom[..program.len()].copy_from_slice(&program);
    let mut runtime = emu198x_runtime_sega_game_gear::blank(Model::GameGear);
    runtime.insert_cartridge(rom);
    runtime
}

fn hear(runtime: &mut SmsRuntime, frames: usize) -> Heard {
    let mut heard = Heard::default();
    for _ in 0..frames {
        runtime
            .run_frame(&mut HostIo {
                input_events: &[],
                frame_sink: &mut NullFrameSink,
                audio_sink: &mut heard,
                trace_sink: &mut NullTraceSink,
            })
            .expect("runs");
    }
    heard
}

fn loud(samples: &[f32]) -> bool {
    samples.iter().any(|&sample| sample != 0.0)
}

#[test]
fn each_side_plays_only_what_is_sent_to_it() {
    for (panning, left, right) in [
        (0xFF, true, true),
        (0x10, true, false),
        (0x01, false, true),
        (0xEE, false, false),
    ] {
        // Skip the first frame: the tone starts before the first panning write.
        let mut runtime = playing(panning, panning);
        hear(&mut runtime, 40);
        let heard = hear(&mut runtime, 5);
        let peak = |samples: &[f32]| samples.iter().fold(0.0_f32, |max, s| max.max(s.abs()));
        assert_eq!(peak(&heard.left) > 0.05, left, "left, ${panning:02X}");
        assert_eq!(peak(&heard.right) > 0.05, right, "right, ${panning:02X}");
    }
}

#[test]
fn a_change_of_panning_is_heard_from_when_it_was_made() {
    let mut runtime = playing(0x11, 0x10);
    let heard = hear(&mut runtime, 10);
    // The delay loop ends 26 x $1800 T-states in, at 3.58 MHz: 2,142 samples.
    let change = 2_142;
    assert_eq!(heard.left[..change], heard.right[..change]);
    assert!(loud(&heard.left[..change]));
    assert_ne!(heard.left[change..], heard.right[change..]);
}

#[test]
fn a_saved_state_carries_on_in_stereo() {
    let mut original = playing(0x11, 0x10);
    hear(&mut original, 5);
    let saved = original.snapshot().expect("saves");
    let mut restored = emu198x_runtime_sega_game_gear::blank(Model::GameGear);
    restored.restore(&saved).expect("loads");
    // Version 11 holds the same things.
    let mut version_11 = saved.clone();
    version_11[0] = 11;
    let mut older = emu198x_runtime_sega_game_gear::blank(Model::GameGear);
    older.restore(&version_11).expect("loads");
    assert_eq!(older.snapshot().expect("saves"), saved);
    let (a, b) = (hear(&mut original, 5), hear(&mut restored, 5));
    assert_eq!((a.left, a.right), (b.left, b.right));
}

/// Version 10 had no stereo mix. It carries on from the mono one, which is the
/// same thing until a game changes the panning.
#[test]
fn a_version_10_state_carries_on_from_mono() {
    let mut original = playing(0xFF, 0xFF);
    hear(&mut original, 5);
    let mut saved = original.snapshot().expect("saves");
    assert_eq!(saved[0], 12);
    saved[0] = 10;
    let mut restored = emu198x_runtime_sega_game_gear::blank(Model::GameGear);
    restored.restore(&saved).expect("loads");
    let (a, b) = (hear(&mut original, 5), hear(&mut restored, 5));
    assert!(loud(&a.left));
    assert_eq!((a.left, a.right), (b.left, b.right));
}
