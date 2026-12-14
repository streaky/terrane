// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
fn take_list<TerraneType54>(
    items: &mut terrane_collection_support::List<TerraneType54>,
) -> terrane_collection_support::List<TerraneType54> {
    return std::mem::replace(items, terrane_collection_support::List::new(vec![]));
}
#[derive(Clone)]
pub struct Holder<TerraneType54> {
    __terrane_phantom: std::marker::PhantomData<fn(TerraneType54)>,
    pub items: terrane_collection_support::List<TerraneType54>,
}
impl<TerraneType54> Holder<TerraneType54> {
    pub fn terrane_construct(
        items: terrane_collection_support::List<TerraneType54>,
    ) -> Self {
        let mut __terrane_constructed_value = Self {
            __terrane_phantom: std::marker::PhantomData,
            items: terrane_collection_support::List::<TerraneType54>::new(Vec::new()),
        };
        __terrane_constructed_value.construct(items);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, items: terrane_collection_support::List<TerraneType54>) {
        {
            let __terrane_value: terrane_collection_support::List<TerraneType54> = items;
            self.items = __terrane_value;
        }
    }
    pub fn take(&mut self) -> terrane_collection_support::List<TerraneType54> {
        return take_list(&mut self.items);
    }
}
fn main() {
    let source: String;
    let loan: &String;
    let bag: terrane_collection_support::List<&String>;
    let mut holder_value: Holder<&String>;
    let observer: &mut Holder<&String>;
    let result: terrane_collection_support::List<&String>;
    let moved: Holder<&String>;
    source = String::from("source");
    loan = &source;
    bag = terrane_collection_support::List::<&String>::new(vec![loan]);
    holder_value = Holder::<&String>::terrane_construct(bag);
    observer = &mut holder_value;
    result = (*observer).take();
    moved = holder_value;
    println!(
        "{}{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(moved
        .items.length())), terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        0 /* terrane-site: case.trn:26:39-26:40 */); __terrane_raised(result
        .get_or_error(__terrane_index), 1 /* terrane-site: case.trn:26:32-26:41 */) })
    );
}
