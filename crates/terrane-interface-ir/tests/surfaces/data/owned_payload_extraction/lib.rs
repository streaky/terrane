pub struct NonClonePayload(String);
pub enum OwnedEvent { Payload(NonClonePayload), Other }
pub fn non_clone_payload(value: String) -> NonClonePayload { NonClonePayload(value) }
pub fn consume_payload(value: NonClonePayload) -> String { value.0 }
