// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: closure-after-write
fn main() {
    let mut calls: terrane_int_support::Int;
    let f: std::sync::Arc<dyn Fn() -> terrane_int_support::Int + Send + Sync>;
    calls = terrane_int_support::Int::from(0_i128);
    let _ = &calls;
    calls = terrane_int_support::Int::from(5_i128);
    f = {
        let calls = calls.clone();
        std::sync::Arc::new(move || -> terrane_int_support::Int {
            return calls.clone();
        })
    };
    println!("{}", terrane_scalar_support::scalar_text(&f()));
}
