//! The frame loop lets the Z80 run ahead of the VDP and the sound chips. These
//! race it against stepping every T-state, with random programs that keep
//! disturbing all of them.

use super::*;

const FRAMES: u32 = 8;
/// Where the interrupt and Pause handlers count themselves.
const INTERRUPTS: usize = 0x1E00;
const PAUSES: usize = 0x1E01;
/// Set if a program ever runs off its end.
const CRASHED: usize = 0x1E02;

/// A small generator, so each seed always writes the same program.
struct Random(u32);

impl Random {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }

    fn byte(&mut self) -> u8 {
        (self.next() >> 11) as u8
    }

    fn pick(&mut self, from: &[u8]) -> u8 {
        from[self.next() as usize % from.len()]
    }
}

fn write_port(code: &mut Vec<u8>, port: u8, value: u8) {
    code.extend([0x3E, value, 0xD3, port]); // LD A,n; OUT (n),A
}

fn write_vdp(code: &mut Vec<u8>, register: u8, value: u8) {
    code.push(0xF3); // DI: the handler reads the status port
    write_port(code, 0xBF, value);
    write_port(code, 0xBF, 0x80 | register);
    code.push(0xFB); // EI
}

/// A few instructions that do one thing to the machine.
fn append_block(code: &mut Vec<u8>, random: &mut Random) {
    let value = random.byte();
    match random.next() % 16 {
        0 => write_vdp(code, 0, value | 0x14),
        1 => write_vdp(code, 1, value | 0x60),
        2 => write_vdp(code, random.pick(&[2, 5, 6, 7, 8, 9]), value),
        3 => write_vdp(code, 10, value % 64),
        // Point the VDP somewhere and write or read a little.
        4 | 5 => {
            code.push(0xF3);
            write_port(code, 0xBF, value);
            write_port(code, 0xBF, random.byte());
            code.push(0xFB);
            for _ in 0..random.next() % 6 {
                if value & 1 == 0 {
                    write_port(code, 0xBE, random.byte());
                } else {
                    code.extend([0xDB, 0xBE]); // IN A,(n)
                }
            }
        }
        6 | 7 => write_port(code, 0x7F, value),
        // Both sound chips' other ports, and the controllers' outputs, whose
        // rising TH latches the H counter.
        8 => write_port(code, random.pick(&[0x3F, 0x06, 0xF2]), value),
        9 => {
            write_port(code, 0xF0, value % 0x39);
            write_port(code, 0xF1, random.byte());
        }
        // Read a port back into work RAM: IN A,(n); LD (HL),A; INC L.
        10 | 11 => {
            let port = random.pick(&[0x7E, 0x7F, 0xBF, 0xDC, 0xDD, 0x00, 0xF2]);
            code.extend([0xDB, port, 0x77, 0x2C]);
        }
        12 => code.push(0x76), // HALT
        // Wait: LD B,n; DJNZ.
        13 | 14 => code.extend([0x06, value.max(1), 0x10, 0xFE]),
        // Copy ROM to RAM: LD DE,nn; LD BC,n; PUSH HL; LD H,0; LDIR; POP HL.
        _ => code.extend([
            0x11,
            value,
            0xD0,
            0x01,
            random.byte().max(1),
            0x00,
            0xE5,
            0x26,
            0x00,
            0xED,
            0xB0,
            0xE1,
        ]),
    }
}

fn program(seed: u32) -> Vec<u8> {
    let mut random = Random(0x9E37_79B9_u32.wrapping_mul(seed) | 1);
    let mut rom = vec![0; 0x8000];
    // DI; IM 1; LD SP,$DFF0; LD HL,$C000; JP $0100.
    let start = [
        0xF3, 0xED, 0x56, 0x31, 0xF0, 0xDF, 0x21, 0x00, 0xC0, 0xC3, 0x00, 0x01,
    ];
    rom[..start.len()].copy_from_slice(&start);
    // PUSH AF; IN A,($BF); count it; sometimes OUT ($7F),A; POP AF; EI; RET.
    let port = random.pick(&[0x7F, 0x06, 0x3E + 1]);
    let handler = [
        0xF5, 0xDB, 0xBF, 0x3A, 0x00, 0xDE, 0x3C, 0x32, 0x00, 0xDE, 0xD3, port, 0xF1, 0xFB, 0xC9,
    ];
    rom[0x38..0x38 + handler.len()].copy_from_slice(&handler);
    // PUSH AF; count it; POP AF; RETN.
    let pause = [
        0xF5, 0x3A, 0x01, 0xDE, 0x3C, 0x32, 0x01, 0xDE, 0xF1, 0xED, 0x45,
    ];
    rom[0x66..0x66 + pause.len()].copy_from_slice(&pause);

    let mut code = Vec::new();
    write_vdp(&mut code, 0, 0x14);
    write_vdp(&mut code, 1, 0x60);
    write_vdp(&mut code, 10, 7);
    for _ in 0..random.next() % 90 + 6 {
        append_block(&mut code, &mut random);
    }
    code.extend([0xC3, 0x00, 0x01]); // JP $0100
    code.extend([0x3E, 0x01, 0x32, 0x02, 0xDE, 0x18, 0xFE]);
    rom[0x100..0x100 + code.len()].copy_from_slice(&code);
    rom
}

