pub struct Wrong;

impl Wrong {
    pub fn new() -> Self {
        Self
    }
}

impl provider::Maker<keys::Key> for Wrong {}
