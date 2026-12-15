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
#[derive(Clone)]
pub struct LocalMethods {}
impl LocalMethods {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn get(&self, key: terrane_int_support::Int) -> terrane_int_support::Int {
        return key.clone();
    }
    pub fn radix(&self, base: terrane_int_support::Int) -> terrane_int_support::Int {
        return base.clone();
    }
    pub fn parse(&self, input: terrane_int_support::Int) -> terrane_int_support::Int {
        return input.clone();
    }
}
fn failing_parser(text: String) -> Result<terrane_int_support::Int, TerraneError> {
    println!("{}", terrane_scalar_support::scalar_text(&text));
    return Err(
        TerraneError::raised(
            TerraneErrorKind::CoercionError,
            0 /* terrane-site: case.trn:24:5-24:25 */,
        ),
    );
}
fn add_one(value: i8) -> i8 {
    return __terrane_raised(
        terrane_int_support::fixed_addition(value, 1),
        1 /* terrane-site: case.trn:27:12-27:21 */,
    );
}
fn trial(operation: terrane_int_support::Int) {
    let mut source: Option<String> = None;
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
    let numbers: terrane_collection_support::List<terrane_int_support::Int>;
    let pair: terrane_collection_support::Tuple<terrane_int_support::Int>;
    let counts: terrane_collection_support::Map<String, terrane_int_support::Int>;
    let text: String;
    let local: LocalMethods;
    let mut checked: Option<Option<i8>> = None;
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
    value = 127;
    other = 0;
    adaptive = terrane_int_support::Int::from(4_i128);
    numbers = terrane_collection_support::List::<
        terrane_int_support::Int,
    >::new(vec![terrane_int_support::Int::from(1_i128)]);
    pair = terrane_collection_support::Tuple::<
        terrane_int_support::Int,
    >::new(
        vec![
            terrane_int_support::Int::from(1_i128),
            terrane_int_support::Int::from(2_i128)
        ],
    );
    counts = terrane_collection_support::Map::<
        String,
        terrane_int_support::Int,
    >::new(
        vec![
            terrane_collection_support::Entry::new(String::from("present"),
            terrane_int_support::Int::from(1_i128))
        ],
    );
    text = String::from("checked");
    local = LocalMethods::terrane_construct();
    #[allow(unused_labels, unreachable_code)]
    '__terrane_after_0: {
        '__terrane_pending_continue_0: {
            '__terrane_pending_break_0: {
                let __terrane_pending_value: () = '__terrane_pending_return_0: {
                    let __terrane_pending_error: TerraneError = '__terrane_pending_error_0: {
                        '__terrane_normal_0: {
                            let __terrane_error_0: TerraneError = '__terrane_catch_0: {
                                if operation == terrane_int_support::Int::from(1_i128) {
                                    value = match terrane_int_support::fixed_addition(
                                        value,
                                        1,
                                    ) {
                                        Ok(value) => value,
                                        Err(error) => {
                                            break '__terrane_catch_0 __terrane_fresh_error(
                                                error,
                                                2 /* terrane-site: case.trn:45:13-45:20 */,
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
                                        __terrane_fresh_error(error, 3 /* terrane-site: case.trn:48:20-48:29 */); } })
                                    );
                                }
                                if operation == terrane_int_support::Int::from(3_i128) {
                                    println!(
                                        "{}", terrane_scalar_support::scalar_text(&match
                                        terrane_int_support::fixed_division(value, other) {
                                        Ok(value) => value, Err(error) => { break '__terrane_catch_0
                                        __terrane_fresh_error(error, 4 /* terrane-site: case.trn:50:20-50:33 */); } })
                                    );
                                }
                                {
                                    let __terrane_shared_argument_0 = handle.clone();
                                    owned.remember(__terrane_shared_argument_0)
                                };
                                println!(
                                    "{}", terrane_scalar_support::scalar_text(&value
                                    .rem_euclid(2))
                                );
                                println!(
                                    "{}", terrane_scalar_support::scalar_text(&(value &3))
                                );
                                let _ = checked
                                    .insert(
                                        terrane_int_support::fixed_addition_checked(value, 1),
                                    );
                                println!(
                                    "{}", terrane_scalar_support::scalar_text(&checked.as_ref()
                                    .expect("flow-proven available binding").is_none())
                                );
                                adaptive = adaptive.clone()
                                    + terrane_int_support::Int::from(1_i128);
                                println!(
                                    "{}", terrane_scalar_support::scalar_text(&adaptive)
                                );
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
                                    .modulo(&terrane_int_support::Int::from(0_i128)).ok()
                                    .is_none())
                                );
                                println!(
                                    "{}", terrane_scalar_support::scalar_text(&adaptive
                                    .shift_left(&terrane_int_support::Int::from(2_i128))
                                    .expect("proved infallible integer arithmetic"))
                                );
                                println!(
                                    "{}", terrane_scalar_support::scalar_text(&{ let
                                    __terrane_result = match
                                    terrane_collection_support::index_from_int(&terrane_int_support::Int::from(4_i128))
                                    .ok() { Some(index) => numbers.get(index).cloned(), None =>
                                    None }; __terrane_result } .is_none())
                                );
                                println!(
                                    "{}", terrane_scalar_support::scalar_text(&{ let
                                    __terrane_result = match
                                    terrane_collection_support::index_from_int(&terrane_int_support::Int::from(-
                                    1_i128)).ok() { Some(index) => pair.get(index).cloned(),
                                    None => None }; __terrane_result } .is_none())
                                );
                                println!(
                                    "{}", terrane_scalar_support::scalar_text(&{ let
                                    __terrane_result = { let __terrane_key =
                                    &String::from("missing"); counts.get(__terrane_key).cloned()
                                    }; __terrane_result } .is_none())
                                );
                                println!(
                                    "{}",
                                    terrane_scalar_support::scalar_text(&failing_parser(text)
                                    .ok().is_none())
                                );
                                println!(
                                    "{}{}{}", terrane_scalar_support::scalar_text(&{ let
                                    __terrane_shared_argument_0 =
                                    terrane_int_support::Int::from(5_i128); local
                                    .get(__terrane_shared_argument_0) }),
                                    terrane_scalar_support::scalar_text(&{ let
                                    __terrane_shared_argument_0 =
                                    terrane_int_support::Int::from(6_i128); local
                                    .radix(__terrane_shared_argument_0) }),
                                    terrane_scalar_support::scalar_text(&{ let
                                    __terrane_shared_argument_0 =
                                    terrane_int_support::Int::from(7_i128); local
                                    .parse(__terrane_shared_argument_0) })
                                );
                                break '__terrane_normal_0;
                            };
                            {
                                let _ = moved
                                    .insert(source.take().expect("flow-proven availability"));
                                println!(
                                    "{}", terrane_scalar_support::scalar_text(&moved.as_ref()
                                    .expect("flow-proven available binding"))
                                );
                                break '__terrane_pending_return_0 ();
                            }
                        }
                        break '__terrane_after_0;
                    };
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
