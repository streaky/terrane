// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: closure-local-read
fn main() {
    let calls: i64;
    let f: std::sync::Arc<dyn Fn() -> terrane_int_support::Int + Send + Sync>;
    calls = 0;
    f = {
        let calls = calls.clone();
        std::sync::Arc::new(move || -> terrane_int_support::Int {
            return terrane_int_support::Int::from(calls as i128);
        })
    };
    println!("{}", terrane_scalar_support::scalar_text(&f()));
}
