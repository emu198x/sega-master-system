//! Ristar moves its sound between left and right.
//!
//! The cartridge is TOSEC's "Ristar (1995)(Sega)": 524288 bytes, checked in
//! full below. No commercial data is committed. Set EMU198X_GG_RISTAR_ROM and
//! run `cargo test -p emu198x-machine-sega-game-gear --test ristar_stereo -- --ignored`.
use emu198x_machine_sega_game_gear::Sms;
use sha2::{Digest, Sha256};

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[test]
#[ignore = "FIXTURE: needs Ristar at EMU198X_GG_RISTAR_ROM"]
fn ristar_reaches_its_opening_and_plays_it_in_stereo() {
    let path = std::env::var_os("EMU198X_GG_RISTAR_ROM").expect("cartridge path");
    let rom = std::fs::read(path).expect("read cartridge");
    assert_eq!(rom.len(), 524_288, "size");
    assert_eq!(
        sha256(&rom),
        "11fb379a516db0e15e0ddb97b84ca8cd066138733c37a51102a5e8fbebad141d",
        "cartridge identity"
    );

    // Loudness of the difference between the sides, and of each side, over
    // each stretch of 60 frames: about a second.
    let mut board = Sms::new(rom);
    let mut seconds = Vec::new();
    for _ in 0..20 {
        let (mut left, mut right, mut apart) = (0.0_f32, 0.0_f32, 0.0_f32);
        for _ in 0..60 {
            board.run_frame();
            let audio = board.take_stereo_audio_buffer().expect("two channels");
            for pair in audio.as_chunks::<2>().0 {
                left = left.max(pair[0].abs());
                right = right.max(pair[1].abs());
                apart = apart.max((pair[0] - pair[1]).abs());
            }
        }
        seconds.push((left, right, apart));
    }

    let colours: std::collections::BTreeSet<_> = board.framebuffer().iter().collect();
    assert!(colours.len() > 4, "a picture: {} colours", colours.len());

    // The opening pans from its 13th second. Before that there are seconds
    // where both sides match exactly.
    for (left, right, apart) in &seconds[13..19] {
        assert!(
            *left > 0.02 && *right > 0.02 && *apart > 0.02,
            "{seconds:?}"
        );
    }
    assert!(
        seconds
            .iter()
            .any(|&(left, _, apart)| left > 0.02 && apart < 1e-6),
        "{seconds:?}"
    );
}
