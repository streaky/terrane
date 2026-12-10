pub trait Service<T> { fn serve(self) -> i64; }
pub struct SelectedLayer<F, T>(F, std::marker::PhantomData<T>);
pub fn choose<F, T>(function: F) -> SelectedLayer<F, T> {
    SelectedLayer(function, std::marker::PhantomData)
}
impl<F: Fn(T) -> i64, T: Default> Service<T> for SelectedLayer<F, T> {
    fn serve(self) -> i64 { (self.0)(T::default()) }
}
pub fn serve<L: Service<T> + 'static, T>(layer: L) -> i64 { layer.serve() }
