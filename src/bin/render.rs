//! Headless renderer. Runs a ROM for a number of 60 Hz frames and writes an
//! animated GIF (and optionally a still PNG) of the display — no window needed,
//! so it works in CI and on a server.
//!
//! Usage:
//!   chip8-render [ROM] [--out demo.gif] [--png frame.png] [--frames N]
//!                [--cps N] [--scale N] [--frame-at N]
//!
//! ROM is a built-in name (`bouncer`, `skull`) or a path to a `.ch8` file.

use std::fs::File;
use std::process::exit;

use chip8::{roms, Chip8, HEIGHT, WIDTH};
use image::codecs::gif::{GifEncoder, Repeat};
use image::{Delay, Frame, ImageBuffer, Rgba, RgbaImage};

// Palette shared with the netviz viewer: neon cyan on near-black.
const ON: Rgba<u8> = Rgba([0x00, 0xE5, 0xFF, 0xFF]);
const OFF: Rgba<u8> = Rgba([0x0A, 0x0E, 0x14, 0xFF]);

struct Args {
    rom: String,
    gif: String,
    png: Option<String>,
    frames: u32,
    cps: u32,
    scale: u32,
    frame_at: u32,
}

fn parse_args() -> Args {
    let mut a = Args {
        rom: "bouncer".into(),
        gif: "docs/demo.gif".into(),
        png: None,
        frames: 180,
        cps: 10,
        scale: 10,
        frame_at: 60,
    };
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--out" => a.gif = it.next().unwrap_or(a.gif),
            "--png" => a.png = it.next(),
            "--frames" => a.frames = it.next().and_then(|s| s.parse().ok()).unwrap_or(a.frames),
            "--cps" => a.cps = it.next().and_then(|s| s.parse().ok()).unwrap_or(a.cps),
            "--scale" => a.scale = it.next().and_then(|s| s.parse().ok()).unwrap_or(a.scale),
            "--frame-at" => {
                a.frame_at = it.next().and_then(|s| s.parse().ok()).unwrap_or(a.frame_at)
            }
            "-h" | "--help" => {
                eprintln!("usage: chip8-render [ROM] [--out gif] [--png png] [--frames N] [--cps N] [--scale N] [--frame-at N]");
                exit(0);
            }
            other => a.rom = other.to_string(),
        }
    }
    a
}

fn load(rom: &str) -> Vec<u8> {
    if let Some(b) = roms::builtin(rom) {
        return b.to_vec();
    }
    match std::fs::read(rom) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("could not load ROM '{rom}': {e}");
            eprintln!("built-ins: bouncer, skull");
            exit(1);
        }
    }
}

fn render_frame(vm: &Chip8, scale: u32) -> RgbaImage {
    let fb = vm.framebuffer();
    ImageBuffer::from_fn(WIDTH as u32 * scale, HEIGHT as u32 * scale, |x, y| {
        let px = (x / scale) as usize;
        let py = (y / scale) as usize;
        if fb[py * WIDTH + px] {
            ON
        } else {
            OFF
        }
    })
}

fn main() {
    let args = parse_args();
    let rom = load(&args.rom);

    let mut vm = Chip8::new();
    vm.load_rom(&rom);

    let file = File::create(&args.gif).unwrap_or_else(|e| {
        eprintln!("cannot create {}: {e}", args.gif);
        exit(1);
    });
    let mut encoder = GifEncoder::new_with_speed(file, 30);
    encoder.set_repeat(Repeat::Infinite).ok();

    let mut saved_png = false;
    for f in 0..args.frames {
        for _ in 0..args.cps {
            vm.step();
        }
        vm.tick_timers();

        let buf = render_frame(&vm, args.scale);

        if let (Some(path), true) = (&args.png, f == args.frame_at) {
            buf.save(path).unwrap_or_else(|e| {
                eprintln!("cannot write {path}: {e}");
                exit(1);
            });
            saved_png = true;
        }

        // ~30 fps playback (every other 60 Hz frame would be 33 ms; keep it lively).
        let frame = Frame::from_parts(buf, 0, 0, Delay::from_numer_denom_ms(33, 1));
        encoder.encode_frame(frame).unwrap_or_else(|e| {
            eprintln!("gif encode failed: {e}");
            exit(1);
        });
    }
    drop(encoder);

    println!(
        "rendered {} frames of '{}' -> {} ({}x{}, {} cyc/frame)",
        args.frames,
        args.rom,
        args.gif,
        WIDTH as u32 * args.scale,
        HEIGHT as u32 * args.scale,
        args.cps
    );
    if saved_png {
        println!("still frame -> {}", args.png.unwrap());
    }
}
