use std::borrow::Cow;

#[derive(Clone)]
pub struct MetadataText { _text: String }
pub struct TypedRecord(MetadataText);

impl TypedRecord {
    pub fn metadata(&self, owned: bool) -> Cow<'_, MetadataText> {
        if owned {
            Cow::Owned(MetadataText { _text: "transient label".to_owned() })
        } else {
            Cow::Borrowed(&self.0)
        }
    }
}
