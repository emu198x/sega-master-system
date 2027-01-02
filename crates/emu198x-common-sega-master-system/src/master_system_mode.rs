//! The Game Gear's Master System mode.
//!
//! Pin 42 of the Game Gear's cartridge connector picks the console's mode: low
//! for a Game Gear, high for a Master System (SMS Power!, *Pinouts*, "GG").
//! The Master Gear adaptor holds it high, and so do some Game Gear cartridges
//! that carry a Master System program.
//!
//! In that mode the picture chip has the Master System's 64 colours and its
//! 256-pixel lines, ports `$00-$06` are gone, and Start is the Pause button.
//! Charles MacDonald's *SMS/GG hardware notes* (2002) give both port maps.

use emu198x_sega_315_5124::{GG_HEIGHT, GG_WIDTH, SegaVdp, VdpRegion};

/// CRC-32 of each cartridge known to hold pin 42 high.
///
/// A dump can't record how the cartridge wires a connector pin, and the header
/// doesn't tell: some of these claim to be Master System cartridges and others
/// Game Gear ones. These are the entries marked `pin_42` = `sms_mode` in
/// MAME's Game Gear software list (`hash/gamegear.xml`, CC0, June 2026). SMS
/// Power!'s `SMS-GG` tag names the same licensed games, and one more that MAME
/// doesn't list: The Dinosaur Dooley.
const PIN_42_HIGH: &[u32] = &[
    0x6630_E5FD, // Aerial Assault (Taiwan)
    0x6F8E_46CF, // Alex Kidd in Miracle World (Taiwan)
    0x5E4B_454E, // Argos no Juujiken (Taiwan)
    0x98F6_4975, // Black Belt (Taiwan)
    0x5984_0FD6, // Castle of Illusion Starring Mickey Mouse (Europe, USA)
    0xCC52_1975, // Cave Dude (USA, prototype)
    0xAD9F_F469, // The Cyber Shinobi (Taiwan)
    0xFB16_3003, // Doki Doki Penguin Land - Uchuu Daibouken (Taiwan)
    0xF4F8_48C2, // Double Dragon (Taiwan)
    0xAA14_0C9C, // The Excellent Dizzy Collection (Europe)
    0x8813_514B, // The Excellent Dizzy Collection (prototype)
    0xC888_222B, // Fantastic Dizzy (Europe)
    0xB948_752E, // Final Bubble Bobble (Taiwan)
    0x4413_6A72, // Forgotten Worlds (Taiwan)
    0x6FE4_48A5, // Great Basketball (Taiwan)
    0xB620_7F0D, // Hokuto no Ken (Taiwan)
    0x76C5_BDFB, // Jang Pung II (Kor)
    0x01A2_D595, // Street Battle (US, prototype)
    0x4762_E022, // Kung Fu Kid (Taiwan)
    0x7EAE_D675, // Lord of Sword (Taiwan)
    0x9942_B69B, // Mickey Mouse no Castle Illusion (Japan)
    0x1D93_246E, // Olympic Gold (Europe, v1)
    0xA2F9_C7AF, // Olympic Gold (Japan, USA, v0)
    0x01EA_B89D, // Out Run Europa (Europe, Brazil)
    0xF037_EC00, // Out Run Europa (USA)
    0x354B_EE78, // Paperboy (Taiwan)
    0xE5F7_89B9, // Predator 2 (Europe, USA)
    0x45F0_58D6, // Prince of Persia (Europe)
    0xCAFD_2D83, // Prince of Persia (Taiwan)
    0x311D_2863, // Prince of Persia (USA)
    0xCACD_F759, // Quartet (Taiwan)
    0x5620_1996, // R.C. Grand Prix (USA)
    0x9C76_FB3A, // Rastan Saga (Japan)
    0xE532_716F, // R-Type (Taiwan)
    0x7D59_283B, // Scramble Spirits (Taiwan)
    0x89EF_CC22, // Secret Command (Taiwan)
    0xD026_3024, // Seishun Scandal (Taiwan)
    0xAB67_C6BD, // Shadow Dancer (Taiwan)
    0xAC2E_A669, // Shadow of the Beast (Taiwan)
    0x9FA7_27A0, // Street Hero (USA, prototype)
    0xFB48_1971, // Street Hero (USA, prototype alt)
    0x63A7_F906, // Strider (Taiwan)
    0xD282_EF71, // Submarine Attack (Taiwan)
    0x10DB_BEF4, // Super Kick Off (Europe)
    0xBD1C_C7DF, // Super Tetris (Korea?)
    0x7BB8_1E3D, // Taito Chase H.Q. (Japan)
    0xC838_1DEF, // Taito Chase H.Q. (USA)
    0x98CF_1254, // Thunder Blade (Taiwan)
    0x5E7B_18C8, // Wonder Kid (USA, prototype)
    0xDA8E_95A9, // WWF Wrestlemania Steel Cage Challenge (Europe)
];