/// The frame loop with no running ahead.
fn step_frame(machine: &mut SmsState) -> (u64, bool) {
    machine.native_frame_ready = false;
    let start = machine.cpu_tstates;
    while !machine.native_frame_ready {
        machine.tick_tstate();
    }
    machine.frame_count += 1;
    (machine.cpu_tstates - start, true)
}

fn race(variant: SmsVariant, seeds: std::ops::Range<u32>) {
    let mut interrupts = 0;
    let mut pauses = 0;
    for seed in seeds {
        let rom = program(seed);
        let mut ahead = SmsState::new(rom.clone(), variant);
        let mut stepped = SmsState::new(rom, variant);
        let mut random = Random(seed + 1);
        for address in 0..0x4000 {
            let value = random.byte();
            ahead.vdp.write_vram(address, value);
            stepped.vdp.write_vram(address, value);
        }
        if seed % 5 == 0 {
            for machine in [&mut ahead, &mut stepped] {
                machine.set_light_phaser_aim(1, Some((90, 70)));
            }
        }
        if seed % 5 == 1 {
            for machine in [&mut ahead, &mut stepped] {
                machine.set_paddle(1, Some(PaddleControl::new(0x4A, false)));
                machine.set_paddle(2, Some(PaddleControl::new(0xC3, true)));
            }
        }
        let mut counted = [0; 2];
        for frame in 0..FRAMES {
            let pressed = random.next() % 3 == 0;
            let buttons = random.byte();
            for machine in [&mut ahead, &mut stepped] {
                machine.set_pause_pressed(pressed);
                machine.set_port_dc(buttons);
                machine.turn_paddle(1, buttons);
            }
            // A debugger can leave a frame part-way through.
            for _ in 0..random.next() % 300 {
                ahead.tick_tstate();
                stepped.tick_tstate();
            }
            if frame % 4 == 3 {
                // The other way to run: a fixed time, wherever the beam is.
                let target = stepped.cpu_tstates + stepped.tstates_per_frame;
                ahead.run_frame();
                while stepped.cpu_tstates < target {
                    stepped.tick_tstate();
                }
                stepped.frame_count = ahead.frame_count;
            } else {
                assert_eq!(
                    ahead.run_native_frame(),
                    step_frame(&mut stepped),
                    "{variant:?} program {seed}, frame {frame}: length"
                );
            }
            assert!(
                postcard::to_allocvec(&ahead).expect("encode")
                    == postcard::to_allocvec(&stepped).expect("encode"),
                "{variant:?} program {seed}, frame {frame}: the machines differ"
            );
            assert_eq!(ahead.cadence_hc, stepped.cadence_hc);
            assert!(
                ahead.vdp.framebuffer() == stepped.vdp.framebuffer(),
                "{variant:?} program {seed}, frame {frame}: the pictures differ"
            );
            if frame % 3 == 2 {
                assert!(
                    ahead.take_audio_buffer() == stepped.take_audio_buffer(),
                    "{variant:?} program {seed}, frame {frame}: the sound differs"
                );
            }
            assert_eq!(ahead.ram[CRASHED], 0, "program {seed} crashed");
            let now = [ahead.ram[INTERRUPTS], ahead.ram[PAUSES]];
            interrupts += u32::from(now[0].wrapping_sub(counted[0]));
            pauses += u32::from(now[1].wrapping_sub(counted[1]));
            counted = now;
        }
    }
    assert!(interrupts > 500, "only {interrupts} interrupts");
    assert!(pauses > 5, "only {pauses} pauses");
}

#[test]
fn a_master_system_runs_the_same_ahead_or_in_step() {
    race(SmsVariant::SmsNtsc, 1..13);
    race(SmsVariant::Sms1Pal, 100..108);
}

#[test]
fn a_japanese_master_system_runs_the_same_ahead_or_in_step() {
    race(SmsVariant::SmsJapanNtsc, 200..210);
}

#[test]
fn a_game_gear_runs_the_same_ahead_or_in_step() {
    race(SmsVariant::GameGear, 300..310);
}
