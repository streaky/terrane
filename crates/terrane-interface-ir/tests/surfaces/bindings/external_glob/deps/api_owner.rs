pub mod classes {
    pub struct Node2D(f32, f32);
    impl Node2D {
        pub fn new(x: f32, y: f32) -> Self { Self(x,y) }
    }
}
