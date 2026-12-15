// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: text-stream-decode-failure
fn read_all(input: TextReader) -> Result<String, TerraneError> {
    let decoded: TextReadResult;
    decoded = {
        let __terrane_shared_argument_0 = terrane_int_support::Int::from(10_i128);
        __terrane_traced_err(
            input.read_all(__terrane_shared_argument_0),
            0 /* terrane-site: case.trn:6:15-6:33 */,
        )?
    };
    input.close();
    return Ok(decoded.text.clone());
}
fn main() {
    let bytes_input: ByteReader;
    let mut input: Option<TextReader> = None;
    bytes_input = stdin();
    let _ = input
        .insert({
            let __terrane_shared_argument_0 = terrane_string_support::Encoding::Utf8;
            bytes_input.text(__terrane_shared_argument_0)
        });
    let __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_traced_completion!(read_all(input
                .take().expect("flow-proven availability")), 1 /* terrane-site: case.trn:14:17-14:37 */))
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0
                    && __terrane_error_0.kind == TerraneErrorKind::DecodeError
                {
                    __terrane_handled_0 = true;
                    println!("{}", String::from("caught decode"));
                }
                if !__terrane_handled_0 {
                    return TerraneCompletion::Error(__terrane_error_0);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_0 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    return ();
}