/// Whether this cartridge holds pin 42 high, and so starts a Game Gear in its
/// Master System mode. `rom` is the image without any copier header.
pub(crate) fn holds_pin_42_high(rom: &[u8]) -> bool {
    PIN_42_HIGH.contains(&crc32(rom))
}

/// The CRC-32 that ZIP files and software lists use.
fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(u32::MAX, |crc, &byte| {
        (0..8).fold(crc ^ u32::from(byte), |crc, _| {
            (crc >> 1) ^ (0xEDB8_8320 & (crc & 1).wrapping_neg())
        })
    })
}

/// Columns the LCD leaves out at each side of the 256-pixel line.
const CUT_COLUMNS: u32 = 8;

/// Lines of backdrop the LCD shows above a 192-line picture: eight rows.
const LINES_ABOVE_PICTURE: u32 = 12;

/// Each group of three lines lands on two rows. These are the shares, in
/// sixths, of the lines from two before the group's first to two after it.
const EVEN_ROW: [u32; 5] = [2, 2, 2, 0, 0];
const ODD_ROW: [u32; 5] = [0, 1, 2, 2, 1];

/// Squeeze the picture chip's whole raster onto the 160x144 LCD.
///
/// # Across
///
/// The LCD takes the middle 240 pixels of the line and gives each one two of
/// its 480 red, green and blue strips (Charles MacDonald, *Sega Master System
/// VDP documentation*, 2002, section 14). Three pixels fill two LCD pixels:
/// red and green from the first, blue and red from the second, green and blue
/// from the third. A lone white dot is never white.
///
/// # Down
///
/// Nobody has published a circuit or a measurement, so this follows
/// photographs on the SMS Power! forum (topic 9562, "Game Gear SMS mode video
/// scaling"):
///
/// - A film of one lit dot moving down the LCD (September 2021) shows the
///   pattern, which repeats every three lines: two rows lit evenly, two rows
///   lit evenly, then one row with a dimmer row each side.
/// - A close-up of Prince of Persia's licence line (September 2021) and
///   RetroRGB's photograph of Altered Beast show which line of the picture
///   starts the pattern, and that the picture starts eight rows down. The
///   foot of the L on line 190 and the hyphen on line 4 each light two rows
///   evenly.
///
/// benryves's photographs in the same topic (January 2007) have the same
/// pattern one line out of step, so consoles may differ.
///
/// **The shares are an estimate.** They say which rows light and which are
/// dimmer. The ratio of a third to a sixth is benryves's, who calls it a guess.
///
/// The LCD can't tell how tall the picture is, so a 224-line one goes through
/// the same pattern and fills the screen.
pub(crate) fn draw_lcd(vdp: &SegaVdp, lcd: &mut Vec<u32>) {
    let (width, raster) = (vdp.framebuffer_width() as usize, vdp.framebuffer());
    let top = (VdpRegion::Ntsc.border_top(192) - LINES_ABOVE_PICTURE) as usize;
    let left = (VdpRegion::Ntsc.border_left() + CUT_COLUMNS) as usize;

    lcd.clear();
    for row in 0..GG_HEIGHT as usize {
        let first = top + row / 2 * 3 - 2;
        let shares = if row % 2 == 0 { EVEN_ROW } else { ODD_ROW };
        let blend = |x: usize, shift: u32| {
            let sum: u32 = (first..)
                .zip(shares)
                .filter(|&(_, share)| share != 0)
                .map(|(line, share)| ((raster[line * width + x] >> shift) & 0xFF) * share)
                .sum();
            ((sum + 3) / 6) << shift
        };
        for column in 0..GG_WIDTH as usize {
            let x = left + column / 2 * 3;
            let [red, green, blue] = if column % 2 == 0 {
                [x, x, x + 1]
            } else {
                [x + 1, x + 2, x + 2]
            };
            lcd.push(0xFF00_0000 | blend(red, 16) | blend(green, 8) | blend(blue, 0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{SmsState, SmsVariant};

    const WHITE: u32 = 0xFFFF_FFFF;
    const BLACK: u32 = 0xFF00_0000;

    /// A 32 KB cartridge that starts with `code`, its last four bytes chosen to
    /// give it the CRC-32 of one on the list.
    fn listed_cartridge(code: &[u8]) -> Vec<u8> {
        let mut rom = vec![0; 0x8000];
        rom[..code.len()].copy_from_slice(code);
        // Run the register back over the last four bytes from where it must end.
        let before = !crc32(&rom[..0x7FFC]);
        let needed = (0..32).fold(!PIN_42_HIGH[0], |crc, _| {
            if crc & 0x8000_0000 != 0 {
                ((crc ^ 0xEDB8_8320) << 1) | 1
            } else {
                crc << 1
            }
        });
        rom[0x7FFC..].copy_from_slice(&(before ^ needed).to_le_bytes());
        assert_eq!(crc32(&rom), PIN_42_HIGH[0]);
        rom
    }

    fn game_gear(code: &[u8]) -> SmsState {
        SmsState::new(listed_cartridge(code), SmsVariant::GameGear)
    }

    /// Put a picture on the screen with the dots `lit` picks in white. Tiles
    /// that look the same share a pattern.
    fn draw(vdp: &mut SegaVdp, mut lit: impl FnMut(usize, usize) -> bool) {
        let mut write = |command: u16, bytes: &[u8]| {
            vdp.write_control(command as u8);
            vdp.write_control((command >> 8) as u8);
            for &byte in bytes {
                vdp.write_data(byte);
                vdp.run(40);
            }
        };
        for (register, value) in [(0, 0x04), (1, 0x40), (2, 0xFF), (5, 0xFF), (7, 0)] {
            write(0x8000 | (register << 8) | value, &[]);
        }
        write(0x4000, &[0; 32]);
        write(0xC000, &[0, 0x3F]);
        write(0x7F00, &[0xD0]);
        let mut tiles = vec![[0_u8; 32]];
        for row in 0..24 {
            for column in 0..32 {
                let mut pattern = [0_u8; 32];
                for y in 0..8 {
                    for x in 0..8 {
                        if lit(column * 8 + x, row * 8 + y) {
                            pattern[y * 4] |= 0x80 >> x;
                        }
                    }
                }
                let tile = tiles.iter().position(|known| *known == pattern);
                let tile = tile.unwrap_or_else(|| {
                    write(0x4000 | (tiles.len() as u16 * 32), &pattern);
                    tiles.push(pattern);
                    tiles.len() - 1
                }) as u16;
                let cell = (row * 32 + column) as u16 * 2;
                write(0x7800 | cell, &tile.to_le_bytes());
            }
        }
        while !vdp.run(1) {}
        while !vdp.run(1) {}
    }

    /// The LCD's picture of the dots `lit` says are white, as rows.
    fn lcd(lit: impl FnMut(usize, usize) -> bool) -> Vec<Vec<u32>> {
        let mut vdp = game_gear(&[]).vdp;
        draw(&mut vdp, lit);
        let mut lcd = Vec::new();
        draw_lcd(&vdp, &mut lcd);
        lcd.chunks(GG_WIDTH as usize).map(<[u32]>::to_vec).collect()
    }

    #[test]
    fn the_checksum_is_the_usual_crc_32() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn only_a_listed_cartridge_changes_a_game_gears_mode() {
        let rom = listed_cartridge(&[0x18, 0xFE]);
        let mut other = rom.clone();
        other[0x7000] ^= 1;
        assert!(SmsState::new(rom.clone(), SmsVariant::GameGear).in_master_system_mode());
        assert!(!SmsState::new(other, SmsVariant::GameGear).in_master_system_mode());
        // A Master System has no second mode and keeps its television.
        let console = SmsState::new(rom.clone(), SmsVariant::SmsNtsc);
        assert!(!console.in_master_system_mode());
        assert_eq!(console.framebuffer_width(), 280);
        // A copier header is not part of the cartridge.
        let mut dump = vec![0xAA; 512];
        dump.extend(rom);
        assert!(SmsState::new(dump, SmsVariant::GameGear).in_master_system_mode());
    }

    /// Three dots share six strips, and the dots at the very edge are lost.
    #[test]
    fn each_dot_lights_two_strips() {
        // Dot 8 is the first the LCD shows.
        for (dot, expected) in [
            (7, [BLACK, BLACK, BLACK]),
            (8, [0xFFFF_FF00, BLACK, BLACK]),
            (9, [0xFF00_00FF, 0xFFFF_0000, BLACK]),
            (10, [BLACK, 0xFF00_FFFF, BLACK]),
            (11, [BLACK, BLACK, 0xFFFF_FF00]),
        ] {
            let picture = lcd(|x, _| x == dot);
            assert_eq!(picture[72][..3], expected, "dot {dot}");
        }
        assert_eq!(lcd(|x, _| x == 247)[72][159], 0xFF00_FFFF);
        assert_eq!(lcd(|x, _| x == 248)[72][159], BLACK);
    }

    /// Which rows each line of the picture lights, and how brightly. Line 4 is
    /// Altered Beast's hyphen and line 190 the foot of Prince of Persia's L,
    /// both photographed as two even rows.
    #[test]
    fn three_lines_light_two_rows() {
        for (line, expected) in [
            (0, vec![(8, 85), (9, 85)]),
            (1, vec![(9, 85), (10, 85)]),
            (2, vec![(9, 43), (10, 85), (11, 43)]),
            (3, vec![(10, 85), (11, 85)]),
            (4, vec![(11, 85), (12, 85)]),
            (190, vec![(135, 85), (136, 85)]),
            (191, vec![(135, 43), (136, 85), (137, 43)]),
        ] {
            let picture = lcd(|_, y| y == line);
            let rows: Vec<_> = (0..144)
                .map(|row| (row, picture[row][80] & 0xFF))
                .filter(|&(_, level)| level != 0)
                .collect();
            assert_eq!(rows, expected, "line {line}");
        }
    }

    /// Nothing is lost where the picture is one colour, and the backdrop fills
    /// the rows above and below it.
    #[test]
    fn a_plain_picture_keeps_its_colour() {
        let picture = lcd(|_, _| true);
        for (row, pixels) in picture.iter().enumerate() {
            match row {
                0..=7 | 138.. => assert!(pixels.iter().all(|&p| p == BLACK), "row {row}"),
                11..=134 => assert!(pixels.iter().all(|&p| p == WHITE), "row {row}"),
                _ => {}
            }
        }
    }

    /// Start the tone channel at full volume, silence every channel through
    /// port `$06`, copy port `$00` to `$C000` and then count Pause presses in
    /// `$C001`.
    fn ports_and_pause() -> Vec<u8> {
        let mut code = vec![0; 0x70];
        let start = [
            0x31, 0xF0, 0xDF, // LD SP,$DFF0
            0x3E, 0x80, 0xD3, 0x7F, 0x3E, 0x08, 0xD3, 0x7F, // tone, period $80
            0x3E, 0x90, 0xD3, 0x7F, // full volume
            0xAF, 0xD3, 0x06, // XOR A; OUT ($06),A
            0xDB, 0x00, 0x32, 0x00, 0xC0, // IN A,($00); LD ($C000),A
            0x18, 0xFE, // JR -2
        ];
        code[..start.len()].copy_from_slice(&start);
        // LD HL,$C001; INC (HL); RETN
        code[0x66..0x6C].copy_from_slice(&[0x21, 0x01, 0xC0, 0x34, 0xED, 0x45]);
        code
    }

    fn loudest(machine: &mut SmsState) -> f32 {
        machine
            .take_stereo_audio_buffer()
            .expect("a Game Gear is stereo")
            .iter()
            .fold(0.0, |loudest, sample| loudest.max(sample.abs()))
    }

    /// Ports `$00` and `$06` belong to the Game Gear's own mode. In the other,
    /// Start can't be read, and is the Pause button.
    #[test]
    fn start_is_the_pause_button_and_the_game_gears_ports_are_gone() {
        let code = ports_and_pause();
        let mut plain = listed_cartridge(&code);
        plain[0x7000] ^= 1;
        let mut normal = SmsState::new(plain, SmsVariant::GameGear);
        let mut listed = game_gear(&code);
        for machine in [&mut normal, &mut listed] {
            machine.run_frame();
            machine.take_stereo_audio_buffer();
            machine.run_frame();
        }
        assert_eq!((normal.peek(0xC000), listed.peek(0xC000)), (0xFF, 0xFF));
        assert!(loudest(&mut normal) < 1e-3, "port $06 silenced it");
        assert!(loudest(&mut listed) > 0.01, "there is no port $06");

        for machine in [&mut normal, &mut listed] {
            for start in [0x7F, 0x7F, 0xFF, 0xFF, 0x7F] {
                machine.set_gg_start(start);
                machine.run_frame();
            }
            machine.set_gg_start(0x7F);
        }
        assert_eq!((normal.peek(0xC001), listed.peek(0xC001)), (0, 2));
        assert_eq!((normal.io_read(0), listed.io_read(0)), (0x7F, 0xFF));
    }

    #[test]
    fn a_saved_state_keeps_its_mode() {
        let reload = |machine: &SmsState| {
            let bytes = postcard::to_allocvec(machine).expect("save");
            let state = postcard::from_bytes(&bytes).expect("load");
            crate::SmsCore::<GameGear>::from_state(state).expect("a Game Gear's state")
        };
        let mut machine = game_gear(&ports_and_pause());
        draw(&mut machine.vdp, |x, _| x % 2 == 0);
        machine.refresh_lcd();
        let loaded = reload(&machine);
        assert!(loaded.in_master_system_mode());
        assert!(loaded.framebuffer() == machine.framebuffer());

        // A state from before this mode existed has the picture chip in Game
        // Gear mode, with its colours stored that way. It carries on as it was.
        machine.vdp = SegaVdp::new_game_gear();
        let loaded = reload(&machine);
        assert!(!loaded.in_master_system_mode());
        assert_eq!(loaded.framebuffer().len(), 160 * 144);
    }

    struct GameGear;
    impl crate::SmsBoard for GameGear {
        const HARDWARE: crate::SmsHardware = crate::SmsHardware::GameGear;
        const VARIANT: SmsVariant = SmsVariant::GameGear;
    }

    /// Stepping a T-state at a time reaches the same picture.
    #[test]
    fn stepping_redraws_the_lcd() {
        use emu198x_zilog_z80::Z80Stepper;
        let mut machine = game_gear(&[0x18, 0xFE]);
        draw(&mut machine.vdp, |x, _| x % 2 == 0);
        machine.step_tick();
        assert!(machine.framebuffer().iter().all(|&p| p == BLACK));
        while machine.vdp.scanline() == 0 {
            machine.step_tick();
        }
        while machine.vdp.scanline() != 0 {
            machine.step_tick();
        }
        assert_eq!(machine.framebuffer()[72 * 160], 0xFFFF_FF00);
    }
}
