use std::collections::{BTreeMap, HashMap};

pub struct Generic<T> {
    pub optional: Option<T>,
    pub item: T,
    pub backup: Option<T>,
}

pub struct Ordered {
    pub maybe: Option<(Option<u32>, Option<u32>)>,
    pub scalar: char,
    pub r#match: u8,
    pub ordinal: isize,
    pub ordered: BTreeMap<String, u16>,
    pub unordered: HashMap<String, u16>,
    pub later: Option<u32>,
}

pub struct Ordinal(pub i32, pub String);

impl Ordinal {
    pub fn construct() -> Self {
        Self(0, String::new())
    }
}

pub struct Materialized<'a> {
    pub rows: Vec<(&'a str, String)>,
    pub slice: &'a [u16],
    pub optional: Option<&'a str>,
}

pub struct GenericMaterialized<'a, T> {
    pub value: T,
    pub text: Option<&'a str>,
}

pub struct HiddenOrdinal(i64, pub u8);

#[non_exhaustive]
pub struct NonExhaustive {
    pub count: u32,
}

pub struct NestedOptional {
    pub count: Option<Option<u32>>,
}

pub struct MixedTuple {
    pub value: (u32, String),
}

pub struct Escaping<'a> {
    pub value: &'static str,
    pub borrowed: &'a str,
}
