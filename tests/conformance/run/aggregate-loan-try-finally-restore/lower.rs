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
fn trial(fail: bool) {
    let source: String;
    let loan: &String;
    let bag: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let handle: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let mut owned: Holder<terrane_collection_support::List<&String>>;
    let mut moved: Option<String> = None;
    source = String::from("restored");
    loan = &source;
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    handle = bag.clone();
    owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
    #[allow(unused_labels, unreachable_code)]
    '__terrane_after_0: {
        let __terrane_completion_0: TerraneCompletion<()> = '__terrane_completion_0: {
            '__terrane_normal_0: {
                let __terrane_error_0: TerraneError = '__terrane_catch_0: {
                    #[allow(unused_labels, unreachable_code)]
                    '__terrane_after_1: {
                        let __terrane_completion_1: TerraneCompletion<()> = '__terrane_completion_1: {
                            owned.remember(handle.clone());
                            if fail {
                                break '__terrane_completion_1 TerraneCompletion::Error(
                                    TerraneError::raised(
                                        TerraneErrorKind::ArithmeticOverflow,
                                        0 /* terrane-site: case.trn:22:17-22:42 */,
                                    ),
                                );
                            }
                            println!(
                                "{}",
                                terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
                                .items.length()))
                            );
                            owned = Holder::<
                                terrane_collection_support::List<&String>,
                            >::terrane_construct();
                            break '__terrane_after_1;
                        };
                        println!(
                            "{}",
                            terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
                            .items.length()))
                        );
                        owned = Holder::<
                            terrane_collection_support::List<&String>,
                        >::terrane_construct();
                        match __terrane_completion_1 {
                            TerraneCompletion::Normal => {
                                __terrane_generated_defect(
                                    "non-fallthrough try completed normally",
                                )
                            }
                            TerraneCompletion::Return(value) => {
                                break '__terrane_completion_0 TerraneCompletion::Return(
                                    value,
                                );
                            }
                            TerraneCompletion::Error(error) => {
                                break '__terrane_catch_0 error;
                            }
                            TerraneCompletion::Break => {
                                break '__terrane_completion_0 TerraneCompletion::Break;
                            }
                            TerraneCompletion::Continue => {
                                break '__terrane_completion_0 TerraneCompletion::Continue;
                            }
                        }
                    }
                    break '__terrane_normal_0;
                };
                if __terrane_error_0.kind == TerraneErrorKind::ArithmeticOverflow {
                    let _ = moved.insert(source);
                    println!(
                        "{}", terrane_scalar_support::scalar_text(&moved.as_ref()
                        .expect("flow-proven available binding"))
                    );
                    println!(
                        "{}",
                        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
                        .items.length()))
                    );
                    break '__terrane_completion_0 TerraneCompletion::Return(());
                }
                break '__terrane_completion_0 TerraneCompletion::Error(
                    __terrane_error_0,
                );
            }
            break '__terrane_after_0;
        };
        match __terrane_completion_0 {
            TerraneCompletion::Normal => {
                __terrane_generated_defect("non-fallthrough try completed normally")
            }
            TerraneCompletion::Return(value) => return value,
            TerraneCompletion::Error(error) => __terrane_uncaught(error),
            TerraneCompletion::Break | TerraneCompletion::Continue => {
                __terrane_generated_defect("loop control escaped a non-loop try")
            }
        }
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
        .items.length()))
    );
}
fn main() {
    trial(true);
    trial(false);
}
