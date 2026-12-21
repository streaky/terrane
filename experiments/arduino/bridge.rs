#![no_std]

include!(".trn/pulse.rs");

#[unsafe(no_mangle)]
pub extern "C" fn terrane_level(pattern: u8) -> u8 {
    level(pattern)
}

#[unsafe(no_mangle)]
pub extern "C" fn terrane_advance(pattern: u8) -> u8 {
    advance(pattern)
}

// Pass the matrix driver's three words by value, not a target-specific u128 ABI.
#[repr(C)]
pub struct Frame {
    words: [u32; 3],
}

#[unsafe(no_mangle)]
pub extern "C" fn terrane_glyph(code: u8, offset: u8) -> u8 {
    glyph(code, offset)
}

#[unsafe(no_mangle)]
pub extern "C" fn terrane_scroll(frame: Frame, column: u8) -> Frame {
    let [a, b, c] = frame.words.map(u128::from);
    let pixels = scroll((a << 64) | (b << 32) | c, column);
    Frame {
        words: [(pixels >> 64) as u32, (pixels >> 32) as u32, pixels as u32],
    }
}
