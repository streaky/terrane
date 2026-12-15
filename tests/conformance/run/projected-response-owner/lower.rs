// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn main() {
    let wire: transport::packet::Response<i64>;
    let response: TerraneNsDepsClientResponseIdentity2F646570732F636C69656E7400526573706F6E7365;
    wire = {
        let __terrane_conversion_input_0 = terrane_int_support::Int::from(201_i128);
        __terrane_raised(
            make_wire(__terrane_conversion_input_0),
            0 /* terrane-site: src/main.trn:8:35-8:49 */,
        )
    };
    response = {
        let __terrane_conversion_input_0 = wire;
        __terrane_raised(
            receive(__terrane_conversion_input_0),
            1 /* terrane-site: src/main.trn:10:16-10:34 */,
        )
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ terrane_int_support::Int::from(match
        &response { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.status())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-response-client",
        "client::Response::status")), 2 /* terrane-site: src/main.trn:11:13-11:29 */)
        } as i128) })
    );
}
