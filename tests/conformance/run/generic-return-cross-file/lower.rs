// Generated deterministically by Terrane <version>.
// Source: src/main.trn
// Namespace: generic-return-cross-file
#[derive(Clone)]
pub struct Slot<TerraneType54> {
    __terrane_phantom: std::marker::PhantomData<fn(TerraneType54)>,
    pub value: Option<TerraneType54>,
}
impl<TerraneType54> Slot<TerraneType54> {
    pub fn terrane_construct() -> Self {
        Self {
            __terrane_phantom: std::marker::PhantomData,
            value: None,
        }
    }
}
fn make() -> Slot<String> {
    return Slot::<String>::terrane_construct();
}
fn main() {
    let mut numeric: Slot<terrane_int_support::Int>;
    let number: Option<terrane_int_support::Int>;
    let mut made: Slot<String>;
    let value: Option<String>;
    numeric = other();
    {
        let __terrane_value: Option<terrane_int_support::Int> = Some(
            terrane_int_support::Int::from(42_i128),
        );
        numeric.value = __terrane_value;
    }
    number = numeric.value.clone();
    if (&number).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&match &number { Some(value) =>
            value, _ => unreachable!("flow-proven storage refinement") })
        );
    }
    made = make();
    {
        let __terrane_value: Option<String> = Some(String::from("ready"));
        made.value = __terrane_value;
    }
    value = made.value.clone();
    if (&value).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&match &value { Some(value) =>
            value, _ => unreachable!("flow-proven storage refinement") })
        );
    }
}
// Source: src/other.trn
// Namespace: generic-return-cross-file
fn other() -> Slot<terrane_int_support::Int> {
    return Slot::<terrane_int_support::Int>::terrane_construct();
}
