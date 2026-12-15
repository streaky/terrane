// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
#[derive(Clone)]
pub struct Holder<TerraneType54> {
    __terrane_phantom: std::marker::PhantomData<fn(TerraneType54)>,
    pub items: terrane_collection_support::List<
        std::sync::Arc<TerraneSharedCell<TerraneType54>>,
    >,
}
impl<TerraneType54> Holder<TerraneType54> {
    pub fn terrane_construct() -> Self {
        Self {
            __terrane_phantom: std::marker::PhantomData,
            items: terrane_collection_support::List::<
                std::sync::Arc<TerraneSharedCell<TerraneType54>>,
            >::new(Vec::new()),
        }
    }
    pub fn remember(&mut self, value: std::sync::Arc<TerraneSharedCell<TerraneType54>>) {
        {
            let __terrane_collection_argument_0 = value.clone();
            self.items.append(__terrane_collection_argument_0);
        };
    }
}
fn maybe_throw(fail: bool) -> Result<(), TerraneError> {
    if fail {
        return Err(
            TerraneError::raised(
                TerraneErrorKind::ArithmeticOverflow,
                0 /* terrane-site: case.trn:14:9-14:34 */,
            ),
        );
    }
    Ok(())
}
fn trial(flag: terrane_int_support::Int) {
    let mut source: Option<String> = None;
    let loan: &String;
    let bag: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let handle: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let mut owned: Holder<terrane_collection_support::List<&String>>;
    let mut moved: Option<String> = None;
    let _ = source.insert(String::from("caught"));
    loan = source.as_ref().expect("flow-proven available binding");
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    handle = bag.clone();
    owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
    #[allow(unused_labels, unreachable_code)]
    '__terrane_after_0: {
        '__terrane_pending_continue_0: {
            '__terrane_pending_break_0: {
                let __terrane_pending_value: () = '__terrane_pending_return_0: {
                    let __terrane_pending_error: TerraneError = '__terrane_pending_error_0: {
                        '__terrane_normal_0: {
                            let __terrane_error_0: TerraneError = '__terrane_catch_0: {
                                if flag == terrane_int_support::Int::from(1_i128) {
                                    break '__terrane_catch_0 TerraneError::raised(
                                        TerraneErrorKind::ArithmeticOverflow,
                                        1 /* terrane-site: case.trn:24:13-24:38 */,
                                    );
                                }
                                match maybe_throw(
                                    flag == terrane_int_support::Int::from(2_i128),
                                ) {
                                    Ok(value) => value,
                                    Err(error) => {
                                        break '__terrane_catch_0 __terrane_trace_error(
                                            error,
                                            2 /* terrane-site: case.trn:25:9-25:31 */,
                                        );
                                    }
                                };
                                {
                                    let __terrane_shared_argument_0 = handle.clone();
                                    owned.remember(__terrane_shared_argument_0)
                                };
                                break '__terrane_normal_0;
                            };
                            if __terrane_error_0.kind
                                == TerraneErrorKind::ArithmeticOverflow
                            {
                                let _ = moved
                                    .insert(source.take().expect("flow-proven availability"));
                                println!(
                                    "{}", terrane_scalar_support::scalar_text(&moved.as_ref()
                                    .expect("flow-proven available binding"))
                                );
                                break '__terrane_pending_return_0 ();
                            }
                            break '__terrane_pending_error_0 __terrane_error_0;
                        }
                        break '__terrane_after_0;
                    };
                    __terrane_uncaught(__terrane_pending_error);
                };
                return __terrane_pending_value;
            };
        };
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
        .items.length()))
    );
}
fn main() {
    trial(terrane_int_support::Int::from(1_i128));
    trial(terrane_int_support::Int::from(2_i128));
    trial(terrane_int_support::Int::from(0_i128));
}
