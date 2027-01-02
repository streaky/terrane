terrane_mixed_macro::make_value!();

pub fn build_value() -> i64 {
    env!("MIXED_BUILD_VALUE").parse().unwrap()
}
