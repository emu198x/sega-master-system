//! A cartridge that puts the console into its Master System mode still shows
//! on the 160x144 LCD, to the host and to anyone who asks, and through a save
//! and a reset.

use emu198x_runtime_sega_game_gear::{Model, SmsRuntime, SmsSessionQueryProvider};
use emu198x_shell::{
    FramePacket, FrameSink, HostIo, MachineCore, MachineError, NullAudioSink, NullTraceSink,
    ResetKind, SessionQueryProvider,
};

/// Nothing but `JR -2` and four bytes that give it the CRC-32 of The Excellent
/// Dizzy Collection, `$AA140C9C`. The console goes by that alone.
fn cartridge() -> Vec<u8> {
    let mut rom = vec![0; 0x8000];
    rom[..2].copy_from_slice(&[0x18, 0xFE]);
    rom[0x7FFC..].copy_from_slice(&[0x4C, 0xC6, 0xEE, 0x7B]);
    rom
}

#[derive(Default)]
struct Shown(Vec<(u32, u32, usize)>);

impl FrameSink for Shown {
    fn push_frame(&mut self, frame: FramePacket<'_>) -> Result<(), MachineError> {
        self.0.push((frame.width, frame.height, frame.pixels.len()));
        Ok(())
    }
}

fn check(runtime: &mut SmsRuntime, when: &str) {
    let mut shown = Shown::default();
    runtime
        .run_frame(&mut HostIo {
            input_events: &[],
            frame_sink: &mut shown,
            audio_sink: &mut NullAudioSink,
            trace_sink: &mut NullTraceSink,
        })
        .expect("runs");
    assert_eq!(shown.0, [(160, 144, 160 * 144 * 4)], "{when}");

    let machine = runtime.machine().expect("a cartridge is in");
    assert!(!machine.vdp().is_game_gear(), "{when}");
    for (path, expected) in [
        ("vdp.framebuffer_width", 160),
        ("vdp.framebuffer_height", 144),
    ] {
        let answer = SmsSessionQueryProvider.query(runtime, path);
        let answer = answer.expect("no error").expect("a known path");
        assert_eq!(answer.value, expected, "{when}: {path}");
    }
}

#[test]
fn the_picture_is_the_lcds() {
    let mut runtime = emu198x_runtime_sega_game_gear::with_cartridge(Model::GameGear, cartridge());
    check(&mut runtime, "from power-on");

    let state = runtime.snapshot().expect("saves");
    let mut loaded = emu198x_runtime_sega_game_gear::blank(Model::GameGear);
    loaded.restore(&state).expect("loads");
    check(&mut loaded, "after a load");

    loaded.reset(ResetKind::Hard);
    check(&mut loaded, "after a reset");
}
