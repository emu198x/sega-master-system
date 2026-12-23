# Original Sega board version-10 continuations

Captured from the unmodified machine/runtime at `796fde9e0` before the
ownership split, with the committed project-owned synthetic cartridges.
No commercial game or firmware is included. The recipe was
`emu198x-runtime-sega-master-system/examples/board_baseline.rs`, last present
at `de2595f`.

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

They were captured once more for 0.1.3, which draws the border as the beam
crosses it. A state now carries the top border already scanned for the next
frame, so each television model's grew; the Game Gear has no border.

Version 11 saves the Game Gear's stereo, so nothing writes version 10 any more
and these files are now fixed. They show that version-10 states still load and
carry on: every frame and audio sample has to match. The cartridge pans its one
tone to the left, so the Game Gear's left side has to match the mono recording.

- `sega-game-gear.after.state`: SHA-256 `5b12172426f0b2923bab809753c06632e92b1b23acfd054ffb5097ecb92c5e3e`
- `sega-game-gear.audio`: SHA-256 `9bc462a0f8b1f43cc99e82b3aa5e5ad532b71e2efb0b5d06bcc9715d0a2c0eb0`
- `sega-game-gear.frames`: SHA-256 `9f54843f7c8429f996364aafd451260af1b1e53f721ece7c80058315873e5838`
- `sega-game-gear.state`: SHA-256 `a03a82651c2cf43257f1a935c306d2b0dd9cfab3f2d4aee35ed8cc7be2078cf4`
- `sega-mark-iii.after.state`: SHA-256 `7d5d8b3981cb351a72c92df2746fc42ac4f3074094a40aa358aa28b381cf1b91`
- `sega-mark-iii.audio`: SHA-256 `9bc462a0f8b1f43cc99e82b3aa5e5ad532b71e2efb0b5d06bcc9715d0a2c0eb0`
- `sega-mark-iii.frames`: SHA-256 `63a071bd6e6263d4b8732785dc087a2b9ee091f8aa882cff2c889b036ed4c90d`
- `sega-mark-iii.state`: SHA-256 `105a9a22aafbc54e2a53663eb553d97a3c75c0af5fc5b417b297a5052a21efc2`
- `sega-master-system-1-ntsc.after.state`: SHA-256 `0c99defc97fc60a40d8ccf9b8dbe68b0f4ef212f4ab02398b2eff1f9e0589503`
- `sega-master-system-1-ntsc.audio`: SHA-256 `9bc462a0f8b1f43cc99e82b3aa5e5ad532b71e2efb0b5d06bcc9715d0a2c0eb0`
- `sega-master-system-1-ntsc.frames`: SHA-256 `63a071bd6e6263d4b8732785dc087a2b9ee091f8aa882cff2c889b036ed4c90d`
- `sega-master-system-1-ntsc.state`: SHA-256 `a4d7eca8395cc080f08bd4786525fc437dfa7d97d852550790774e0800500ede`
- `sega-master-system-1-pal.after.state`: SHA-256 `eebb03d07286929dd168696744ead6799dc3aea319d1068d9f42c38f3a73cfbf`
- `sega-master-system-1-pal.audio`: SHA-256 `56812e0358ed4b494849883b0f466e1fa6cd74800ac5826ef6565cae9a7b12e5`
- `sega-master-system-1-pal.frames`: SHA-256 `2f72550709c0635f58616ed7ae9f0c1b6a8cf5fabb55fc3a248cf48706ebdd74`
- `sega-master-system-1-pal.state`: SHA-256 `9305d116cb3e07370ae6af2395ea97f43ae5df1341746bdf4fa617b1f9b1649f`
- `sega-master-system-2-ntsc.after.state`: SHA-256 `5dcf8bef8b10d413ba3f6e5f8d429142cb194f244f59ea56d837ae5a78bca3df`
- `sega-master-system-2-ntsc.audio`: SHA-256 `9bc462a0f8b1f43cc99e82b3aa5e5ad532b71e2efb0b5d06bcc9715d0a2c0eb0`
- `sega-master-system-2-ntsc.frames`: SHA-256 `c8d58a4e7ab2b293ebe563d326a88a2007a6b9321926d9b09804ea7f8ac4e351`
- `sega-master-system-2-ntsc.state`: SHA-256 `a6ed38ca6e15dcb4f7bd6eaf521cefe0ddcbe6d887b3fe5b45666abe9c608301`
- `sega-master-system-2-pal.after.state`: SHA-256 `01bec74ef807f7eb523142d9b56b9d34afd8c3e2b60704827555196ee076da54`
- `sega-master-system-2-pal.audio`: SHA-256 `56812e0358ed4b494849883b0f466e1fa6cd74800ac5826ef6565cae9a7b12e5`
- `sega-master-system-2-pal.frames`: SHA-256 `54e6e7aefe20a5f344cfec36389139ae98946017b86286dfe8a009c32943a668`
- `sega-master-system-2-pal.state`: SHA-256 `e8889c959f5fa77d08ec12a820cd73b565a794762b575c2520183aa57db26ea0`
- `sega-master-system-japan-ntsc.after.state`: SHA-256 `3ffbe9a9d6280586dfb9c8be59373231867b76fcd3635ac6624e70209a2de626`
- `sega-master-system-japan-ntsc.audio`: SHA-256 `ab0985dcc6461a4fafee93d658299ba876ec7c4c146103e90952fb5705727916`
- `sega-master-system-japan-ntsc.frames`: SHA-256 `c8d58a4e7ab2b293ebe563d326a88a2007a6b9321926d9b09804ea7f8ac4e351`
- `sega-master-system-japan-ntsc.state`: SHA-256 `2ea3a3f4ad74c39fbb3374dee73ef95ca69e0b9904a48abeafc7670ae3c580db`
- `sega-master-system-ntsc.after.state`: SHA-256 `eb4145eda727530d03a31495c0114b1d93c6f8e20368f65b7e47eef4809080c8`
- `sega-master-system-ntsc.audio`: SHA-256 `9bc462a0f8b1f43cc99e82b3aa5e5ad532b71e2efb0b5d06bcc9715d0a2c0eb0`
- `sega-master-system-ntsc.frames`: SHA-256 `c8d58a4e7ab2b293ebe563d326a88a2007a6b9321926d9b09804ea7f8ac4e351`
- `sega-master-system-ntsc.state`: SHA-256 `2e2c3c4599c71da920cda8a3e53e9ef769dab4c5b7ca535d55c01c8f21838f1a`
- `sega-master-system-pal.after.state`: SHA-256 `541ac725fb8aee04678b6e4ccc0cf83f16fd7bd197db28f422b3225df87aa5db`
- `sega-master-system-pal.audio`: SHA-256 `56812e0358ed4b494849883b0f466e1fa6cd74800ac5826ef6565cae9a7b12e5`
- `sega-master-system-pal.frames`: SHA-256 `54e6e7aefe20a5f344cfec36389139ae98946017b86286dfe8a009c32943a668`
- `sega-master-system-pal.state`: SHA-256 `f9a6f82bb94e4ca87267a884f993837e30bd8defb415ca211b9b874b85f8509a`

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
not establish commercial-game compatibility. SMS
compatibility mode #1932 remains separate accuracy work.

`emu198x-machine-sega-game-gear/tests/ristar_stereo.rs` does the same for
sound. It runs the first 20 seconds of TOSEC's "Ristar (1995)(Sega)" (524288
bytes, CRC32 `efe65b3b`, SHA-1 `d0d950097471553b6a96dc9cf0fb14ddb3a7dda2`) and
checks that its opening plays differently on the left and right. It shows that
panning reaches the output, not that the levels match a real Game Gear.
