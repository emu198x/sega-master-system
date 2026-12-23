# Original Sega board version-10 continuations

Captured from the unmodified machine/runtime at `796fde9e0` before the
ownership split, with the committed project-owned synthetic cartridges.
No commercial game or firmware is included. The reproducible recipe is
`emu198x-runtime-sega-master-system/examples/board_baseline.rs`.

Each existing model has its original complete runtime save, the save after
three actual native boundaries, every emitted frame (dimensions, format,
timestamp and all pixels), and every emitted float audio sample bit.
The state includes active mapper/SRAM/controller/Light Phaser state, the
Japanese board's keyed-on FM channel and the Game Gear's asymmetric stereo,
Start and LCD path. Each audio reference contains a nonzero signal. Prior host
audio is drained before capture. The legacy seven-value execution enum and
nine model IDs are preserved independently. Replay checks original live
construction and restoration against these files.

The states were captured again when `emu198x-sega-315-5124` 0.1.2 began to
draw background colour zero from its own palette, because the cartridges now
set that colour too. Each differs from the original in 33 to 37 bytes, for the
longer program and the extra palette entry. The frames and audio are still the
original files, and still match.

- `sega-game-gear.after.state`: SHA-256 `5b12172426f0b2923bab809753c06632e92b1b23acfd054ffb5097ecb92c5e3e`
- `sega-game-gear.audio`: SHA-256 `9bc462a0f8b1f43cc99e82b3aa5e5ad532b71e2efb0b5d06bcc9715d0a2c0eb0`
- `sega-game-gear.frames`: SHA-256 `9f54843f7c8429f996364aafd451260af1b1e53f721ece7c80058315873e5838`
- `sega-game-gear.state`: SHA-256 `a03a82651c2cf43257f1a935c306d2b0dd9cfab3f2d4aee35ed8cc7be2078cf4`
- `sega-mark-iii.after.state`: SHA-256 `871ae4b57ad5e5a04c5977f859a8c0b8e1bbbedf55432931ac159e8a509f8424`
- `sega-mark-iii.audio`: SHA-256 `9bc462a0f8b1f43cc99e82b3aa5e5ad532b71e2efb0b5d06bcc9715d0a2c0eb0`
- `sega-mark-iii.frames`: SHA-256 `63a071bd6e6263d4b8732785dc087a2b9ee091f8aa882cff2c889b036ed4c90d`
- `sega-mark-iii.state`: SHA-256 `33d190d0b00847b5e13144171710367fe4b61988d691b9212815bed3ca1a12af`
- `sega-master-system-1-ntsc.after.state`: SHA-256 `7d3b4b0c0e6aa2a392772a4f02e4dea61b4270678fd2c833944a5e42062165f1`
- `sega-master-system-1-ntsc.audio`: SHA-256 `9bc462a0f8b1f43cc99e82b3aa5e5ad532b71e2efb0b5d06bcc9715d0a2c0eb0`
- `sega-master-system-1-ntsc.frames`: SHA-256 `63a071bd6e6263d4b8732785dc087a2b9ee091f8aa882cff2c889b036ed4c90d`
- `sega-master-system-1-ntsc.state`: SHA-256 `8cd9ccfb519fff99172e229a39201cd649d80042c0e709d3a8265113ede98737`
- `sega-master-system-1-pal.after.state`: SHA-256 `2a8dc383db30b6e21c2e33e701fd941a3cf37ee0335d1dc188ea24814de98fa6`
- `sega-master-system-1-pal.audio`: SHA-256 `56812e0358ed4b494849883b0f466e1fa6cd74800ac5826ef6565cae9a7b12e5`
- `sega-master-system-1-pal.frames`: SHA-256 `2f72550709c0635f58616ed7ae9f0c1b6a8cf5fabb55fc3a248cf48706ebdd74`
- `sega-master-system-1-pal.state`: SHA-256 `2f118632019177a0272645ebd0046fc86c98f458b55f9eec5c4b5c6af3c533c9`
- `sega-master-system-2-ntsc.after.state`: SHA-256 `dc0fb545def0a7e83f4e5e55572c6a7a4f7753dc7458d10def3eba00f36471ea`
- `sega-master-system-2-ntsc.audio`: SHA-256 `9bc462a0f8b1f43cc99e82b3aa5e5ad532b71e2efb0b5d06bcc9715d0a2c0eb0`
- `sega-master-system-2-ntsc.frames`: SHA-256 `c8d58a4e7ab2b293ebe563d326a88a2007a6b9321926d9b09804ea7f8ac4e351`
- `sega-master-system-2-ntsc.state`: SHA-256 `35b5fb9c2462c924ec43881401c1b7e7157c4fd82b48c041dbb4f5f8724e2f7e`
- `sega-master-system-2-pal.after.state`: SHA-256 `da81a6035012ac1e202a20990c545f8821f3832bf1d875b41685da9a4f3ef993`
- `sega-master-system-2-pal.audio`: SHA-256 `56812e0358ed4b494849883b0f466e1fa6cd74800ac5826ef6565cae9a7b12e5`
- `sega-master-system-2-pal.frames`: SHA-256 `54e6e7aefe20a5f344cfec36389139ae98946017b86286dfe8a009c32943a668`
- `sega-master-system-2-pal.state`: SHA-256 `88cd06598c87c1e1879b8197e9090db6304e522ba903154005cd04bc02dbdfda`
- `sega-master-system-japan-ntsc.after.state`: SHA-256 `365c4fbdeb127808cc0ed0d1ebb2a3ce2808b09c4a2689882453b71a58c22116`
- `sega-master-system-japan-ntsc.audio`: SHA-256 `ab0985dcc6461a4fafee93d658299ba876ec7c4c146103e90952fb5705727916`
- `sega-master-system-japan-ntsc.frames`: SHA-256 `c8d58a4e7ab2b293ebe563d326a88a2007a6b9321926d9b09804ea7f8ac4e351`
- `sega-master-system-japan-ntsc.state`: SHA-256 `9383737e2ca87cb8134bc3166003287dcc1e0c959962fe98d83f31997c0dab19`
- `sega-master-system-ntsc.after.state`: SHA-256 `812ac6a50a4d418140ea1e8f7eb6ae80e307ca17d58f712d9c80671d7c82a4b6`
- `sega-master-system-ntsc.audio`: SHA-256 `9bc462a0f8b1f43cc99e82b3aa5e5ad532b71e2efb0b5d06bcc9715d0a2c0eb0`
- `sega-master-system-ntsc.frames`: SHA-256 `c8d58a4e7ab2b293ebe563d326a88a2007a6b9321926d9b09804ea7f8ac4e351`
- `sega-master-system-ntsc.state`: SHA-256 `6be1a3086309aed1d9230e75da4d5445ea5e4f6fff0fb204cabe59ec2f7ed615`
- `sega-master-system-pal.after.state`: SHA-256 `a1e8d274f46b7732f71877aeff4300ffb01ea76bdc187d959a6d951fc2ec574c`
- `sega-master-system-pal.audio`: SHA-256 `56812e0358ed4b494849883b0f466e1fa6cd74800ac5826ef6565cae9a7b12e5`
- `sega-master-system-pal.frames`: SHA-256 `54e6e7aefe20a5f344cfec36389139ae98946017b86286dfe8a009c32943a668`
- `sega-master-system-pal.state`: SHA-256 `f2c4dc6b716e6bc93ad0f8e7693d457279e5a091154e0cf221d17e31d53ea5fa`

