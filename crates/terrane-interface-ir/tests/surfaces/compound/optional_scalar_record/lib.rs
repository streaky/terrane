pub struct Mark { pub mark: char }
pub struct Count { pub n: i64 }
pub struct Nested { pub marks: Vec<Option<char>> }
pub fn mark_code(value: Mark) -> u32 { value.mark as u32 }
pub fn count_value(value: Count) -> i64 { value.n }
pub fn char_code(value: char) -> u32 { value as u32 }
pub fn int_value(value: i64) -> i64 { value }
pub struct OptionalMark { pub mark: Option<char> }
pub fn mark_or_zero(value: OptionalMark) -> u32 { value.mark.map_or(0, |mark| mark as u32) }
pub fn nested_count(value: Nested) -> usize { value.marks.len() }
#[derive(Clone, Copy)]
pub enum ConfigurationMode { Ready }
pub struct NativeOptions { pub mode: Option<ConfigurationMode>, pub mark: char }
pub fn native_options() -> NativeOptions { NativeOptions { mode: Some(ConfigurationMode::Ready), mark: 'A' } }
pub fn native_options_status(value: &NativeOptions) -> i64 { if value.mode.is_some() { 7 } else { 0 } }
pub fn native_options_mark(value: &NativeOptions) -> u32 { value.mark as u32 }
