pub struct Holder(String);

#[derive(Clone, Copy)]
pub struct CopyView<'a>(&'a str);

impl Holder {
    pub fn copy_view(&self) -> CopyView<'_> { CopyView(&self.0) }
}

impl CopyView<'_> {
    pub fn size(self) -> usize { self.0.len() }
}

pub fn copy_identity(value: CopyView<'_>) -> CopyView<'_> { value }
