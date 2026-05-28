//! A compact, well-tested CHIP-8 interpreter.
//!
//! The [`Chip8`] core is fully headless: it owns memory, registers, the
//! 64x32 framebuffer, timers, and a 16-key keypad, and exposes a single
//! [`Chip8::step`] for one fetch/decode/execute cycle plus
//! [`Chip8::tick_timers`] to advance the 60 Hz timers. Frontends (a window,
//! a GIF renderer, a test) drive it however they like.

mod cpu;
mod font;
pub mod roms;

pub use cpu::{Chip8, Quirks};

/// Display width in pixels.
pub const WIDTH: usize = 64;
/// Display height in pixels.
pub const HEIGHT: usize = 32;
/// Total framebuffer cells.
pub const PIXELS: usize = WIDTH * HEIGHT;

/// Where programs are loaded and execution begins.
pub const PROGRAM_START: usize = 0x200;
