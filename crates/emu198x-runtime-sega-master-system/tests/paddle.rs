//! The Paddle Control (emu198x/emu198x#221), from host input to what a program
//! reads.

use emu198x_runtime_sega_master_system::{Model, PaddleControl, SmsRuntime, blank, with_cartridge};
use emu198x_shell::{
    FamilyRuntime, FirmwareSet, HostIo, InputEvent, MachineCore, NullAudioSink, NullFrameSink,
    NullTraceSink, ResetKind,
};

/// Where the program leaves each port's knob and button.
const KNOBS: [u16; 2] = [0xC000, 0xC002];
const BUTTONS: [u16; 2] = [0xC001, 0xC003];

/// Reads both paddles for ever, as SMS Power!'s *Paddle Control* page says to:
/// wait for TR to go low and take the low half, then wait for it to go high and
/// take the high half.
fn reader() -> Vec<u8> {
    let mut rom = vec![0; 0x8000];
    let program = [
        0xF3, 0x31, 0xF0, 0xDF, // DI : LD SP,$DFF0
        // Port 1, all on $DC. TR is bit 5.
        0xDB, 0xDC, 0xCB, 0x6F, 0x28, 0xFA, // IN A,($DC) : BIT 5,A : JR Z,-6
        0xDB, 0xDC, 0xCB, 0x6F, 0x20, 0xFA, // IN A,($DC) : BIT 5,A : JR NZ,-6
        0xE6, 0x0F, 0x4F, // AND $0F : LD C,A
        0xDB, 0xDC, 0xCB, 0x6F, 0x28, 0xFA, // wait for TR high again
        0x47, 0xE6, 0x0F, 0x07, 0x07, 0x07, 0x07, // LD B,A : AND $0F : RLCA x4
        0xB1, 0x32, 0x00, 0xC0, // OR C : LD ($C000),A
        0x78, 0xE6, 0x10, 0x32, 0x01, 0xC0, // LD A,B : AND $10 : LD ($C001),A
        // Port 2, across $DC and $DD. TR is $DD bit 3.
        0xDB, 0xDD, 0xCB, 0x5F, 0x28, 0xFA, // wait for TR high
        0xDB, 0xDD, 0xCB, 0x5F, 0x20, 0xFA, // wait for TR low
        0xCD, 0x00, 0x01, 0x4F, // CALL half : LD C,A
        0xDB, 0xDD, 0xCB, 0x5F, 0x28, 0xFA, // wait for TR high
        0xCD, 0x00, 0x01, 0x07, 0x07, 0x07, 0x07, // CALL half : RLCA x4
        0xB1, 0x32, 0x02, 0xC0, // OR C : LD ($C002),A
        0xDB, 0xDD, 0xE6, 0x04, 0x32, 0x03, 0xC0, // the button, $DD bit 2
        0xC3, 0x04, 0x00, // JP $0004
    ];
    rom[..program.len()].copy_from_slice(&program);
    // half: port 2's four direction lines, from $DC bits 6-7 and $DD bits 0-1.
    let half = [
        0xDB, 0xDC, 0x07, 0x07, 0xE6, 0x03, 0x47, // IN : RLCA x2 : AND 3 : LD B,A
        0xDB, 0xDD, 0xE6, 0x03, 0x87, 0x87, 0xB0, 0xC9, // IN : AND 3 : x4 : OR B : RET
    ];
    rom[0x100..0x100 + half.len()].copy_from_slice(&half);
    rom
}

fn with_paddles(model: Model) -> SmsRuntime {
    let mut runtime = with_cartridge(model, reader());
    runtime.set_paddle_fitted(1, true);
    runtime.set_paddle_fitted(2, true);
    runtime
}

fn run(runtime: &mut SmsRuntime, input_events: &[InputEvent]) {
    for frame in 0..2 {
        runtime
            .run_frame(&mut HostIo {
                input_events: if frame == 0 { input_events } else { &[] },
                frame_sink: &mut NullFrameSink,
                audio_sink: &mut NullAudioSink,
                trace_sink: &mut NullTraceSink,
            })
            .expect("frame");
    }
}

fn peek(runtime: &SmsRuntime, address: u16) -> u8 {
    runtime.machine().expect("machine").peek(address)
}

fn axis(port: u8, value: i16) -> InputEvent {
    InputEvent::Axis {
        port,
        name: "x".into(),
        value,
    }
}

fn button(port: u8, name: &'static str, pressed: bool) -> InputEvent {
    InputEvent::Button {
        port,
        name: name.into(),
        pressed,
    }
}

