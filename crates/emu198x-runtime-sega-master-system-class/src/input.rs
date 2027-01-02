//! SMS / Game Gear controller input mapping.
//!
//! Two controllers share the I/O ports `$DC` and `$DD`, active low, and player
//! 2 is split across both (SMS Power!, Master System technical documentation):
//!
//! | | up | down | left | right | button 1 | button 2 |
//! |---|---|---|---|---|---|---|
//! | Player 1 | `$DC` 0 | `$DC` 1 | `$DC` 2 | `$DC` 3 | `$DC` 4 | `$DC` 5 |
//! | Player 2 | `$DC` 6 | `$DC` 7 | `$DD` 0 | `$DD` 1 | `$DD` 2 | `$DD` 3 |
//!
//! A Game Gear has only its own controls, so it ignores port 2.
//!
//! With a Paddle Control in a port, an [`InputEvent::Axis`] called `x` turns
//! its knob, clockwise for positive, and the whole axis is the whole knob. An
//! [`InputEvent::Aim`] does the same from left to right across the picture, so
//! that a mouse can stand in for one; aiming off the picture leaves the knob
//! where it was. Its two buttons are wired together, so either of a pad's
//! buttons, or `trigger`, is the paddle's.
//!
//! `Sms::set_port_dc/dd` replaces the whole byte each time, so the
//! per-instance cache lives on `SmsRuntime` and is folded onto the
//! machine via `apply_input_event`.

use crate::{PaddleControl, Sms, SmsHardware};
use emu198x_shell::{InputEvent, aim_to_pixels};

/// Per-runtime cache: active-low controller bytes (0xFF = neutral).
#[derive(Clone, Copy, Debug)]
pub(crate) struct ControllerCache {
    pub(crate) port_dc: u8,
    pub(crate) port_dd: u8,
    pub(crate) gg_start: u8,
    /// `trigger`, which is a Light Phaser's or a paddle's.
    triggers: [bool; 2],
    /// Where each paddle's knob was last turned to.
    pub(crate) positions: [u8; 2],
}

impl Default for ControllerCache {
    fn default() -> Self {
        Self {
            port_dc: 0xFF,
            port_dd: 0xFF,
            gg_start: 0xFF,
            triggers: [false; 2],
            positions: [PaddleControl::default().position(); 2],
        }
    }
}

impl ControllerCache {
    /// The paddle the host's controls would make of port `port`.
    pub(crate) fn paddle(&self, port: u8) -> PaddleControl {
        let index = usize::from(port - 1);
        let (buttons, lines) = match port {
            1 => (self.port_dc, 0x30),
            _ => (self.port_dd, 0x0C),
        };
        let pressed = buttons & lines != lines || self.triggers[index];
        PaddleControl::new(self.positions[index], pressed)
    }
}

