//! Original, hand-assembled CHIP-8 programs so the emulator has something to
//! show with zero external ROMs. Every byte here is authored from scratch.

/// A sprite that travels diagonally and bounces off all four walls.
///
/// Each frame it XOR-draws the sprite, waits ~2 timer ticks, XOR-draws again to
/// erase, advances the position by a per-axis velocity, then flips that velocity
/// when it reaches an edge. Disassembly (load address 0x200):
///
/// ```text
/// 200 6000   V0 = 0          ; x
/// 202 6100   V1 = 0          ; y
/// 204 6201   V2 = 1          ; dx = +1
/// 206 6301   V3 = 1          ; dy = +1
/// 208 A236   I  = sprite
/// 20A D018   draw(V0,V1,8)   ; show
/// 20C 6A02   VA = 2
/// 20E FA15   delay = VA
/// 210 FA07   VA = delay      ; --- wait loop ---
/// 212 3A00   if VA==0 skip
/// 214 1210   jump 0x210
/// 216 D018   draw(V0,V1,8)   ; erase
/// 218 8024   V0 += V2
/// 21A 3000   if V0==0  skip
/// 21C 1220   jump 0x220
/// 21E 6201   V2 = 1          ; hit left  -> dx = +1
/// 220 3038   if V0==56 skip
/// 222 1226   jump 0x226
/// 224 62FF   V2 = -1         ; hit right -> dx = -1
/// 226 8134   V1 += V3
/// 228 3100   if V1==0  skip
/// 22A 122E   jump 0x22E
/// 22C 6301   V3 = 1          ; hit top    -> dy = +1
/// 22E 3118   if V1==24 skip
/// 230 1234   jump 0x234
/// 232 63FF   V3 = -1         ; hit bottom -> dy = -1
/// 234 120A   jump 0x20A      ; next frame
/// 236 ........             ; 8x8 ball sprite
/// ```
pub const BOUNCER: &[u8] = &[
    0x60, 0x00, 0x61, 0x00, 0x62, 0x01, 0x63, 0x01, 0xA2, 0x36, 0xD0, 0x18, 0x6A, 0x02, 0xFA, 0x15,
    0xFA, 0x07, 0x3A, 0x00, 0x12, 0x10, 0xD0, 0x18, 0x80, 0x24, 0x30, 0x00, 0x12, 0x20, 0x62, 0x01,
    0x30, 0x38, 0x12, 0x26, 0x62, 0xFF, 0x81, 0x34, 0x31, 0x00, 0x12, 0x2E, 0x63, 0x01, 0x31, 0x18,
    0x12, 0x34, 0x63, 0xFF, 0x12, 0x0A, // 8x8 ball
    0x3C, 0x7E, 0xFF, 0xFF, 0xFF, 0xFF, 0x7E, 0x3C,
];

/// Draws a single 8x8 skull centered on screen, then halts. Disassembly:
///
/// ```text
/// 200 601C   V0 = 28         ; (64-8)/2
/// 202 610C   V1 = 12         ; (32-8)/2
/// 204 A20A   I  = sprite
/// 206 D018   draw(V0,V1,8)
/// 208 1208   jump 0x208      ; halt
/// 20A ........             ; 8x8 skull sprite
/// ```
pub const SKULL: &[u8] = &[
    0x60, 0x1C, 0x61, 0x0C, 0xA2, 0x0A, 0xD0, 0x18, 0x12, 0x08, // 8x8 skull
    0x3C, 0x7E, 0xDB, 0xFF, 0xFF, 0x7E, 0x5A, 0x24,
];

/// Look up a built-in ROM by name.
pub fn builtin(name: &str) -> Option<&'static [u8]> {
    match name.to_ascii_lowercase().as_str() {
        "bouncer" | "bounce" => Some(BOUNCER),
        "skull" | "logo" => Some(SKULL),
        _ => None,
    }
}
