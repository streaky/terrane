// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: standard-stderr-stream
fn main() {
    let error: ByteWriter;
    let written: WriteResult;
    error = stderr();
    written = {
        let __terrane_shared_argument_0 = Vec::<
            u8,
        >::from([116, 121, 112, 101, 100, 32, 115, 116, 100, 101, 114, 114, 10]);
        error.write_all(__terrane_shared_argument_0)
    };
    if written.failed {
        println!("{}", terrane_scalar_support::scalar_text(&written.message));
    }
    error.close();
}