/// Apply one host input event, updating the cache and pushing the
/// resulting bytes back into the machine.
pub(crate) fn apply_input_event(
    machine: &mut Sms,
    cache: &mut ControllerCache,
    event: &InputEvent,
) {
    match event {
        InputEvent::Button {
            port,
            name,
            pressed,
        } => {
            if name.eq_ignore_ascii_case("trigger") {
                if let 1 | 2 = *port {
                    cache.triggers[usize::from(*port - 1)] = *pressed;
                }
                machine.set_light_phaser_trigger(*port, *pressed);
                press_paddle_buttons(machine, cache);
                return;
            }
            if let Some(bit) = controller_bit(name.as_ref()) {
                match (*port, bit) {
                    (1, _) => {
                        cache.port_dc = toggle(cache.port_dc, bit, *pressed);
                        machine.set_port_dc(cache.port_dc);
                    }
                    (2, _) if machine.hardware() == SmsHardware::GameGear => {}
                    // Up and down.
                    (2, 0 | 1) => {
                        cache.port_dc = toggle(cache.port_dc, bit + 6, *pressed);
                        machine.set_port_dc(cache.port_dc);
                    }
                    // Left, right and the buttons.
                    (2, _) => {
                        cache.port_dd = toggle(cache.port_dd, bit - 2, *pressed);
                        machine.set_port_dd(cache.port_dd);
                    }
                    _ => {}
                }
                press_paddle_buttons(machine, cache);
            }
        }
        InputEvent::Axis { port, name, value } if name.eq_ignore_ascii_case("x") => {
            turn_paddle(machine, cache, *port, *value);
        }
        // A light gun reports where it is aimed, not how far it moved, so it
        // arrives as an absolute `Aim` rather than pointer motion. The
        // coordinates are normalized across the framebuffer, which includes
        // the border; the machine maps them onto the picture and answers
        // `None` for anywhere the sensor cannot see.
        InputEvent::Aim { port, at } => {
            if machine.paddle(*port).is_some() {
                if let Some((x, _)) = at {
                    turn_paddle(machine, cache, *port, *x);
                }
                return;
            }
            let (width, height) = (machine.framebuffer_width(), machine.framebuffer_height());
            let aim = at.map(|at| aim_to_pixels(at, width, height));
            machine.set_light_phaser_aim(*port, aim);
        }
        InputEvent::Key { name, pressed } => match name.to_ascii_lowercase().as_str() {
            "pause" => machine.set_pause_pressed(*pressed),
            "start" => {
                cache.gg_start = if *pressed { 0x7F } else { 0xFF };
                machine.set_gg_start(cache.gg_start);
            }
            other => {
                if let Some(bit) = controller_bit(other) {
                    cache.port_dc = toggle(cache.port_dc, bit, *pressed);
                    machine.set_port_dc(cache.port_dc);
                    press_paddle_buttons(machine, cache);
                }
            }
        },
        _ => {}
    }
}

/// Turn the knob in `port` to where `axis` is between its two ends.
fn turn_paddle(machine: &mut Sms, cache: &mut ControllerCache, port: u8, axis: i16) {
    let position = (i32::from(axis) - i32::from(i16::MIN)) >> 8;
    if let (1 | 2, Ok(position)) = (port, u8::try_from(position)) {
        cache.positions[usize::from(port - 1)] = position;
        machine.turn_paddle(port, position);
    }
}

fn press_paddle_buttons(machine: &mut Sms, cache: &ControllerCache) {
    for port in [1, 2] {
        machine.set_paddle_button(port, cache.paddle(port).pressed());
    }
}

/// The control's bit in player 1's layout.
fn controller_bit(name: &str) -> Option<u8> {
    Some(match name.to_ascii_lowercase().as_str() {
        "up" | "arrowup" => 0,
        "down" | "arrowdown" => 1,
        "left" | "arrowleft" => 2,
        "right" | "arrowright" => 3,
        "button1" | "fire" | "fire1" | "south" | "cross" => 4,
        "button2" | "fire2" | "east" | "circle" => 5,
        _ => return None,
    })
}

fn toggle(current: u8, bit: u8, pressed: bool) -> u8 {
    if pressed {
        current & !(1u8 << bit)
    } else {
        current | (1u8 << bit)
    }
}

#[cfg(test)]
mod tests {
    use super::{ControllerCache, apply_input_event};
    use crate::Sms;
    use emu198x_shell::{InputEvent, aim_from_pixels};

    fn machine() -> Sms {
        let mut cart = vec![0u8; 0x10000];
        cart[0x0008] = 0x18; // JR -2
        cart[0x0009] = 0xFE;
        Sms::new(cart, crate::SmsHardware::MasterSystemNtsc)
    }

    /// Every control of both players, alone, as the game reads the two ports.
    #[test]
    fn each_control_has_its_own_line() {
        let names = ["up", "down", "left", "right", "button1", "button2"];
        let lines = [
            (1, [0, 1, 2, 3, 4, 5]),
            // $DD's bits count on from $DC's.
            (2, [6, 7, 8, 9, 10, 11]),
        ];
        let mut machine = machine();
        let mut cache = ControllerCache::default();
        let read = |machine: &Sms| {
            u16::from(machine.read_controller_port(1))
                | u16::from(machine.read_controller_port(2)) << 8
        };
        let idle = read(&machine);
        for (port, bits) in lines {
            for (name, bit) in names.into_iter().zip(bits) {
                for (pressed, expected) in [(true, idle & !(1 << bit)), (false, idle)] {
                    let event = InputEvent::Button {
                        port,
                        name: name.into(),
                        pressed,
                    };
                    apply_input_event(&mut machine, &mut cache, &event);
                    assert_eq!(read(&machine), expected, "player {port} {name} {pressed}");
                }
            }
        }
    }

