use proc_macro::TokenStream;

#[proc_macro]
pub fn make_value(_input: TokenStream) -> TokenStream {
    "pub fn macro_value() -> i64 { 21 }".parse().unwrap()
}
