// Generated deterministically by Terrane <version>.
// Source: parent/child/main.trn
// Namespace: parent/child
fn main() {
    let mut global: terrane_int_support::Int;
    global = terrane_int_support::Int::from(1_i128);
    global = &global + &*__TERRANE_F1_SEED;
    global = global.clone() + terrane_int_support::Int::from(1_i128);
    println!("{}", terrane_scalar_support::scalar_text(&global));
}
// Source: parent/main.trn
// Namespace: parent
static __TERRANE_F1_SEED: std::sync::LazyLock<terrane_int_support::Int> = std::sync::LazyLock::new(||
terrane_int_support::Int::from(7_i128));
