// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: standard-byte-streams
fn main() {
    let input: ByteReader;
    let reader: ByteReader;
    let first: ReadResult;
    let remainder: ReadResult;
    let output: ByteWriter;
    let writer: ByteWriter;
    let first_write: WriteResult;
    let second_write: WriteResult;
    let prefix: WriteResult;
    let partial: WriteResult;
    let resumed: WriteResult;
    let flushed: StreamOperationResult;
    let synced: StreamOperationResult;
    let fully_synced: StreamOperationResult;
    let input_closed: StreamOperationResult;
    let output_closed: StreamOperationResult;
    input = stdin();
    reader = input;
    first = {
        let __terrane_shared_argument_0 = terrane_int_support::Int::from(3_i128);
        reader.read_exact(__terrane_shared_argument_0)
    };
    if first.failed {
        println!("{}", terrane_scalar_support::scalar_text(&first.message));
    }
    if first.completed.clone() != terrane_int_support::Int::from(3_i128) || first.end {
        println!("{}", String::from("unexpected first read"));
    }
    remainder = {
        let __terrane_shared_argument_0 = terrane_int_support::Int::from(100_i128);
        reader.read_all(__terrane_shared_argument_0)
    };
    if remainder.failed {
        println!("{}", terrane_scalar_support::scalar_text(&remainder.message));
    }
    if remainder.completed.clone() != terrane_int_support::Int::from(4_i128)
        || !remainder.end
    {
        println!("{}", String::from("unexpected remainder"));
    }
    output = stdout();
    writer = output;
    first_write = {
        let __terrane_shared_argument_0 = first.data.clone();
        writer.write_all(__terrane_shared_argument_0)
    };
    if first_write.failed {
        println!("{}", terrane_scalar_support::scalar_text(&first_write.message));
    }
    second_write = {
        let __terrane_shared_argument_0 = remainder.data.clone();
        writer.write_all(__terrane_shared_argument_0)
    };
    if second_write.failed {
        println!("{}", terrane_scalar_support::scalar_text(&second_write.message));
    }
    prefix = {
        let __terrane_shared_argument_0 = Vec::<u8>::from([100]);
        writer.write(__terrane_shared_argument_0)
    };
    partial = WriteResult::terrane_construct(
        Vec::<u8>::from([100, 101, 102]),
        terrane_int_support::Int::from(1_i128),
        false,
        String::from(""),
        false,
    );
    resumed = {
        let __terrane_shared_argument_0 = partial;
        writer.resume(__terrane_shared_argument_0)
    };
    if prefix.completed.clone() != terrane_int_support::Int::from(1_i128)
        || resumed.completed.clone() != terrane_int_support::Int::from(3_i128)
    {
        println!("{}", String::from("unexpected resumed write"));
    }
    flushed = writer.flush();
    if flushed.failed {
        println!("{}", terrane_scalar_support::scalar_text(&flushed.message));
    }
    synced = writer.sync_data();
    if !synced.failed {
        println!("{}", String::from("unexpected standard stream sync"));
    }
    fully_synced = writer.sync_all();
    if !fully_synced.failed {
        println!("{}", String::from("unexpected standard stream full sync"));
    }
    input_closed = reader.close();
    if input_closed.failed {
        println!("{}", terrane_scalar_support::scalar_text(&input_closed.message));
    }
    output_closed = writer.close();
    if output_closed.failed {
        println!("{}", terrane_scalar_support::scalar_text(&output_closed.message));
    }
}
