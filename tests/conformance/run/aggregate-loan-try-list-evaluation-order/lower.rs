// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
fn clear(
    writer: &mut terrane_collection_support::List<&String>,
) -> terrane_int_support::Int {
    let empty: terrane_collection_support::List<&String>;
    println!("{}", String::from("clear ran"));
    empty = terrane_collection_support::List::<&String>::new(Vec::new());
    *writer = empty;
    return terrane_int_support::Int::from(1_i128);
}
fn trial(index: terrane_int_support::Int) {
    let source: String;
    let loan: &String;
    let mut bag: terrane_collection_support::List<&String>;
    let writer: &mut terrane_collection_support::List<&String>;
    let mut numbers: terrane_collection_support::List<terrane_int_support::Int>;
    source = String::from("retained");
    loan = &source;
    bag = terrane_collection_support::List::<&String>::new(vec![loan]);
    writer = &mut bag;
    numbers = terrane_collection_support::List::<
        terrane_int_support::Int,
    >::new(vec![terrane_int_support::Int::from(0_i128)]);
    #[allow(unused_labels, unreachable_code)]
    '__terrane_after_0: {
        '__terrane_pending_continue_0: {
            '__terrane_pending_break_0: {
                let __terrane_pending_value: () = '__terrane_pending_return_0: {
                    let __terrane_pending_error: TerraneError = '__terrane_pending_error_0: {
                        '__terrane_normal_0: {
                            let __terrane_error_0: TerraneError = '__terrane_catch_0: {
                                {
                                    let __terrane_index = match terrane_collection_support::index_from_int(
                                        &index.clone(),
                                    ) {
                                        Ok(value) => value,
                                        Err(error) => {
                                            break '__terrane_catch_0 __terrane_fresh_error(
                                                error,
                                                0 /* terrane-site: case.trn:17:9-17:41 */,
                                            );
                                        }
                                    };
                                    let __terrane_value = clear(&mut *writer);
                                    let _ = match numbers.set(__terrane_index, __terrane_value)
                                    {
                                        Ok(value) => value,
                                        Err(error) => {
                                            break '__terrane_catch_0 __terrane_fresh_error(
                                                error,
                                                0 /* terrane-site: case.trn:17:9-17:41 */,
                                            );
                                        }
                                    };
                                }
                                break '__terrane_normal_0;
                            };
                            {
                                println!(
                                    "{}",
                                    terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(bag
                                    .length()))
                                );
                                break '__terrane_normal_0;
                            }
                        }
                        break '__terrane_after_0;
                    };
                };
            };
        };
    }
}
fn by_call(index: terrane_int_support::Int) {
    let source: String;
    let loan: &String;
    let mut bag: terrane_collection_support::List<&String>;
    let writer: &mut terrane_collection_support::List<&String>;
    let mut numbers: terrane_collection_support::List<terrane_int_support::Int>;
    source = String::from("retained");
    loan = &source;
    bag = terrane_collection_support::List::<&String>::new(vec![loan]);
    writer = &mut bag;
    numbers = terrane_collection_support::List::<
        terrane_int_support::Int,
    >::new(vec![terrane_int_support::Int::from(0_i128)]);
    #[allow(unused_labels, unreachable_code)]
    '__terrane_after_1: {
        '__terrane_pending_continue_1: {
            '__terrane_pending_break_1: {
                let __terrane_pending_value: () = '__terrane_pending_return_1: {
                    let __terrane_pending_error: TerraneError = '__terrane_pending_error_1: {
                        '__terrane_normal_1: {
                            let __terrane_error_1: TerraneError = '__terrane_catch_1: {
                                {
                                    let __terrane_collection_argument_0 = match terrane_collection_support::index_from_int(
                                        &index.clone(),
                                    ) {
                                        Ok(value) => value,
                                        Err(error) => {
                                            break '__terrane_catch_1 __terrane_fresh_error(
                                                error,
                                                1 /* terrane-site: case.trn:28:9-28:44 */,
                                            );
                                        }
                                    };
                                    let __terrane_collection_argument_1 = clear(&mut *writer);
                                    match numbers
                                        .set(
                                            __terrane_collection_argument_0,
                                            __terrane_collection_argument_1,
                                        )
                                    {
                                        Ok(value) => value,
                                        Err(error) => {
                                            break '__terrane_catch_1 __terrane_fresh_error(
                                                error,
                                                1 /* terrane-site: case.trn:28:9-28:44 */,
                                            );
                                        }
                                    };
                                };
                                break '__terrane_normal_1;
                            };
                            {
                                println!(
                                    "{}",
                                    terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(bag
                                    .length()))
                                );
                                break '__terrane_normal_1;
                            }
                        }
                        break '__terrane_after_1;
                    };
                };
            };
        };
    }
}
fn main() {
    trial(terrane_int_support::Int::from(-1_i128));
    trial(terrane_int_support::Int::from(9_i128));
    by_call(terrane_int_support::Int::from(-1_i128));
    by_call(terrane_int_support::Int::from(9_i128));
}
