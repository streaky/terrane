// Generated deterministically by Terrane <version>.
// Source: a/model.trn
// Namespace: a
#[derive(Clone)]
pub struct BaseStorage {
    pub title: String,
}
impl BaseStorage {
    pub fn terrane_construct() -> Self {
        Self {
            title: String::from("base"),
        }
    }
    pub fn name(&self) -> String {
        return self.title.clone();
    }
}
#[derive(Clone)]
pub enum Base {
    Own(BaseStorage),
    Leaf(Leaf),
    Middle(Middle),
}
impl Base {
    pub fn terrane_construct() -> Self {
        Self::Own(BaseStorage::terrane_construct())
    }
    pub fn name(&self) -> String {
        match self {
            Self::Own(value) => value.name(),
            Self::Leaf(value) => value.name(),
            Self::Middle(value) => value.name(),
        }
    }
    pub fn terrane_field_title(&self) -> &String {
        match self {
            Self::Own(value) => &value.title,
            Self::Leaf(value) => &value.title,
            Self::Middle(value) => &value.title,
        }
    }
    pub fn terrane_field_title_mut(&mut self) -> &mut String {
        match self {
            Self::Own(value) => &mut value.title,
            Self::Leaf(value) => &mut value.title,
            Self::Middle(value) => &mut value.title,
        }
    }
}
#[derive(Clone)]
pub struct Leaf {
    pub title: String,
}
impl Leaf {
    pub fn terrane_construct() -> Self {
        Self {
            title: String::from("base"),
        }
    }
    pub fn name(&self) -> String {
        return String::from("leaf");
    }
}
fn main() {
    let value: Base;
    let mut maybe: Option<Base>;
    value = Base::Leaf(Leaf::terrane_construct());
    println!("{}", terrane_scalar_support::scalar_text(&value.name()));
    maybe = None;
    println!("{}", terrane_scalar_support::scalar_text(&(&maybe).is_none()));
    maybe = Some(Base::Middle(Middle::terrane_construct()));
    if (&maybe).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&match &maybe { Some(value) =>
            value, _ => unreachable!("flow-proven storage refinement") } .name())
        );
    }
}
// Source: b/model.trn
// Namespace: b
#[derive(Clone)]
pub struct Middle {
    pub title: String,
}
impl Middle {
    pub fn terrane_construct() -> Self {
        Self {
            title: String::from("base"),
        }
    }
    pub fn name(&self) -> String {
        return String::from("middle");
    }
}
