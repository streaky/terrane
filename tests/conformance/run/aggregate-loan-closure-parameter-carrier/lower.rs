// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
#[derive(Clone)]
pub struct Holder<'loan_fields> {
    pub items: terrane_collection_support::List<&'loan_fields String>,
    pub count: terrane_int_support::Int,
}
impl<'loan_fields> Holder<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self {
            items: terrane_collection_support::List::<&String>::new(Vec::new()),
            count: terrane_int_support::Int::from(0_i128),
        }
    }
}
fn main() {
    let original: Holder<'_>;
    let bump: std::sync::Arc<
        dyn Fn(Holder<'_>) -> terrane_int_support::Int + Send + Sync,
    >;
    original = Holder::terrane_construct();
    bump = {
        std::sync::Arc::new(move |receiver: Holder<'_>| -> terrane_int_support::Int {
            let mut receiver: Holder<'_> = receiver;
            {
                let __terrane_value: terrane_int_support::Int = receiver.count.clone()
                    + terrane_int_support::Int::from(1_i128);
                receiver.count = __terrane_value;
            }
            return receiver.count.clone();
        })
    };
    println!("{}", terrane_scalar_support::scalar_text(&bump(original.clone())));
    println!("{}", terrane_scalar_support::scalar_text(&original.count));
}
