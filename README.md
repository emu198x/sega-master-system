# sega-master-system

The Sega Master System family: shared wiring, the Master System, Mark III and Game Gear boards, and the headless runtimes.

| Crate | Registry |
|---|---|
| [`emu198x-common-sega-master-system`](crates/emu198x-common-sega-master-system) | [crates.io](https://crates.io/crates/emu198x-common-sega-master-system) |
| [`emu198x-machine-sega-master-system`](crates/emu198x-machine-sega-master-system) | [crates.io](https://crates.io/crates/emu198x-machine-sega-master-system) |
| [`emu198x-machine-sega-master-system-pal`](crates/emu198x-machine-sega-master-system-pal) | [crates.io](https://crates.io/crates/emu198x-machine-sega-master-system-pal) |
| [`emu198x-machine-sega-master-system-japan`](crates/emu198x-machine-sega-master-system-japan) | [crates.io](https://crates.io/crates/emu198x-machine-sega-master-system-japan) |
| [`emu198x-machine-sega-master-system-1-ntsc`](crates/emu198x-machine-sega-master-system-1-ntsc) | [crates.io](https://crates.io/crates/emu198x-machine-sega-master-system-1-ntsc) |
| [`emu198x-machine-sega-master-system-1-pal`](crates/emu198x-machine-sega-master-system-1-pal) | [crates.io](https://crates.io/crates/emu198x-machine-sega-master-system-1-pal) |
| [`emu198x-machine-sega-master-system-2-ntsc`](crates/emu198x-machine-sega-master-system-2-ntsc) | [crates.io](https://crates.io/crates/emu198x-machine-sega-master-system-2-ntsc) |
| [`emu198x-machine-sega-master-system-2-pal`](crates/emu198x-machine-sega-master-system-2-pal) | [crates.io](https://crates.io/crates/emu198x-machine-sega-master-system-2-pal) |
| [`emu198x-machine-sega-mark-iii`](crates/emu198x-machine-sega-mark-iii) | [crates.io](https://crates.io/crates/emu198x-machine-sega-mark-iii) |
| [`emu198x-machine-sega-game-gear`](crates/emu198x-machine-sega-game-gear) | [crates.io](https://crates.io/crates/emu198x-machine-sega-game-gear) |
| [`emu198x-runtime-sega-master-system-class`](crates/emu198x-runtime-sega-master-system-class) | [crates.io](https://crates.io/crates/emu198x-runtime-sega-master-system-class) |
| [`emu198x-runtime-sega-master-system`](crates/emu198x-runtime-sega-master-system) | [crates.io](https://crates.io/crates/emu198x-runtime-sega-master-system) |
| [`emu198x-runtime-sega-game-gear`](crates/emu198x-runtime-sega-game-gear) | [crates.io](https://crates.io/crates/emu198x-runtime-sega-game-gear) |

## The Game Gear's Master System mode

Some Game Gear cartridges hold pin 42 of the connector high, which puts the
console into its Master System mode: The Excellent Dizzy Collection, Prince of
Persia and Castle of Illusion among them. A dump can't record the pin, so the
Game Gear goes by a list of checksums, from the cartridges marked that way in
MAME's Game Gear software list. Any other dump, such as a homebrew one, runs in
the normal mode.

In this mode the LCD shows the whole picture, squeezed. **How brightly each line
shows is an estimate.** Photographs of real consoles show which strips and rows
each dot lights, and where the picture starts. Nobody has measured the ratios.
One set of photographs also has the pattern a line out of step with the others,
so consoles may differ. The sources are in
[`master_system_mode.rs`](crates/emu198x-common-sega-master-system/src/master_system_mode.rs).

Not modelled: the real LCD loses its sync when a program asks for 240 lines.

## The Paddle Control

`set_paddle_fitted` on the runtime plugs Sega's Paddle Control (HPD-200, 1987)
into either controller port in place of a pad. It was sold only in Japan, and
games look for it only on a console they take for Japanese: the Mark III or the
Japanese Master System. An export console reads the same paddle, but the games
there expect one that answers to TH, which Sega never released, so they misread
it. Alex Kidd BMX Trial, Galactic Protector, Megumi Rescue and Woody Pop need
the paddle; Out Run and Super Racing can use one.

The Sports Pad, Handle Controller and SegaScope 3-D glasses are not modelled.

Part of [Emu198x](https://github.com/emu198x/emu198x), a family of
cycle-accurate retro-computing emulators. Used by the Emu198x Master System and Game Gear binaries and the browser fleet.

Each crate is versioned on its own and bumps only when it changes. Releases go
through release-plz: merging its release pull request tags the crate and
publishes it.

Licensed GPL-2.0-or-later.
