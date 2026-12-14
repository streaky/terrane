// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: stream-read-exact-eof
fn main() {
    let input: ByteReader;
    let result: ReadResult;
    input = stdin();
    result = {
        let __terrane_shared_argument_0 = terrane_int_support::Int::from(5_i128);
        input.read_exact(__terrane_shared_argument_0)
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_string_argument_0 =
        terrane_string_support::Encoding::Utf8;
        __terrane_raised(terrane_string_support::decode(&result.data,
        __terrane_string_argument_0), 0 /* terrane-site: case.trn:6:13-6:37 */) })
    );
    println!("{}", terrane_scalar_support::scalar_text(&result.completed));
    println!("{}", terrane_scalar_support::scalar_text(&result.end));
    println!("{}", terrane_scalar_support::scalar_text(&result.failed));
    input.close();
}
