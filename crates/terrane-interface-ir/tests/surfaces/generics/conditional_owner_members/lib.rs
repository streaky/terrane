pub struct CloneBox<T>(T);
impl<T: Copy> CloneBox<T> {
    pub fn reject<U>(&self, _input: U) -> Result<(), std::io::Error> {
        Err(std::io::Error::other("rejected"))
    }
}
