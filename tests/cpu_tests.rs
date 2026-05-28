use chip8::Chip8;

/// Run a ROM for a fixed number of instructions.
fn run(rom: &[u8], steps: usize) -> Chip8 {
    let mut vm = Chip8::new();
    vm.load_rom(rom);
    for _ in 0..steps {
        vm.step();
    }
    vm
}

#[test]
fn load_immediate_and_add() {
    // 6A05  VA = 5
    // 7A03  VA += 3
    let vm = run(&[0x6A, 0x05, 0x7A, 0x03], 2);
    assert_eq!(vm.reg(0xA), 8);
}

#[test]
fn set_index() {
    // A123  I = 0x123
    let vm = run(&[0xA1, 0x23], 1);
    assert_eq!(vm.index(), 0x123);
}

#[test]
fn skip_if_equal_advances_pc() {
    // 6005  V0 = 5
    // 3005  skip next if V0 == 5
    let vm = run(&[0x60, 0x05, 0x30, 0x05], 2);
    // start 0x200, +2 (set), +2 (skip op), +2 (the skip itself) = 0x206
    assert_eq!(vm.pc(), 0x206);
}

#[test]
fn add_sets_carry() {
    // 60FF  V0 = 255
    // 6101  V1 = 1
    // 8014  V0 += V1
    let vm = run(&[0x60, 0xFF, 0x61, 0x01, 0x80, 0x14], 3);
    assert_eq!(vm.reg(0), 0x00);
    assert_eq!(vm.reg(0xF), 1, "carry flag should be set on overflow");
}

#[test]
fn subtract_sets_no_borrow() {
    // 6005  V0 = 5
    // 6103  V1 = 3
    // 8015  V0 -= V1   (VF = 1 when there is NO borrow)
    let vm = run(&[0x60, 0x05, 0x61, 0x03, 0x80, 0x15], 3);
    assert_eq!(vm.reg(0), 2);
    assert_eq!(vm.reg(0xF), 1);
}

#[test]
fn bcd_decomposition() {
    // 60FE  V0 = 254
    // A300  I = 0x300
    // F033  store BCD of V0 at I, I+1, I+2
    let vm = run(&[0x60, 0xFE, 0xA3, 0x00, 0xF0, 0x33], 3);
    assert_eq!(vm.peek(0x300), 2);
    assert_eq!(vm.peek(0x301), 5);
    assert_eq!(vm.peek(0x302), 4);
}

#[test]
fn draw_sets_pixels_then_collides() {
    // 6000  V0 = 0        (digit 0 and x = 0)
    // 6100  V1 = 0        (y = 0)
    // F029  I = font sprite for V0 (the "0" glyph)
    // D015  draw 5 rows at (V0, V1)
    // D015  draw again at the same spot
    let rom = &[0x60, 0x00, 0x61, 0x00, 0xF0, 0x29, 0xD0, 0x15, 0xD0, 0x15];

    let vm = run(rom, 4); // through the first draw
    assert!(vm.pixel(0, 0), "top-left of the '0' glyph should be lit");
    assert_eq!(vm.reg(0xF), 0, "no collision on first draw");

    let mut vm = vm;
    vm.step(); // second draw over the same pixels
    assert!(!vm.pixel(0, 0), "XOR should clear the pixel");
    assert_eq!(vm.reg(0xF), 1, "collision flag should be set");
}

#[test]
fn clear_screen() {
    // Draw the "0" glyph, then 00E0 to clear.
    // 6000 6100 F029 D015 00E0
    let rom = &[0x60, 0x00, 0x61, 0x00, 0xF0, 0x29, 0xD0, 0x15, 0x00, 0xE0];
    let vm = run(rom, 5);
    assert!(!vm.pixel(0, 0), "screen should be blank after 00E0");
}

#[test]
fn jump_sets_pc() {
    // 1234  jump 0x234
    let vm = run(&[0x12, 0x34], 1);
    assert_eq!(vm.pc(), 0x234);
}

#[test]
fn call_and_return() {
    // 200: 2206  call 0x206
    // 202: 1202  jump 0x202 (spin, shouldn't reach in our step budget after return path)
    // 204: 0000  padding
    // 206: 00EE  return
    let rom = &[0x22, 0x06, 0x12, 0x02, 0x00, 0x00, 0x00, 0xEE];
    let mut vm = Chip8::new();
    vm.load_rom(rom);
    vm.step(); // call -> pc = 0x206
    assert_eq!(vm.pc(), 0x206);
    vm.step(); // return -> pc = 0x202
    assert_eq!(vm.pc(), 0x202);
}
