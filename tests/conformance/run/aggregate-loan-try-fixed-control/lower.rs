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
fn add_one(value: i8) -> i8 {
    return __terrane_raised(
        terrane_int_support::fixed_addition(value, 1),
        0 /* terrane-site: case.trn:12:12-12:21 */,
    );
}
fn trial(operation: terrane_int_support::Int) {
    let source: String;
    let loan: &String;
    let bag: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let handle: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&String>>,
    >;
    let mut owned: Holder<terrane_collection_support::List<&String>>;
    let mut value: i8;
    let other: i8;
    let mut adaptive: terrane_int_support::Int;
    let mut checked: Option<Option<i8>> = None;
    let mut moved: Option<String> = None;
    source = String::from("caught");
    loan = &source;
    bag = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<&String>::new(vec![loan]),
        ),
    );
    handle = bag.clone();
    owned = Holder::<terrane_collection_support::List<&String>>::terrane_construct();
    value = 127;
    other = 0;
    adaptive = terrane_int_support::Int::from(4_i128);
    #[allow(unused_labels, unreachable_code)]
    '__terrane_after_0: {
        let __terrane_completion_0: TerraneCompletion<()> = '__terrane_completion_0: {
            '__terrane_normal_0: {
                let __terrane_error_0: TerraneError = '__terrane_catch_0: {
                    if operation == terrane_int_support::Int::from(1_i128) {
                        value = match terrane_int_support::fixed_addition(value, 1) {
                            Ok(value) => value,
                            Err(error) => {
                                break '__terrane_catch_0 __terrane_fresh_error(
                                    error,
                                    1 /* terrane-site: case.trn:25:13-25:20 */,
                                );
                            }
                        };
                        println!("{}", terrane_scalar_support::scalar_text(&value));
                    }
                    if operation == terrane_int_support::Int::from(2_i128) {
                        println!(
                            "{}", terrane_scalar_support::scalar_text(&match
                            terrane_int_support::fixed_addition(value, 1) { Ok(value) =>
                            value, Err(error) => { break '__terrane_catch_0
                            __terrane_fresh_error(error, 2 /* terrane-site: case.trn:28:20-28:29 */); } })
                        );
                    }
                    if operation == terrane_int_support::Int::from(3_i128) {
                        println!(
                            "{}", terrane_scalar_support::scalar_text(&match
                            terrane_int_support::fixed_division(value, other) { Ok(value)
                            => value, Err(error) => { break '__terrane_catch_0
                            __terrane_fresh_error(error, 3 /* terrane-site: case.trn:30:20-30:33 */); } })
                        );
                    }
                    owned.remember(handle.clone());
                    println!(
                        "{}", terrane_scalar_support::scalar_text(&value.rem_euclid(2))
                    );
                    println!("{}", terrane_scalar_support::scalar_text(&(value &3)));
                    let _ = checked
                        .insert(terrane_int_support::fixed_addition_checked(value, 1));
                    println!(
                        "{}", terrane_scalar_support::scalar_text(&checked.as_ref()
                        .expect("flow-proven available binding").is_none())
                    );
                    adaptive = adaptive.clone() + terrane_int_support::Int::from(1_i128);
                    println!("{}", terrane_scalar_support::scalar_text(&adaptive));
                    println!(
                        "{}", terrane_scalar_support::scalar_text(&(&adaptive -
                        &terrane_int_support::Int::from(1_i128)))
                    );
                    println!(
                        "{}", terrane_scalar_support::scalar_text(&adaptive.clone()
                        .euclidean_div(&terrane_int_support::Int::from(0_i128)).ok()
                        .is_none())
                    );
                    println!(
                        "{}", terrane_scalar_support::scalar_text(&adaptive.clone()
                        .modulo(&terrane_int_support::Int::from(0_i128)).ok().is_none())
                    );
                    println!(
                        "{}", terrane_scalar_support::scalar_text(&match adaptive
                        .shift_left(&terrane_int_support::Int::from(2_i128)) { Ok(value)
                        => value, Err(error) => { break '__terrane_catch_0
                        __terrane_fresh_error(error, 4 /* terrane-site: case.trn:41:16-41:29 */); } })
                    );
                    break '__terrane_normal_0;
                };
                {
                    let _ = moved.insert(source);
                    println!(
                        "{}", terrane_scalar_support::scalar_text(&moved.as_ref()
                        .expect("flow-proven available binding"))
                    );
                    break '__terrane_completion_0 TerraneCompletion::Return(());
                }
            }
            break '__terrane_after_0;
        };
        match __terrane_completion_0 {
            TerraneCompletion::Return(value) => return value,
            _ => __terrane_generated_defect("unexpected inline try completion"),
        }
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(owned
        .items.length()))
    );
}
fn main() {
    let increment: std::sync::Arc<dyn Fn(i8) -> i8 + Send + Sync>;
    let tiny: i8;
    trial(terrane_int_support::Int::from(1_i128));
    trial(terrane_int_support::Int::from(2_i128));
    trial(terrane_int_support::Int::from(3_i128));
    trial(terrane_int_support::Int::from(0_i128));
    increment = std::sync::Arc::new(add_one);
    tiny = 2;
    println!("{}", terrane_scalar_support::scalar_text(&increment(tiny)));
}
