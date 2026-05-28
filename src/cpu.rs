//! The CHIP-8 virtual machine.

use crate::font::{FONTSET, FONT_START};
use crate::{HEIGHT, PIXELS, PROGRAM_START, WIDTH};

/// Configurable behaviors that historically differed between CHIP-8 platforms.
/// The defaults match what the majority of modern ROMs expect.
#[derive(Clone, Copy, Debug)]
pub struct Quirks {
    /// `8XY6`/`8XYE` shift `VX` in place (true) instead of `VY` into `VX` (false).
    pub shift_in_place: bool,
    /// `FX55`/`FX65` leave `I` unchanged (true) instead of incrementing it (false).
    pub load_store_keeps_i: bool,
    /// `BNNN` jumps to `NNN + V0` (true) instead of the SUPER-CHIP `BXNN` form (false).
    pub jump_v0: bool,
}

impl Default for Quirks {
    fn default() -> Self {
        Quirks {
            shift_in_place: true,
            load_store_keeps_i: true,
            jump_v0: true,
        }
    }
}

pub struct Chip8 {
    mem: [u8; 4096],
    v: [u8; 16], // general registers V0-VF
    i: u16,      // index register
    pc: u16,     // program counter
    stack: [u16; 16],
    sp: usize,
    delay: u8,
    sound: u8,
    keys: [bool; 16],
    display: [bool; PIXELS],
    rng: u32,                       // xorshift state
    waiting_for_key: Option<usize>, // FX0A: register awaiting a keypress
    quirks: Quirks,
    pub draw_dirty: bool, // set when the framebuffer changes
}

impl Default for Chip8 {
    fn default() -> Self {
        Self::new()
    }
}

impl Chip8 {
    pub fn new() -> Self {
        Self::with_quirks(Quirks::default())
    }

    pub fn with_quirks(quirks: Quirks) -> Self {
        let mut mem = [0u8; 4096];
        mem[FONT_START..FONT_START + FONTSET.len()].copy_from_slice(&FONTSET);
        Chip8 {
            mem,
            v: [0; 16],
            i: 0,
            pc: PROGRAM_START as u16,
            stack: [0; 16],
            sp: 0,
            delay: 0,
            sound: 0,
            keys: [false; 16],
            display: [false; PIXELS],
            rng: 0x1234_5678,
            waiting_for_key: None,
            quirks,
            draw_dirty: true,
        }
    }

    /// Load a program into memory at 0x200.
    pub fn load_rom(&mut self, rom: &[u8]) {
        let end = (PROGRAM_START + rom.len()).min(self.mem.len());
        self.mem[PROGRAM_START..end].copy_from_slice(&rom[..end - PROGRAM_START]);
    }

    /// The 64x32 framebuffer; `true` means the pixel is on.
    pub fn framebuffer(&self) -> &[bool; PIXELS] {
        &self.display
    }

    /// True while the sound timer is non-zero (frontend should beep).
    pub fn beeping(&self) -> bool {
        self.sound > 0
    }

    pub fn set_key(&mut self, key: usize, pressed: bool) {
        if key < 16 {
            // Satisfy a pending FX0A on a key *press*.
            if pressed {
                if let Some(reg) = self.waiting_for_key.take() {
                    self.v[reg] = key as u8;
                }
            }
            self.keys[key] = pressed;
        }
    }

    /// Decrement the delay and sound timers; call at 60 Hz.
    pub fn tick_timers(&mut self) {
        self.delay = self.delay.saturating_sub(1);
        self.sound = self.sound.saturating_sub(1);
    }

