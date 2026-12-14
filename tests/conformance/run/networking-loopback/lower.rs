// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
fn main() {
    __terrane_run(async move {
        let loopback: IpResult;
        let address: SocketResult;
        let bound: UdpResult;
        let socket: UdpSocket;
        let destination: SocketResult;
        let configured: IoOperationResult;
        let cancellation: CancellationToken;
        let options: IoOperationOptions;
        let sent: DatagramIoResult;
        let received: DatagramIoResult;
        let bytes_output: ByteWriter;
        let output: TextWriter;
        let written: WriteResult;
        loopback = ip_address_from_string(String::from("127.0.0.1"));
        address = socket_address_from_ip(
            loopback.value.clone(),
            terrane_int_support::Int::from(0_i128),
        );
        bound = bind_udp(address.value.clone());
        socket = bound.value;
        destination = socket_address_from_string(socket.local_address.clone());
        configured = {
            let __terrane_shared_argument_0 = UdpOptions::terrane_construct(
                false,
                terrane_int_support::Int::from(32_i128),
            );
            socket.configure(__terrane_shared_argument_0)
        };
        cancellation = CancellationToken::terrane_construct();
        options = IoOperationOptions::terrane_construct(
            Some(
                Clock::terrane_static_deadline(
                    __terrane_traced(
                        Duration::terrane_static_seconds(
                            terrane_int_support::Int::from(1_i128),
                        ),
                        0 /* terrane-site: case.trn:17:65-17:85 */,
                    ),
                ),
            ),
            Some(cancellation),
        );
        sent = __terrane_await({
                let __terrane_shared_argument_0 = Vec::<
                    u8,
                >::from([116, 101, 114, 114, 97, 110, 101]);
                let __terrane_shared_argument_1 = destination.value.clone();
                let __terrane_shared_argument_2 = Some(options.clone());
                let __terrane_shared_argument_3 = __terrane_shared_argument_0;
                let __terrane_shared_argument_4 = __terrane_shared_argument_1;
                let __terrane_shared_argument_5 = __terrane_shared_argument_2;
                socket
                    .send_to(
                        __terrane_shared_argument_3,
                        __terrane_shared_argument_4,
                        __terrane_shared_argument_5,
                    )
            })
            .await;
        received = __terrane_await({
                let __terrane_shared_argument_0 = terrane_int_support::Int::from(
                    32_i128,
                );
                let __terrane_shared_argument_1 = Some(options);
                let __terrane_shared_argument_2 = __terrane_shared_argument_0;
                let __terrane_shared_argument_3 = __terrane_shared_argument_1;
                socket
                    .receive_from(
                        __terrane_shared_argument_2,
                        __terrane_shared_argument_3,
                    )
            })
            .await;
        println!("{}", terrane_scalar_support::scalar_text(&! configured.failed));
        println!("{}", terrane_scalar_support::scalar_text(&sent.completed));
        bytes_output = stdout();
        output = {
            let __terrane_shared_argument_0 = terrane_string_support::Encoding::Utf8;
            bytes_output.text(__terrane_shared_argument_0)
        };
        written = {
            let __terrane_shared_argument_0 = {
                let __terrane_string_argument_0 = terrane_string_support::Encoding::Utf8;
                __terrane_raised(
                    terrane_string_support::decode(
                        &received.data,
                        __terrane_string_argument_0,
                    ),
                    1 /* terrane-site: case.trn:24:29-24:55 */,
                )
            };
            output.line(__terrane_shared_argument_0)
        };
        if written.failed {
            println!("{}", terrane_scalar_support::scalar_text(&written.message));
        }
        println!("{}", terrane_scalar_support::scalar_text(&! received.truncated));
        socket.close();
    });
}
