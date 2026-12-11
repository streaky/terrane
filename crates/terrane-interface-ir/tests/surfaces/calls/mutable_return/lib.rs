pub struct Canvas { _total: i64 }
pub struct Host { canvas: Canvas }

impl Host {
    pub fn base_mut(&mut self) -> &mut Canvas {
        &mut self.canvas
    }
}
