// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: text-writer-contracts
fn main() {
    let output: ByteWriter;
    let prefix: WriteResult;
    let writer: TextWriter;
    let partial: WriteResult;
    let resumed: WriteResult;
    let line: WriteResult;
    let data_sync: StreamOperationResult;
    let all_sync: StreamOperationResult;
    output = stdout();
    prefix = {
        let __terrane_shared_argument_0 = Vec::<u8>::from([97]);
        output.write(__terrane_shared_argument_0)
    };
    writer = {
        let __terrane_shared_argument_0 = terrane_string_support::Encoding::Utf8;
        output.text(__terrane_shared_argument_0)
    };
    partial = WriteResult::terrane_construct(
        Vec::<u8>::from([97, 98, 99]),
        terrane_int_support::Int::from(1_i128),
        false,
        String::from(""),
        false,
    );
    resumed = {
        let __terrane_shared_argument_0 = partial;
        writer.resume(__terrane_shared_argument_0)
    };
    line = {
        let __terrane_shared_argument_0 = String::from("x");
        writer.line(__terrane_shared_argument_0)
    };
    data_sync = writer.sync_data();
    all_sync = writer.sync_all();
    println!("{}", terrane_scalar_support::scalar_text(&prefix.completed));
    println!("{}", terrane_scalar_support::scalar_text(&resumed.completed));
    println!("{}", terrane_scalar_support::scalar_text(&line.completed));
    println!("{}", terrane_scalar_support::scalar_text(&data_sync.failed));
    println!("{}", terrane_scalar_support::scalar_text(&all_sync.failed));
    writer.close();
}
