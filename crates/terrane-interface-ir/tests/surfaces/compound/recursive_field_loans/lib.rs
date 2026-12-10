use std::collections::HashMap;
pub struct Observed(String);
pub struct MixedDescriptor<'a> {
    pub pair: Option<(&'a str, String)>,
    pub rows: Vec<(&'a str, String)>,
    pub items: HashMap<&'a str, Observed>,
}
