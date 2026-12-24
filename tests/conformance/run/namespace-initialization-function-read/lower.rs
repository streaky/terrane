// Generated deterministically by Terrane <version>.
// Source: case.trn
// Namespace: namespace-initialization-function-read
static __TERRANE_F0_SEED: std::sync::LazyLock<terrane_int_support::Int> = std::sync::LazyLock::new(||
terrane_int_support::Int::from(7_i128));
static __TERRANE_F0_RESULT: std::sync::LazyLock<terrane_int_support::Int> = std::sync::LazyLock::new(||
add_one());
fn add_one() -> terrane_int_support::Int {
    return &*__TERRANE_F0_SEED + &terrane_int_support::Int::from(1_i128);
}
fn main() {
    println!("{}", terrane_scalar_support::scalar_text(&* __TERRANE_F0_RESULT));
}
