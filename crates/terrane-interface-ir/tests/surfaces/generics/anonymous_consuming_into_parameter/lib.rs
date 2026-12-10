pub struct Radius(f32);
impl From<f32> for Radius { fn from(value: f32) -> Self { Radius(value) } }
pub struct Border(Radius);
impl Border {
    pub fn rounded(self, radius: impl Into<Radius>) -> Self { Self(radius.into()) }
}
