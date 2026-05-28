# chip8

A **CHIP-8 emulator** in Rust — a tiny virtual machine with registers, 4K of
memory, a fetch/decode/execute loop, 60 Hz timers, XOR sprite blitting, and a
16-key hex keypad. The core is fully headless and unit-tested; on top of it sit
a windowed player and a headless GIF renderer.

![bouncing demo](docs/demo.gif)

That ball is an **original, hand-assembled ROM** (`src/roms.rs`) — raw CHIP-8
bytecode that XOR-draws a sprite, waits on the delay timer, erases, moves, and
flips its velocity at each wall. There's a static one too:

![skull](docs/skull.png)

## Why it's neat

- **A real little CPU.** All 35 standard opcodes: arithmetic with carry/borrow,
  subroutines and a call stack, indexed memory loads/stores, BCD, the font
  sprites, random, timers, and `DXYN` XOR drawing with the `VF` collision flag.
- **Headless core, swappable frontends.** [`Chip8`] owns the machine state and
  exposes `step()` + `tick_timers()`. A window, a GIF renderer, and the test
  suite all drive the same core.
- **No ROM-licensing weirdness.** Ships with original demo programs authored
  byte-by-byte, and loads any standard `.ch8` file you point it at.
- **Configurable quirks.** The handful of opcodes that historically differed
  between CHIP-8 platforms (shift, load/store `I`, jump) are toggleable via
  [`Quirks`], defaulted to what most modern ROMs expect.

## Quickstart

Requires Rust (stable). Install from [rustup.rs](https://rustup.rs).

**Play in a window** (needs the `gui` feature):

```bash
cargo run --release --features gui --bin chip8 -- bouncer
cargo run --release --features gui --bin chip8 -- skull
cargo run --release --features gui --bin chip8 -- path/to/game.ch8 --cps 15
```

**Render a GIF** (headless, no window — what produced the images above):

```bash
cargo run --release --bin chip8-render -- bouncer --out docs/demo.gif --png docs/frame.png
```

**Run the tests:**

```bash
cargo test
```

## Keypad

The CHIP-8 hex keypad maps to the left of a QWERTY keyboard:

```
 CHIP-8           keyboard
 1 2 3 C          1 2 3 4
 4 5 6 D    <->   Q W E R
 7 8 9 E          A S D F
 A 0 B F          Z X C V
```

Press **Esc** to quit.

## How it works

```
ROM ─▶ load at 0x200 ─▶ step():  fetch 2 bytes ─▶ decode nibbles ─▶ execute
                                      ▲                                  │
                                      └──── 60 Hz: tick_timers() ────────┘
                                                                         │
                          framebuffer (64x32 bool) ◀── DXYN XOR blit ────┘
```

- **`src/cpu.rs`** — the `Chip8` struct and every opcode. Sprite drawing XORs
  into a `[bool; 64*32]` framebuffer and sets `VF` when a lit pixel is turned
  off. A small dependency-free xorshift backs `CXNN`.
- **`src/font.rs`** — the standard hex fontset, loaded at `0x50` so `FX29` can
  point `I` at any digit's glyph.
- **`src/roms.rs`** — the hand-assembled demo programs, with disassembly in the
  comments.
- **`src/bin/play.rs`** — the `minifb` window + keyboard input (feature `gui`).
- **`src/bin/render.rs`** — runs a ROM headless and encodes frames to GIF/PNG.

### Timing

The frontends run `--cps` CPU cycles per 60 Hz frame (default 10, i.e. ~600
instructions/sec) and call `tick_timers()` once per frame. Bump `--cps` for
games that feel sluggish.

## Opcode coverage

`0NNN` is intentionally ignored (legacy machine-code calls). Everything else is
implemented: `00E0 00EE 1NNN 2NNN 3XNN 4XNN 5XY0 6XNN 7XNN 8XY[0-7,E] 9XY0
ANNN BNNN CXNN DXYN EX9E EXA1 FX07 FX0A FX15 FX18 FX1E FX29 FX33 FX55 FX65`.

## Roadmap

- [ ] Audio (beep while the sound timer is non-zero)
- [ ] SUPER-CHIP / XO-CHIP extensions (128x64, more registers)
- [ ] A built-in mini-assembler so demo ROMs read as mnemonics, not hex
- [ ] Save/load machine state; step debugger with a register view

## License

MIT — see [LICENSE](LICENSE).
