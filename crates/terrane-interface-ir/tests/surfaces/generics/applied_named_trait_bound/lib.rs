pub trait Service<T> { fn serve(self) -> i64; }
pub fn serve<L: Service<T>, T>(layer: L) -> i64 { layer.serve() }
