// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn main() {
    let values: terrane_collection_support::List<
        terrane_collection_support::Tuple<Token>,
    >;
    values = terrane_collection_support::List::<
        terrane_collection_support::Tuple<Token>,
    >::new(
        vec![
            terrane_collection_support::Tuple::< Token
            >::new(vec![__terrane_raised(terrane_static_trn_546f6b656e_new(),
            0 /* terrane-site: src/main.trn:5:29-5:40 */)])
        ],
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_input_0 = { let
        __terrane_receiver_index_1 =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        1 /* terrane-site: src/main.trn:6:13-6:22 */);
        __terrane_raised(((__terrane_receiver_index_1 as i128) < values.length())
        .then_some(()).ok_or_else(| |
        terrane_collection_support::IndexError::from_usize(__terrane_receiver_index_1)),
        1 /* terrane-site: src/main.trn:6:13-6:22 */); { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        2 /* terrane-site: src/main.trn:6:23-6:24 */);
        __terrane_raised(__terrane_raised(values.get(__terrane_receiver_index_1)
        .ok_or_else(| |
        terrane_collection_support::IndexError::from_usize(__terrane_receiver_index_1)),
        1 /* terrane-site: src/main.trn:6:13-6:22 */).get_or_error(__terrane_index),
        3 /* terrane-site: src/main.trn:6:13-6:25 */) } }; __terrane_raised(| | ->
        Result < _, crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(__terrane_native_input_0.value()) })) { Ok(result)
        => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Token::value")) }; Ok:: < _, crate ::TerraneForeignError
        > (terrane_int_support::Int::from_u128(value as u128)) } } (),
        4 /* terrane-site: src/main.trn:6:13-6:32 */) })
    );
}
