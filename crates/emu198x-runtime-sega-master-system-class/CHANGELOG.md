# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.54.12](https://github.com/emu198x/sega-master-system/compare/emu198x-runtime-sega-master-system-class-v0.54.11...emu198x-runtime-sega-master-system-class-v0.54.12) - 2027-01-02

### Added

- turn a Paddle Control with a stick or the mouse

## [0.54.11](https://github.com/emu198x/sega-master-system/compare/emu198x-runtime-sega-master-system-class-v0.54.10...emu198x-runtime-sega-master-system-class-v0.54.11) - 2027-01-02

### Fixed

- *(runtime)* report the size of the Game Gear's LCD, not of its raster

## [0.54.10](https://github.com/emu198x/sega-master-system/compare/emu198x-runtime-sega-master-system-class-v0.54.9...emu198x-runtime-sega-master-system-class-v0.54.10) - 2026-12-31

### Fixed

- play noise at the right speed on the Master System and Game Gear

## [0.54.9](https://github.com/emu198x/sega-master-system/compare/emu198x-runtime-sega-master-system-class-v0.54.8...emu198x-runtime-sega-master-system-class-v0.54.9) - 2026-12-30

### Fixed

- *(runtime)* keep a loaded state's cartridge through a reset

## [0.54.8](https://github.com/emu198x/sega-master-system/compare/emu198x-runtime-sega-master-system-class-v0.54.7...emu198x-runtime-sega-master-system-class-v0.54.8) - 2026-12-30

### Fixed

- *(runtime)* give a new cartridge its own save RAM

## [0.54.7](https://github.com/emu198x/sega-master-system/compare/emu198x-runtime-sega-master-system-class-v0.54.6...emu198x-runtime-sega-master-system-class-v0.54.7) - 2026-12-30

### Performance

- run the Master System and Game Gear with 55-59% less processor time

## [0.54.6](https://github.com/emu198x/sega-master-system/compare/emu198x-runtime-sega-master-system-class-v0.54.5...emu198x-runtime-sega-master-system-class-v0.54.6) - 2026-12-29

### Dependencies

- updated the following local packages: emu198x-common-sega-master-system, emu198x-machine-sega-game-gear, emu198x-machine-sega-mark-iii, emu198x-machine-sega-master-system, emu198x-machine-sega-master-system-1-ntsc, emu198x-machine-sega-master-system-1-pal, emu198x-machine-sega-master-system-2-ntsc, emu198x-machine-sega-master-system-2-pal, emu198x-machine-sega-master-system-japan, emu198x-machine-sega-master-system-pal

## [0.54.5](https://github.com/emu198x/sega-master-system/compare/emu198x-runtime-sega-master-system-class-v0.54.4...emu198x-runtime-sega-master-system-class-v0.54.5) - 2026-12-23

### Fixed

- wire the Master System's second controller to the right lines

## [0.54.4](https://github.com/emu198x/sega-master-system/compare/emu198x-runtime-sega-master-system-class-v0.54.3...emu198x-runtime-sega-master-system-class-v0.54.4) - 2026-12-23

### Added

- play the Game Gear in stereo

## [0.54.3](https://github.com/emu198x/sega-master-system/compare/emu198x-runtime-sega-master-system-class-v0.54.2...emu198x-runtime-sega-master-system-class-v0.54.3) - 2026-12-23

### Fixed

- show border colour changes as the beam reaches them

## [0.54.2](https://github.com/emu198x/sega-master-system/compare/emu198x-runtime-sega-master-system-class-v0.54.1...emu198x-runtime-sega-master-system-class-v0.54.2) - 2026-12-23

### Fixed

- draw background colour zero from its own palette

## [0.54.1](https://github.com/emu198x/sega-master-system/compare/emu198x-runtime-sega-master-system-class-v0.54.0...emu198x-runtime-sega-master-system-class-v0.54.1) - 2026-12-23

### Fixed

- show the project's homepage on crates.io

## [0.54.0](https://github.com/emu198x/sega-master-system/compare/emu198x-runtime-sega-master-system-class-v0.53.4...emu198x-runtime-sega-master-system-class-v0.54.0) - 2026-12-22

### Added

- [**breaking**] move the runtime to shell 0.45

## [0.53.4](https://github.com/emu198x/sega-master-system/compare/emu198x-runtime-sega-master-system-class-v0.53.3...emu198x-runtime-sega-master-system-class-v0.53.4) - 2026-12-17

### Fixed

- show the Game Gear's picture at 4:3, the shape of its screen

### Changed

- First release under the `emu198x-runtime-sega-master-system-class` name. Until now the crate was
  `runtime-sega-master-system-class`, versioned with the Emu198x suite and unpublished.