    fn rand(&mut self) -> u8 {
        // xorshift32 — small, fast, dependency-free.
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x & 0xFF) as u8
    }

    /// Execute one instruction. While waiting on `FX0A`, this is a no-op so the
    /// frontend can keep ticking timers and polling input.
    pub fn step(&mut self) {
        if self.waiting_for_key.is_some() {
            return;
        }
        let pc = self.pc as usize;
        let hi = self.mem[pc] as u16;
        let lo = self.mem[pc + 1] as u16;
        let op = (hi << 8) | lo;
        self.pc = self.pc.wrapping_add(2);
        self.execute(op);
    }

    fn execute(&mut self, op: u16) {
        let nnn = op & 0x0FFF;
        let nn = (op & 0x00FF) as u8;
        let n = (op & 0x000F) as usize;
        let x = ((op & 0x0F00) >> 8) as usize;
        let y = ((op & 0x00F0) >> 4) as usize;

        match op & 0xF000 {
            0x0000 => match op {
                0x00E0 => {
                    self.display = [false; PIXELS];
                    self.draw_dirty = true;
                }
                0x00EE => {
                    self.sp = self.sp.wrapping_sub(1);
                    self.pc = self.stack[self.sp];
                }
                _ => {} // 0NNN (machine code call) — ignored
            },
            0x1000 => self.pc = nnn,
            0x2000 => {
                self.stack[self.sp] = self.pc;
                self.sp += 1;
                self.pc = nnn;
            }
            0x3000 if self.v[x] == nn => self.pc += 2, // skip if VX == NN
            0x4000 if self.v[x] != nn => self.pc += 2, // skip if VX != NN
            0x5000 if self.v[x] == self.v[y] => self.pc += 2, // skip if VX == VY
            0x6000 => self.v[x] = nn,
            0x7000 => self.v[x] = self.v[x].wrapping_add(nn),
            0x8000 => self.arithmetic(op, x, y),
            0x9000 if self.v[x] != self.v[y] => self.pc += 2, // skip if VX != VY
            0xA000 => self.i = nnn,
            0xB000 => {
                let base = if self.quirks.jump_v0 {
                    self.v[0]
                } else {
                    self.v[x]
                } as u16;
                self.pc = nnn + base;
            }
            0xC000 => {
                let r = self.rand();
                self.v[x] = r & nn;
            }
            0xD000 => self.draw(x, y, n),
            0xE000 => match nn {
                0x9E if self.keys[self.v[x] as usize & 0xF] => self.pc += 2,
                0xA1 if !self.keys[self.v[x] as usize & 0xF] => self.pc += 2,
                _ => {}
            },
            0xF000 => self.misc(op, x),
            _ => {}
        }
    }

    fn arithmetic(&mut self, op: u16, x: usize, y: usize) {
        match op & 0x000F {
            0x0 => self.v[x] = self.v[y],
            0x1 => self.v[x] |= self.v[y],
            0x2 => self.v[x] &= self.v[y],
            0x3 => self.v[x] ^= self.v[y],
            0x4 => {
                let (res, carry) = self.v[x].overflowing_add(self.v[y]);
                self.v[x] = res;
                self.v[0xF] = carry as u8;
            }
            0x5 => {
                let (res, borrow) = self.v[x].overflowing_sub(self.v[y]);
                self.v[x] = res;
                self.v[0xF] = (!borrow) as u8;
            }
            0x6 => {
                let src = if self.quirks.shift_in_place {
                    self.v[x]
                } else {
                    self.v[y]
                };
                let bit = src & 1;
                self.v[x] = src >> 1;
                self.v[0xF] = bit;
            }
            0x7 => {
                let (res, borrow) = self.v[y].overflowing_sub(self.v[x]);
                self.v[x] = res;
                self.v[0xF] = (!borrow) as u8;
            }
            0xE => {
                let src = if self.quirks.shift_in_place {
                    self.v[x]
                } else {
                    self.v[y]
                };
                let bit = (src >> 7) & 1;
                self.v[x] = src << 1;
                self.v[0xF] = bit;
            }
            _ => {}
        }
    }

    fn misc(&mut self, op: u16, x: usize) {
        match op & 0x00FF {
            0x07 => self.v[x] = self.delay,
            0x0A => self.waiting_for_key = Some(x), // FX0A: park until a key press
            0x15 => self.delay = self.v[x],
            0x18 => self.sound = self.v[x],
            0x1E => self.i = self.i.wrapping_add(self.v[x] as u16),
            0x29 => self.i = (FONT_START as u16) + (self.v[x] as u16 & 0xF) * 5,
            0x33 => {
                let val = self.v[x];
                let base = self.i as usize;
                self.mem[base] = val / 100;
                self.mem[base + 1] = (val / 10) % 10;
                self.mem[base + 2] = val % 10;
            }
            0x55 => {
                for r in 0..=x {
                    self.mem[self.i as usize + r] = self.v[r];
                }
                if !self.quirks.load_store_keeps_i {
                    self.i += x as u16 + 1;
                }
            }
            0x65 => {
                for r in 0..=x {
                    self.v[r] = self.mem[self.i as usize + r];
                }
                if !self.quirks.load_store_keeps_i {
                    self.i += x as u16 + 1;
                }
            }
            _ => {}
        }
    }

    /// `DXYN`: XOR an N-row sprite at (VX, VY); VF flags a pixel collision.
    /// The start position wraps; rows/columns that run off the edge are clipped.
    fn draw(&mut self, x: usize, y: usize, n: usize) {
        let ox = self.v[x] as usize % WIDTH;
        let oy = self.v[y] as usize % HEIGHT;
        self.v[0xF] = 0;
        for row in 0..n {
            let py = oy + row;
            if py >= HEIGHT {
                break;
            }
            let bits = self.mem[self.i as usize + row];
            for col in 0..8 {
                if py >= HEIGHT {
                    break;
                }
                let px = ox + col;
                if px >= WIDTH {
                    break;
                }
                if (bits >> (7 - col)) & 1 == 1 {
                    let idx = py * WIDTH + px;
                    if self.display[idx] {
                        self.v[0xF] = 1; // turning a lit pixel off = collision
                    }
                    self.display[idx] ^= true;
                }
            }
        }
        self.draw_dirty = true;
    }

    // ---- introspection helpers (used by tests) ----
    #[doc(hidden)]
    pub fn reg(&self, i: usize) -> u8 {
        self.v[i]
    }
    #[doc(hidden)]
    pub fn index(&self) -> u16 {
        self.i
    }
    #[doc(hidden)]
    pub fn pc(&self) -> u16 {
        self.pc
    }
    #[doc(hidden)]
    pub fn pixel(&self, px: usize, py: usize) -> bool {
        self.display[py * WIDTH + px]
    }
    #[doc(hidden)]
    pub fn peek(&self, addr: usize) -> u8 {
        self.mem[addr]
    }
}
