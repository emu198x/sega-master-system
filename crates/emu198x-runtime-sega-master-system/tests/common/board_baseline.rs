//! Original version-10 states still load, and carry on with the frames and audio
//! that version recorded.
use emu198x_runtime_sega_master_system_class::{SmsModel, SmsRuntime};
use emu198x_shell::{
    AudioPacket, AudioSink, CapturedFrame, FramePacket, FrameSink, HostIo, MachineCore,
    MachineError, NullTraceSink,
};
use std::{error::Error, path::Path};
#[derive(Default)]
struct Frames(Vec<CapturedFrame>);
impl FrameSink for Frames {
    fn push_frame(&mut self, p: FramePacket<'_>) -> Result<(), MachineError> {
        self.0.push(CapturedFrame::from_packet(p));
        Ok(())
    }
}
#[derive(Default)]
struct Audio {
    bits: Vec<u8>,
    /// Only the Game Gear has one.
    right: Vec<f32>,
}
impl AudioSink for Audio {
    fn push_audio(&mut self, p: AudioPacket<'_>) -> Result<(), MachineError> {
        for frame in p.samples.chunks_exact(p.channels.into()) {
            self.bits.extend(frame[0].to_bits().to_le_bytes());
            self.right.extend(&frame[1..]);
        }
        Ok(())
    }
}
fn cartridge(gg: bool) -> Vec<u8> {
    let name = if gg {
        "game-gear.gg"
    } else {
        "master-system.sms"
    };
    let original = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../test-data/sega/synthetic-cart")
            .join(name),
    )
    .expect("project cartridge");
    // Own guest instructions set a PSG tone, asymmetric GG stereo and a
    // keyed-on YM2413 channel where the board has the built-in chip.
    let mut code = vec![0xF3];
    for (port, value) in [
        (0x7F, 0x87),
        (0x7F, 0x12),
        (0x7F, 0x90),
        (0x06, 0x10),
        (0xF2, 1),
        (0xF0, 0x30),
        (0xF1, 0x10),
        (0xF0, 0x10),
        (0xF1, 0xA7),
        (0xF0, 0x20),
        (0xF1, 0x15),
    ] {
        code.extend([0x3E, value, 0xD3, port]);
    }
    code.extend(original);
    code.truncate(32768);
    code
}
/// Compares two states, but for the noise generator. The states were frozen when the
/// SN76489's fixed noise rates were nearly twice too fast (emu198x/emu198x#211),
/// so its counter, shift register and levels have moved on by a different
/// amount since. They are saved side by side, in five bytes at most.
fn identical_but_noise(actual: &[u8], expected: &[u8], what: &str) {
    let same = |(a, b): &(&u8, &u8)| a == b;
    let before = actual.iter().zip(expected).take_while(same).count();
    let after = (actual[before..].iter().rev())
        .zip(expected[before..].iter().rev())
        .take_while(same)
        .count();
    let changed = actual.len().max(expected.len()) - before - after;
    assert!(changed <= 5, "{what}: {changed} bytes differ from {before}");
}
/// Every frame, and the audio.
type Continuation = (Vec<u8>, Audio);
fn continued<M: SmsModel>(r: &mut SmsRuntime<M>) -> Result<Continuation, Box<dyn Error>> {
    let mut frames = Frames::default();
    let mut audio = Audio::default();
    let mut trace = NullTraceSink;
    for _ in 0..3 {
        let result = r.run_frame(&mut HostIo {
            input_events: &[],
            frame_sink: &mut frames,
            audio_sink: &mut audio,
            trace_sink: &mut trace,
        })?;
        assert_eq!(
            result.stop_reason,
            emu198x_shell::StopReason::ReachedTarget,
            "one real native boundary"
        );
    }
    assert_eq!(frames.0.len(), 3);
    assert!(!audio.bits.is_empty());
    Ok((postcard::to_allocvec(&frames.0)?, audio))
}
fn exercise<M: SmsModel>(model: M, gg: bool, root: &Path) -> Result<(), Box<dyn Error>> {
    let id = model.model_id();
    let mut r = SmsRuntime::new(model, cartridge(gg));
    let _ = continued(&mut r)?;
    let m = r.machine_mut().expect("machine");
    // Exercise live mapper/SRAM/controller state without changing immutable media.
    m.poke(0xFFFC, 8);
    m.poke(0x8000, 0x57);
    m.poke(0xBFFF, 0xA3);
    m.poke(0xFFFC, 12);
    m.poke(0x8000, 0x91);
    m.poke(0xFFFD, 0);
    m.set_port_dc(0xEE);
    m.set_port_dd(0xFD);
    m.set_gg_start(0x7F);
    m.set_light_phaser_aim(0, Some((42, 67)));
    m.set_light_phaser_trigger(0, true);
    // Drain prior host output before the snapshot; never count it twice.
    let _ = m.take_audio_buffer();
    let initial = r.snapshot()?;
    let file = |suffix| std::fs::read(root.join(format!("{id}.{suffix}")));
    let restore = |bytes: &[u8]| -> Result<SmsRuntime<M>, MachineError> {
        let mut runtime = SmsRuntime::blank(model);
        runtime.restore(bytes)?;
        Ok(runtime)
    };

    let mut current = restore(&initial)?;
    assert_eq!(current.snapshot()?, initial, "{id}: live bytes");
    let v10 = file("state")?;
    let mut original = restore(&v10)?;
    // Version 11 said after that whether there was a stereo mix.
    let mut v11 = v10;
    v11[0] = 11;
    v11.push(0);
    assert!(
        restore(&v11)?.snapshot()? == original.snapshot()?,
        "{id}: version 11"
    );
    let runs = [
        ("live", &mut r),
        ("restored", &mut current),
        ("v10", &mut original),
    ];
    for (name, runtime) in runs {
        let (frames, audio) = continued(runtime)?;
        assert!(frames == file("frames")?, "{id}: {name} frames differ");
        // The cartridge pans its one tone left, so a Game Gear's left side is
        // what version 10 recorded in mono.
        assert!(audio.bits == file("audio")?, "{id}: {name} audio differs");
        assert_eq!(!audio.right.is_empty(), gg, "{id}: {name} stereo");
        if gg && name != "v10" {
            assert!(audio.right.iter().all(|&s| s.abs() < 0.01), "{id}: {name}");
        }
    }

    // The version-10 state from after those frames leads to the same place.
    // It has no record of the Game Gear's right side.
    if !gg {
        let mut after = restore(&file("after.state")?)?;
        continued(&mut after)?;
        continued(&mut r)?;
        identical_but_noise(&after.snapshot()?, &r.snapshot()?, id);
    }
    Ok(())
}
pub fn all(root: &Path) -> Result<(), Box<dyn Error>> {
    for model in emu198x_runtime_sega_master_system::Model::ALL {
        exercise(model, false, root)?;
    }
    exercise(emu198x_runtime_sega_game_gear::Model::GameGear, true, root)
}