    #[test]
    fn a_game_gear_has_no_second_controller() {
        let mut machine = Sms::new(vec![0; 0x8000], crate::SmsHardware::GameGear);
        let mut cache = ControllerCache::default();
        for name in ["up", "left", "button1"] {
            let event = InputEvent::Button {
                port: 2,
                name: name.into(),
                pressed: true,
            };
            apply_input_event(&mut machine, &mut cache, &event);
        }
        assert_eq!((cache.port_dc, cache.port_dd), (0xFF, 0xFF));
    }

    /// Aim at a framebuffer pixel, the way the harness does.
    fn aim_at(machine: &mut Sms, cache: &mut ControllerCache, x: i32, y: i32) {
        let (w, h) = (machine.framebuffer_width(), machine.framebuffer_height());
        let event = InputEvent::Aim {
            port: 1,
            at: aim_from_pixels(x, y, w, h),
        };
        apply_input_event(machine, cache, &event);
    }

    /// A host aims at somewhere on the screen it is showing, borders and all,
    /// and the gun is pointed exactly there. Every corner of the window has to
    /// survive the conversion, because an off-by-one at the edge is an aim the
    /// player can never reach.
    #[test]
    fn an_aim_lands_on_the_screen_pixel_under_the_pointer() {
        // NTSC shows a 280x240 window.
        for (fb_x, fb_y) in [(0, 0), (12, 25), (140, 121), (267, 216), (279, 239)] {
            let mut machine = machine();
            let mut cache = ControllerCache::default();
            aim_at(&mut machine, &mut cache, fb_x, fb_y);
            assert_eq!(
                machine.light_phaser_aim(1),
                Some((fb_x as u16, fb_y as u16)),
                "framebuffer ({fb_x}, {fb_y})"
            );
        }
    }

    /// Pointing off the window entirely is a gesture, not an absence — it is
    /// the reload in several light-gun games — and it has to reach the machine
    /// as such rather than being dropped or clamped to an edge.
    #[test]
    fn an_aim_off_the_window_unplugs_the_gun() {
        let mut machine = machine();
        let mut cache = ControllerCache::default();
        aim_at(&mut machine, &mut cache, 140, 121);
        assert!(machine.light_phaser_aim(1).is_some());

        apply_input_event(
            &mut machine,
            &mut cache,
            &InputEvent::Aim { port: 1, at: None },
        );
        assert_eq!(machine.light_phaser_aim(1), None);
    }

    /// The trigger arrives as an ordinary control on the port, because that is
    /// what it is — the same pin a pad uses for button 1.
    #[test]
    fn the_trigger_reaches_the_ports_tl_bit() {
        let mut machine = machine();
        let mut cache = ControllerCache::default();
        aim_at(&mut machine, &mut cache, 140, 121);

        let trigger = |pressed| InputEvent::Button {
            port: 1,
            name: "trigger".into(),
            pressed,
        };
        apply_input_event(&mut machine, &mut cache, &trigger(true));
        assert_eq!(
            machine.read_controller_port(1) & 0x10,
            0,
            "a held trigger pulls TL"
        );
        apply_input_event(&mut machine, &mut cache, &trigger(false));
        assert_eq!(machine.read_controller_port(1) & 0x10, 0x10);
    }

    /// Naming a control "trigger" must not have eaten the ordinary pad path.
    #[test]
    fn a_pad_button_still_works() {
        let mut machine = machine();
        let mut cache = ControllerCache::default();
        apply_input_event(
            &mut machine,
            &mut cache,
            &InputEvent::Button {
                port: 1,
                name: "button1".into(),
                pressed: true,
            },
        );
        assert_eq!(machine.read_controller_port(1) & 0x10, 0);
    }
}
