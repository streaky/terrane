#![no_std]

include!(".trn/pulse.rs");

// These two symbols are reserved by the sketch and use its uint8_t ABI.
#[unsafe(no_mangle)]
pub extern "C" fn terrane_level(pattern: u8) -> u8 {
    level(pattern)
}

#[unsafe(no_mangle)]
pub extern "C" fn terrane_advance(pattern: u8) -> u8 {
    advance(pattern)
}