/// An HPD-200 takes no orders from the console, so every model reads it alike.
#[test]
fn a_program_reads_the_whole_knob_on_every_model() {
    for model in Model::ALL {
        let mut runtime = with_paddles(model);
        run(&mut runtime, &[]);
        assert_eq!(KNOBS.map(|at| peek(&runtime, at)), [0x80; 2], "{model:?}");
        for (value, expected) in [(i16::MIN, 0), (-0x1234, 0x6D), (0, 0x80), (i16::MAX, 0xFF)] {
            for (index, port) in [1, 2].into_iter().enumerate() {
                run(&mut runtime, &[axis(port, value)]);
                assert_eq!(
                    peek(&runtime, KNOBS[index]),
                    expected,
                    "{model:?} {port} {value}"
                );
            }
        }
    }
}

#[test]
fn a_mouse_turns_the_knob_and_leaves_it_there_off_the_picture() {
    let mut runtime = with_paddles(Model::SmsJapanNtsc);
    for (at, expected) in [
        (Some((i16::MAX, 0)), 0xFF),
        (None, 0xFF),
        (Some((i16::MIN, i16::MAX)), 0),
        (Some((0, i16::MIN)), 0x80),
    ] {
        run(&mut runtime, &[InputEvent::Aim { port: 1, at }]);
        assert_eq!(peek(&runtime, KNOBS[0]), expected);
        let machine = runtime.machine().expect("machine");
        assert_eq!(machine.light_phaser_aim(1), None, "no gun is plugged in");
    }
    assert_eq!(peek(&runtime, KNOBS[1]), 0x80, "the other paddle");
}

/// The paddle has two buttons wired together.
#[test]
fn either_button_is_the_paddles() {
    let mut runtime = with_paddles(Model::SmsJapanNtsc);
    for (index, port) in [1, 2].into_iter().enumerate() {
        let down = |runtime: &SmsRuntime| peek(runtime, BUTTONS[index]) == 0;
        for name in ["button1", "button2", "south", "east", "trigger"] {
            run(&mut runtime, &[button(port, name, true)]);
            assert!(down(&runtime), "{port} {name}");
            run(&mut runtime, &[button(port, name, false)]);
            assert!(!down(&runtime), "{port} {name}");
        }
        run(
            &mut runtime,
            &[button(port, "button1", true), button(port, "button2", true)],
        );
        run(&mut runtime, &[button(port, "button1", false)]);
        assert!(down(&runtime), "the other is still held");
        run(&mut runtime, &[button(port, "button2", false)]);
        assert!(!down(&runtime));
    }
}

#[test]
fn a_console_has_pads_until_paddles_are_plugged_in() {
    let mut runtime = with_cartridge(Model::SmsJapanNtsc, reader());
    run(&mut runtime, &[axis(1, i16::MAX)]);
    let machine = runtime.machine().expect("machine");
    assert_eq!([1, 2].map(|port| machine.paddle(port)), [None; 2]);
    assert_eq!(machine.read_controller_port(1), 0xFF);

    runtime.set_paddle_fitted(1, true);
    assert_eq!(runtime.paddle(1), Some(PaddleControl::new(0xFF, false)));
    assert_eq!(runtime.paddle(2), None);
    runtime.set_paddle_fitted(1, false);
    let machine = runtime.machine().expect("machine");
    assert_eq!(machine.read_controller_port(1), 0xFF);
}

#[test]
fn paddles_stay_plugged_in() {
    let mut runtime = blank(Model::SmsNtsc);
    runtime.set_paddle_fitted(1, true);
    assert!(runtime.paddle(1).is_some(), "before there is a cartridge");
    runtime.insert_cartridge(reader());
    run(&mut runtime, &[axis(1, i16::MAX)]);
    runtime.reset(ResetKind::Hard);
    run(&mut runtime, &[]);
    assert_eq!(peek(&runtime, KNOBS[0]), 0xFF, "after a reset");
    let mut runtime = runtime
        .replacement(Model::SmsJapanNtsc, &FirmwareSet::new())
        .expect("another model");
    run(&mut runtime, &[]);
    assert_eq!(peek(&runtime, KNOBS[0]), 0xFF, "on another model");
}

#[test]
fn a_saved_state_carries_the_paddles() {
    let mut original = with_paddles(Model::SmsJapanNtsc);
    run(
        &mut original,
        &[
            axis(1, 0x2F00),
            axis(2, -0x3100),
            button(2, "button1", true),
        ],
    );
    // Turned, but the paddle is still sending its last sample.
    original
        .machine_mut()
        .expect("machine")
        .turn_paddle(1, 0x13);
    let saved = original.snapshot().expect("saves");
    assert_eq!(saved[0], 13);

    let mut restored = blank(Model::SmsJapanNtsc);
    restored.restore(&saved).expect("loads");
    assert!(restored.snapshot().expect("saves") == saved);
    for port in [1, 2] {
        assert_eq!(restored.paddle(port), original.paddle(port));
    }
    for runtime in [&mut original, &mut restored] {
        run(runtime, &[]);
        assert_eq!(KNOBS.map(|at| peek(runtime, at)), [0x13, 0x4F]);
        assert_eq!(peek(runtime, BUTTONS[1]), 0);
    }
    assert!(restored.snapshot().expect("saves") == original.snapshot().expect("saves"));
}