## External Game Gear check

`emu198x-machine-sega-game-gear/tests/sonic_boot.rs` uses Sonic the Hedgehog Rev 0
from a local immutable cartridge copy. MAME's `hash/gamegear.xml` identifies
it as 262144 bytes, CRC32 `3e31cb8c`, SHA-1
`8923295c96b2e05da0a83a827fd709b033fc7332`. The identified local dump's
SHA-256 is `dd605c17c8d24b2db9928beff6d8294fd84184b31c2fa92760ae691db84fd569`.
The test checks the complete file's size and SHA-256 identity before execution,
then hashes every output pixel at the checkpoints below. It uses the existing
workspace `sha2` 0.11 as an explicitly approved test-only dependency.

Before fixing the expectations, the original raw engine and new concrete
owner were run side by side through 1800 frames; all sampled pixels agreed.
The title at frame 600 and attract map at frame 1200 were inspected and their
entire 160×144 ARGB32 little-endian output was hashed. SHA-256 identities:

- Frame 600: `db8c9f067ade6129c8694c14b225d1da89648012f9dcdc252437015f88bc734b`
- Frame 1200: `b0eab2e156a7a6fab54d17fece4ebbd5c62077ba3b0812036640b96609399a1a`

The public CI test is explicitly fixture-dependent; a missing cartridge does
not establish commercial-game compatibility. Stereo #149/#220 and SMS
compatibility mode #1932 remain separate accuracy work.
