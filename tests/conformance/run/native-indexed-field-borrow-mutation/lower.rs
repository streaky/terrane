// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
#[derive(Clone)]
pub struct R {
    pub r: Option<Record>,
}
impl R {
    pub fn terrane_construct() -> Self {
        let mut __terrane_constructed_value = Self { r: None };
        __terrane_constructed_value.construct();
        __terrane_constructed_value
    }
    pub fn construct(&mut self) {
        {
            let __terrane_value: Record = {
                let __terrane_conversion_input_0 = terrane_int_support::Int::from(
                    7_i128,
                );
                __terrane_raised(
                    record(__terrane_conversion_input_0),
                    0 /* terrane-site: src/main.trn:7:18-7:27 */,
                )
            };
            self.r = Some(__terrane_value);
        }
    }
}
fn main() {
    let mut values: terrane_collection_support::List<R>;
    values = terrane_collection_support::List::<R>::new(vec![R::terrane_construct()]);
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_receiver_index_0 =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        1 /* terrane-site: src/main.trn:10:13-10:22 */);
        __terrane_raised(((__terrane_receiver_index_0 as i128) < values.length())
        .then_some(()).ok_or_else(| |
        terrane_collection_support::IndexError::from_usize(__terrane_receiver_index_0)),
        1 /* terrane-site: src/main.trn:10:13-10:22 */);
        terrane_int_support::Int::from(match &__terrane_raised(values
        .get(__terrane_receiver_index_0).ok_or_else(| |
        terrane_collection_support::IndexError::from_usize(__terrane_receiver_index_0)),
        1 /* terrane-site: src/main.trn:10:13-10:22 */).r.as_ref()
        .expect("required field initialized") { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.value())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "receiver-api",
        "receiver_api::Record::value")), 2 /* terrane-site: src/main.trn:10:13-10:31 */) } as i128) })
    );
    {
        let __terrane_receiver_index_1 = __terrane_raised(
            terrane_collection_support::index_from_int(
                &terrane_int_support::Int::from(0_i128),
            ),
            3 /* terrane-site: src/main.trn:11:5-11:14 */,
        );
        __terrane_raised(
            ((__terrane_receiver_index_1 as i128) < values.length())
                .then_some(())
                .ok_or_else(|| terrane_collection_support::IndexError::from_usize(
                    __terrane_receiver_index_1,
                )),
            3 /* terrane-site: src/main.trn:11:5-11:14 */,
        );
        let __terrane_arg_0 = __terrane_raised(
            terrane_int_support::coerce::<i64>(&terrane_int_support::Int::from(9_i128)),
            4 /* terrane-site: src/main.trn:11:22-11:23 */,
        );
        match &mut __terrane_raised(
                values
                    .get_mut(__terrane_receiver_index_1)
                    .ok_or_else(|| terrane_collection_support::IndexError::from_usize(
                        __terrane_receiver_index_1,
                    )),
                3 /* terrane-site: src/main.trn:11:5-11:14 */,
            )
            .r
            .as_mut()
            .expect("required field initialized")
        {
            __terrane_receiver => {
                __terrane_raised(
                    std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| {
                                __terrane_receiver.set(__terrane_arg_0)
                            }),
                        )
                        .map_err(|payload| crate::__terrane_dependency_panic(
                            payload,
                            "receiver-api",
                            "receiver_api::Record::set",
                        )),
                    5 /* terrane-site: src/main.trn:11:5-11:23 */,
                )
            }
        }
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_receiver_index_2 =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        6 /* terrane-site: src/main.trn:12:14-12:23 */);
        __terrane_raised(((__terrane_receiver_index_2 as i128) < values.length())
        .then_some(()).ok_or_else(| |
        terrane_collection_support::IndexError::from_usize(__terrane_receiver_index_2)),
        6 /* terrane-site: src/main.trn:12:14-12:23 */);
        terrane_int_support::Int::from(match &__terrane_raised(values
        .get(__terrane_receiver_index_2).ok_or_else(| |
        terrane_collection_support::IndexError::from_usize(__terrane_receiver_index_2)),
        6 /* terrane-site: src/main.trn:12:14-12:23 */).r.as_ref()
        .expect("required field initialized") { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.value())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "receiver-api",
        "receiver_api::Record::value")), 7 /* terrane-site: src/main.trn:12:13-12:33 */) } as i128) })
    );
}
