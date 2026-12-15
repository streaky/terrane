// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn main() {
    let first: u32;
    let second: u32;
    let good: terrane_collection_support::Tuple<u32>;
    let owner: Plain;
    first = 1;
    second = 2;
    good = terrane_collection_support::Tuple::<u32>::new(vec![first, second]);
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0 = {
        let __terrane_conversion_input_0 = good.clone(); let
        __terrane_checked_native_input_0 = __terrane_raised(| | -> Result < _, crate
        ::TerraneForeignError > { Ok({ let tuple_value = __terrane_conversion_input_0; if
        tuple_value.length() != 2 { Err:: < (), _ > (crate ::TerraneForeignError(crate
        ::TerraneError::custom_raised(crate ::TERRANE_DEPENDENCY_ERROR,
        "projected tuple length did not match its checked type", crate
        ::TERRANE_NO_SITE))) ?; } let mut tuple_items = tuple_value.into_vec()
        .into_iter(); (tuple_items.next().expect("validated projected tuple length"),
        tuple_items.next().expect("validated projected tuple length"),) }) } (),
        0 /* terrane-site: src/main.trn:8:48-8:52 */);
        terrane_recursive_descriptor_witness::Plain { size :
        __terrane_checked_native_input_0, } };
        __terrane_raised(plain_sum(__terrane_conversion_input_0), 1 /* terrane-site: src/main.trn:8:13-8:53 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0 = {
        let __terrane_conversion_input_0 = good.clone(); let
        __terrane_checked_native_input_0 = __terrane_raised(| | -> Result < _, crate
        ::TerraneForeignError > { Ok({ let tuple_value = __terrane_conversion_input_0; if
        tuple_value.length() != 2 { Err:: < (), _ > (crate ::TerraneForeignError(crate
        ::TerraneError::custom_raised(crate ::TERRANE_DEPENDENCY_ERROR,
        "projected tuple length did not match its checked type", crate
        ::TERRANE_NO_SITE))) ?; } let mut tuple_items = tuple_value.into_vec()
        .into_iter(); (tuple_items.next().expect("validated projected tuple length"),
        tuple_items.next().expect("validated projected tuple length"),) }) } (),
        2 /* terrane-site: src/main.trn:9:48-9:52 */);
        terrane_recursive_descriptor_witness::Plain { size :
        __terrane_checked_native_input_0, } };
        __terrane_raised(plain_sum(__terrane_conversion_input_0), 3 /* terrane-site: src/main.trn:9:13-9:53 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0 = {
        let __terrane_conversion_input_0 = terrane_collection_support::Tuple:: < u32 >
        ::new(vec![3, 4]); let __terrane_checked_native_input_0 = __terrane_raised(| | ->
        Result < _, crate ::TerraneForeignError > { Ok({ let tuple_value =
        __terrane_conversion_input_0; if tuple_value.length() != 2 { Err:: < (), _ >
        (crate ::TerraneForeignError(crate ::TerraneError::custom_raised(crate
        ::TERRANE_DEPENDENCY_ERROR,
        "projected tuple length did not match its checked type", crate
        ::TERRANE_NO_SITE))) ?; } let mut tuple_items = tuple_value.into_vec()
        .into_iter(); (tuple_items.next().expect("validated projected tuple length"),
        tuple_items.next().expect("validated projected tuple length"),) }) } (),
        4 /* terrane-site: src/main.trn:10:48-10:61 */);
        terrane_recursive_descriptor_witness::Plain { size :
        __terrane_checked_native_input_0, } };
        __terrane_raised(plain_sum(__terrane_conversion_input_0), 5 /* terrane-site: src/main.trn:10:13-10:62 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0 = {
        let __terrane_conversion_input_1 : Option < terrane_collection_support::Tuple <
        u32 > > = Some(good.clone()); let __terrane_checked_native_input_1 =
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > {
        Ok(__terrane_conversion_input_1.map(| value | -> Result < (u32, u32,), crate
        ::TerraneForeignError > { Ok({ let tuple_value = value; if tuple_value.length()
        != 2 { Err:: < (), _ > (crate ::TerraneForeignError(crate
        ::TerraneError::custom_raised(crate ::TERRANE_DEPENDENCY_ERROR,
        "projected tuple length did not match its checked type", crate
        ::TERRANE_NO_SITE))) ?; } let mut tuple_items = tuple_value.into_vec()
        .into_iter(); (tuple_items.next().expect("validated projected tuple length"),
        tuple_items.next().expect("validated projected tuple length"),) }) }).transpose()
        ?) } (), 6 /* terrane-site: src/main.trn:11:50-11:54 */); let
        __terrane_conversion_input_0 = terrane_collection_support::List:: <
        terrane_collection_support::Tuple < u32 > > ::new(vec![good.clone()]); let
        __terrane_checked_native_input_0 = __terrane_raised(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(__terrane_conversion_input_0.into_vec().into_iter()
        .map(| item | -> Result < _, crate ::TerraneForeignError > { Ok({ let tuple_value
        = item; if tuple_value.length() != 2 { Err:: < (), _ > (crate
        ::TerraneForeignError(crate ::TerraneError::custom_raised(crate
        ::TERRANE_DEPENDENCY_ERROR,
        "projected tuple length did not match its checked type", crate
        ::TERRANE_NO_SITE))) ?; } let mut tuple_items = tuple_value.into_vec()
        .into_iter(); (tuple_items.next().expect("validated projected tuple length"),
        tuple_items.next().expect("validated projected tuple length"),) }) }).collect:: <
        Result < std::vec::Vec < (u32, u32,) >, _ > > () ?) } (), 7 /* terrane-site: src/main.trn:11:63-11:75 */); terrane_recursive_descriptor_witness::Nested { rows
        : __terrane_checked_native_input_0, size : __terrane_checked_native_input_1, } };
        __terrane_raised(nested_sum(__terrane_conversion_input_0), 8 /* terrane-site: src/main.trn:11:13-11:76 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0 = {
        let __terrane_conversion_input_0 = terrane_collection_support::List:: <
        terrane_collection_support::Tuple < u32 > > ::new(vec![good]); let
        __terrane_checked_native_input_0 = __terrane_raised(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(__terrane_conversion_input_0.into_vec().into_iter()
        .map(| item | -> Result < _, crate ::TerraneForeignError > { Ok({ let tuple_value
        = item; if tuple_value.length() != 2 { Err:: < (), _ > (crate
        ::TerraneForeignError(crate ::TerraneError::custom_raised(crate
        ::TERRANE_DEPENDENCY_ERROR,
        "projected tuple length did not match its checked type", crate
        ::TERRANE_NO_SITE))) ?; } let mut tuple_items = tuple_value.into_vec()
        .into_iter(); (tuple_items.next().expect("validated projected tuple length"),
        tuple_items.next().expect("validated projected tuple length"),) }) }).collect:: <
        Result < std::vec::Vec < (u32, u32,) >, _ > > () ?) } (), 9 /* terrane-site: src/main.trn:12:50-12:62 */); terrane_recursive_descriptor_witness::Nested { rows
        : __terrane_checked_native_input_0, size : None, } };
        __terrane_raised(nested_sum(__terrane_conversion_input_0), 10 /* terrane-site: src/main.trn:12:13-12:63 */) })
    );
    owner = {
        let __terrane_conversion_input_0 = terrane_collection_support::Tuple::<
            u32,
        >::new(vec![1, 2]);
        let __terrane_checked_native_input_0 = __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                Ok({
                    let tuple_value = __terrane_conversion_input_0;
                    if tuple_value.length() != 2 {
                        Err::<
                            (),
                            _,
                        >(
                            crate::TerraneForeignError(
                                crate::TerraneError::custom_raised(
                                    crate::TERRANE_DEPENDENCY_ERROR,
                                    "projected tuple length did not match its checked type",
                                    crate::TERRANE_NO_SITE,
                                ),
                            ),
                        )?;
                    }
                    let mut tuple_items = tuple_value.into_vec().into_iter();
                    (
                        tuple_items.next().expect("validated projected tuple length"),
                        tuple_items.next().expect("validated projected tuple length"),
                    )
                })
            }(),
            11 /* terrane-site: src/main.trn:13:36-13:49 */,
        );
        terrane_recursive_descriptor_witness::Plain {
            size: __terrane_checked_native_input_0,
        }
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0 =
        terrane_collection_support::Tuple:: < terrane_int_support::Int >
        ::new(vec![terrane_int_support::Int::from(4_i128),
        terrane_int_support::Int::from(5_i128)]); __terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok((&owner).add({ let tuple_value =
        __terrane_conversion_input_0; if tuple_value.length() != 2 { Err:: < (), _ >
        (crate ::TerraneForeignError(crate ::TerraneError::custom_raised(crate
        ::TERRANE_DEPENDENCY_ERROR,
        "projected tuple length did not match its checked type", crate
        ::TERRANE_NO_SITE))) ?; } let mut tuple_items = tuple_value.into_vec()
        .into_iter(); (terrane_int_support::coerce:: < u32 > (&tuple_items.next()
        .expect("validated projected tuple length")).map_err(| error | crate
        ::TerraneForeignError(crate ::TerraneRaised::raised(error, crate
        ::TERRANE_NO_SITE))) ?, terrane_int_support::coerce:: < u32 > (&tuple_items
        .next().expect("validated projected tuple length")).map_err(| error | crate
        ::TerraneForeignError(crate ::TerraneRaised::raised(error, crate
        ::TERRANE_NO_SITE))) ?,) })) })) { Ok(result) => result ?, Err(payload) => return
        Err(crate ::__terrane_dependency_panic(payload,
        "terrane-recursive-descriptor-witness",
        "terrane_recursive_descriptor_witness::Plain::add")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128)) } }
        (), 12 /* terrane-site: src/main.trn:14:13-14:37 */) })
    );
}
