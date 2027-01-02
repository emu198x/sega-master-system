# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.54.12](https://github.com/emu198x/sega-master-system/compare/emu198x-runtime-sega-master-system-v0.54.11...emu198x-runtime-sega-master-system-v0.54.12) - 2027-01-02

### Added

- offer the Paddle Control through the Master System runtime

## [0.54.11](https://github.com/emu198x/sega-master-system/compare/emu198x-runtime-sega-master-system-v0.54.10...emu198x-runtime-sega-master-system-v0.54.11) - 2027-01-02

### Dependencies

- updated the following local packages: emu198x-runtime-sega-master-system-class, emu198x-machine-sega-master-system

## [0.54.10](https://github.com/emu198x/sega-master-system/compare/emu198x-runtime-sega-master-system-v0.54.9...emu198x-runtime-sega-master-system-v0.54.10) - 2026-12-31

### Fixed

- play noise at the right speed on the Master System and Game Gear

## [0.54.9](https://github.com/emu198x/sega-master-system/compare/emu198x-runtime-sega-master-system-v0.54.8...emu198x-runtime-sega-master-system-v0.54.9) - 2026-12-30

### Fixed

- *(runtime)* keep a loaded state's cartridge through a reset

## [0.54.8](https://github.com/emu198x/sega-master-system/compare/emu198x-runtime-sega-master-system-v0.54.7...emu198x-runtime-sega-master-system-v0.54.8) - 2026-12-30

### Fixed

- *(runtime)* give a new cartridge its own save RAM

## [0.54.7](https://github.com/emu198x/sega-master-system/compare/emu198x-runtime-sega-master-system-v0.54.6...emu198x-runtime-sega-master-system-v0.54.7) - 2026-12-30

### Performance

- run the Master System and Game Gear with 55-59% less processor time

## [0.54.6](https://github.com/emu198x/sega-master-system/compare/emu198x-runtime-sega-master-system-v0.54.5...emu198x-runtime-sega-master-system-v0.54.6) - 2026-12-29

### Dependencies

- updated the following local packages: emu198x-machine-sega-master-system, emu198x-runtime-sega-master-system-class

## [0.54.5](https://github.com/emu198x/sega-master-system/compare/emu198x-runtime-sega-master-system-v0.54.4...emu198x-runtime-sega-master-system-v0.54.5) - 2026-12-23

### Dependencies

- updated the following local packages: emu198x-runtime-sega-master-system-class

## [0.54.4](https://github.com/emu198x/sega-master-system/compare/emu198x-runtime-sega-master-system-v0.54.3...emu198x-runtime-sega-master-system-v0.54.4) - 2026-12-23

### Added

- play the Game Gear in stereo

## [0.54.3](https://github.com/emu198x/sega-master-system/compare/emu198x-runtime-sega-master-system-v0.54.2...emu198x-runtime-sega-master-system-v0.54.3) - 2026-12-23

### Fixed

- show border colour changes as the beam reaches them

## [0.54.2](https://github.com/emu198x/sega-master-system/compare/emu198x-runtime-sega-master-system-v0.54.1...emu198x-runtime-sega-master-system-v0.54.2) - 2026-12-23

### Fixed

- draw background colour zero from its own palette

## [0.54.1](https://github.com/emu198x/sega-master-system/compare/emu198x-runtime-sega-master-system-v0.54.0...emu198x-runtime-sega-master-system-v0.54.1) - 2026-12-23

### Fixed

- show the project's homepage on crates.io

## [0.54.0](https://github.com/emu198x/sega-master-system/compare/emu198x-runtime-sega-master-system-v0.53.4...emu198x-runtime-sega-master-system-v0.54.0) - 2026-12-22

### Added

- [**breaking**] move the runtime to shell 0.45

## [0.53.4](https://github.com/emu198x/sega-master-system/compare/emu198x-runtime-sega-master-system-v0.53.3...emu198x-runtime-sega-master-system-v0.53.4) - 2026-12-17

### Dependencies

- updated the following local packages: emu198x-runtime-sega-master-system-class

### Changed

- First release under the `emu198x-runtime-sega-master-system` name. Until now the crate was
  `runtime-sega-master-system`, versioned with the Emu198x suite and unpublished.

### Added

- Persist changed Master System cartridge SRAM beside the ROM as a 32 KB `.sav` file

### Changed

- Advance live-machine snapshots to version 6 so cartridge SRAM survives save-state round trips; version 5 predates SRAM machine state
- Advance live-machine snapshots to version 3 and rehydrate the Z80 walker sequence before resumed execution; version 2 cannot preserve accepted interrupt response identity

## [0.2.0](https://github.com/emu198x/emu198x/releases/tag/runtime-sega-master-system-v0.2.0) - 2026-06-04

### Added

- Z80 group on the shared debug tools (9 machines + Sord M5)
- *(sms)* operational parity — runtime crate, MCP server, shell-backed script

### Other

- *(release)* independent per-machine versioning, baseline 0.2.0
- rustfmt the workspace clean
