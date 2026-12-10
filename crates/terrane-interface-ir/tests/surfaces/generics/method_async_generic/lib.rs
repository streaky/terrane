pub struct Cell<T>(T);
pub struct Factory;
impl Factory {
    pub async fn create_async<T: Copy>(&self, value: T) -> Cell<T> { Cell(value) }
}
