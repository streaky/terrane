pub mod packet {
    pub struct Response<T>(pub T);
}

pub fn make_wire(status: i64) -> packet::Response<i64> {
    packet::Response(status)
}
