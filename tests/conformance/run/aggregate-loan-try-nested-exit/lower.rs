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
fn trial(flag: bool) {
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
    source = String::from("direct");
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
            #[allow(unused_labels, unreachable_code)]
            '__terrane_after_1: {
                let __terrane_completion_1: TerraneCompletion<()> = '__terrane_completion_1: {
                    if flag {
                        let _ = moved.insert(source);
                        println!(
                            "{}", terrane_scalar_support::scalar_text(&moved.as_ref()
                            .expect("flow-proven available binding"))
                        );
                        break '__terrane_completion_1 TerraneCompletion::Return(());
                    }
                    owned.remember(handle.clone());
                    println!("{}", terrane_scalar_support::scalar_text(&7));
                    break '__terrane_after_1;
                };
                println!("{}", terrane_scalar_support::scalar_text(&7));
                match __terrane_completion_1 {
                    TerraneCompletion::Normal => {
                        __terrane_generated_defect(
                            "non-fallthrough try completed normally",
                        )
                    }
                    TerraneCompletion::Return(value) => {
                        break '__terrane_completion_0 TerraneCompletion::Return(value);
                    }
                    TerraneCompletion::Error(error) => {
                        break '__terrane_completion_0 TerraneCompletion::Error(error);
                    }
                    TerraneCompletion::Break => {
                        break '__terrane_completion_0 TerraneCompletion::Break;
                    }
                    TerraneCompletion::Continue => {
                        break '__terrane_completion_0 TerraneCompletion::Continue;
                    }
                }
            }
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
                .items.length()))
            );
            println!("{}", terrane_scalar_support::scalar_text(&8));
            break '__terrane_after_0;
        };
        println!("{}", terrane_scalar_support::scalar_text(&8));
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
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_owner_0 =
        __terrane_raised(owned.items
        .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        0 /* terrane-site: case.trn:29:12-29:26 */)), 0 /* terrane-site: case.trn:29:12-29:26 */); __terrane_raised(__terrane_owner_0.lock()
        .expect("shared reference lock poisoned")
        .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        1 /* terrane-site: case.trn:29:12-29:29 */)), 1 /* terrane-site: case.trn:29:12-29:29 */) })
    );
}
fn main() {
    trial(true);
    trial(false);
}
