//! Windowed CHIP-8 player. Build with `--features gui`.
//!
//! Usage: chip8 [ROM] [--cps N]
//! ROM is a built-in name (`bouncer`, `skull`) or a path to a `.ch8` file.
//!
//! Keypad (CHIP-8 -> keyboard):
//!   1 2 3 C      1 2 3 4
//!   4 5 6 D  =>  Q W E R
//!   7 8 9 E      A S D F
//!   A 0 B F      Z X C V

use chip8::{roms, Chip8, HEIGHT, WIDTH};
use minifb::{Key, Scale, Window, WindowOptions};

const ON: u32 = 0x00_00E5FF;
const OFF: u32 = 0x00_0A0E14;

// (CHIP-8 key, keyboard key)
const KEYMAP: [(usize, Key); 16] = [
    (0x1, Key::Key1),
    (0x2, Key::Key2),
    (0x3, Key::Key3),
    (0xC, Key::Key4),
    (0x4, Key::Q),
    (0x5, Key::W),
    (0x6, Key::E),
    (0xD, Key::R),
    (0x7, Key::A),
    (0x8, Key::S),
    (0x9, Key::D),
    (0xE, Key::F),
    (0xA, Key::Z),
    (0x0, Key::X),
    (0xB, Key::C),
    (0xF, Key::V),
];

fn main() {
    let mut rom_name = "bouncer".to_string();
    let mut cps: u32 = 10;
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--cps" => cps = it.next().and_then(|s| s.parse().ok()).unwrap_or(cps),
            "-h" | "--help" => {
                eprintln!("usage: chip8 [ROM] [--cps N]   (built-ins: bouncer, skull)");
                return;
            }
            other => rom_name = other.to_string(),
        }
    }

    let rom = roms::builtin(&rom_name)
        .map(|b| b.to_vec())
        .or_else(|| std::fs::read(&rom_name).ok())
        .unwrap_or_else(|| {
            eprintln!("could not load ROM '{rom_name}' (built-ins: bouncer, skull)");
            std::process::exit(1);
        });

    let mut vm = Chip8::new();
    vm.load_rom(&rom);

    let mut window = Window::new(
        "chip8 — esc to quit",
        WIDTH,
        HEIGHT,
        WindowOptions {
            scale: Scale::X16,
            ..WindowOptions::default()
        },
    )
    .expect("failed to open window");
    window.set_target_fps(60);

    let mut buffer = vec![OFF; WIDTH * HEIGHT];

    while window.is_open() && !window.is_key_down(Key::Escape) {
        for (chip_key, kb_key) in KEYMAP {
            vm.set_key(chip_key, window.is_key_down(kb_key));
        }

        for _ in 0..cps {
            vm.step();
        }
        vm.tick_timers();

        if vm.draw_dirty {
            let fb = vm.framebuffer();
            for (px, cell) in buffer.iter_mut().enumerate() {
                *cell = if fb[px] { ON } else { OFF };
            }
            vm.draw_dirty = false;
        }

        window
            .update_with_buffer(&buffer, WIDTH, HEIGHT)
            .expect("frame update failed");
    }
}
