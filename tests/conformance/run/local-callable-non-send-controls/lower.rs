// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn main() {
    let state: Local;
    let observer: &Local;
    let shared: std::boxed::Box<dyn Fn() -> () + '_>;
    let mut change: TerraneBorrowedMutableCallable<'_, (), ()>;
    let finish: TerraneBorrowedConsumingCallable<'_, (), ()>;
    state = __terrane_raised(
        terrane_static_trn_4c6f63616c_new(),
        0 /* terrane-site: src/main.trn:4:13-4:24 */,
    );
    observer = &state;
    shared = {
        let observer = observer;
        std::boxed::Box::new(move || -> () {
            println!(
                "{}", terrane_scalar_support::scalar_text(&{
                terrane_int_support::Int::from_u128(match &* observer {
                __terrane_receiver =>
                __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|
                | __terrane_receiver.get())).map_err(| payload | crate
                ::__terrane_dependency_panic(payload, "terrane-callable-send-witness",
                "terrane_callable_send_witness::Local::get")), 1 /* terrane-site: src/main.trn:7:17-7:30 */) } as u128) })
            );
            ()
        })
    };
    shared();
    drop(shared);
    change = {
        let observer = observer;
        TerraneBorrowedMutableCallable::new(move |(): ()| -> () {
            println!(
                "{}", terrane_scalar_support::scalar_text(&{
                terrane_int_support::Int::from_u128(match &* observer {
                __terrane_receiver =>
                __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|
                | __terrane_receiver.get())).map_err(| payload | crate
                ::__terrane_dependency_panic(payload, "terrane-callable-send-witness",
                "terrane_callable_send_witness::Local::get")), 2 /* terrane-site: src/main.trn:10:17-10:30 */) } as u128) })
            );
            ()
        })
    };
    change.call(());
    change.call(());
    drop(change);
    finish = {
        let observer = observer;
        TerraneBorrowedConsumingCallable::new(move |(): ()| -> () {
            println!(
                "{}", terrane_scalar_support::scalar_text(&{
                terrane_int_support::Int::from_u128(match &* observer {
                __terrane_receiver =>
                __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|
                | __terrane_receiver.get())).map_err(| payload | crate
                ::__terrane_dependency_panic(payload, "terrane-callable-send-witness",
                "terrane_callable_send_witness::Local::get")), 3 /* terrane-site: src/main.trn:14:17-14:30 */) } as u128) })
            );
            ()
        })
    };
    finish.call(());
}