/// With pads the save is the one earlier releases write and read.
#[test]
fn a_console_with_pads_saves_as_before() {
    let mut runtime = with_cartridge(Model::SmsNtsc, reader());
    run(&mut runtime, &[]);
    let saved = runtime.snapshot().expect("saves");
    assert_eq!(saved[0], 12);

    // It says nothing about paddles, so those plugged in stay.
    let mut paddles = with_paddles(Model::SmsNtsc);
    run(&mut paddles, &[axis(1, i16::MAX)]);
    paddles.restore(&saved).expect("loads");
    run(&mut paddles, &[]);
    assert_eq!(peek(&paddles, KNOBS[0]), 0xFF);

    // And paddles that came with another save go with it.
    let other = paddles.snapshot().expect("saves");
    runtime.restore(&other).expect("loads");
    assert!(runtime.paddle(1).is_some());
    runtime.restore(&saved).expect("loads");
    assert_eq!(runtime.paddle(1), None);
}

/// Saves made before there were paddles, by the release that wrote version 10.
#[test]
fn an_older_state_loads_with_paddles_plugged_in() {
    for model in Model::ALL {
        let path = format!(
            "{}/../../test-data/sega/board-split-v10/{}.state",
            env!("CARGO_MANIFEST_DIR"),
            model.model_id()
        );
        let saved = std::fs::read(path).expect("state");
        let mut runtime = with_paddles(model);
        runtime.restore(&saved).expect("loads");
        assert_eq!(runtime.paddle(1), Some(PaddleControl::default()));
        runtime.set_paddle_fitted(1, false);
        runtime.set_paddle_fitted(2, false);
        let mut pads = blank(model);
        pads.restore(&saved).expect("loads");
        assert!(runtime.snapshot().expect("saves") == pads.snapshot().expect("saves"));
    }
}

#[test]
fn a_game_gear_has_nowhere_to_plug_one() {
    use emu198x_runtime_sega_game_gear::Model::GameGear;
    let mut runtime = emu198x_runtime_sega_game_gear::with_cartridge(GameGear, vec![0; 0x8000]);
    let before = runtime.snapshot().expect("saves");
    runtime.set_paddle_fitted(1, true);
    let machine = runtime.machine_mut().expect("machine");
    machine.set_paddle(1, Some(PaddleControl::default()));
    assert_eq!(runtime.paddle(1), None);
    assert!(runtime.snapshot().expect("saves") == before);
}

/// *Megumi Rescue* (Sega, 1988) moves its firefighters with the paddle. The
/// cartridge is 131072 bytes, CRC32 `29bc7fad`, and is not committed: set
/// EMU198X_SMS_MEGUMI_ROM to its path.
#[test]
#[ignore = "FIXTURE: needs Megumi Rescue at EMU198X_SMS_MEGUMI_ROM"]
fn megumi_rescues_firefighters_cross_the_whole_street() {
    /// The X of the trampoline's first sprite, in the sprite table's shadow.
    const TRAMPOLINE: u16 = 0xCB6D;
    let path = std::env::var_os("EMU198X_SMS_MEGUMI_ROM").expect("cartridge path");
    let rom = std::fs::read(path).expect("read cartridge");
    assert_eq!(rom.len(), 131_072, "size");
    for model in [Model::SmsJapanNtsc, Model::MarkIii] {
        let seen = [(i16::MIN, 0), (0, 85), (i16::MAX, 164)].map(|(value, expected)| {
            let mut runtime = with_cartridge(model, rom.clone());
            runtime.set_paddle_fitted(1, true);
            let mut frames = |count: u32, event: InputEvent| {
                run(&mut runtime, &[event]);
                for _ in 1..count / 2 {
                    run(&mut runtime, &[]);
                }
            };
            frames(420, axis(1, 0));
            frames(6, button(1, "button1", true));
            frames(590, button(1, "button1", false));
            frames(114, axis(1, value));
            (peek(&runtime, TRAMPOLINE), expected)
        });
        for (x, expected) in seen {
            assert!(x.abs_diff(expected) <= 2, "{model:?}: {seen:?}");
        }
    }
}
