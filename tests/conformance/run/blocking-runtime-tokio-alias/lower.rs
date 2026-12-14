// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn main() {
    let output: ByteWriter;
    output = stdout();
    {
        let __terrane_shared_argument_0 = Vec::<
            u8,
        >::from([97, 108, 105, 97, 115, 45, 111, 107, 10]);
        output.write_all(__terrane_shared_argument_0)
    };
    output.flush();
    output.close();
}
