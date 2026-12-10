pub struct Vector2 { x: f32, y: f32 }
impl Vector2 {
    pub fn new(x: f32, y: f32) -> Self { Self { x, y } }
    pub fn length(&self) -> f32 { (self.x * self.x + self.y * self.y).sqrt() }
}
