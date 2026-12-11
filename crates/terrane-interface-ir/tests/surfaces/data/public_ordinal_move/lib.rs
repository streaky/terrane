pub struct NonClone;
pub struct Payload(pub Vec<NonClone>, pub Vec<NonClone>);
pub fn make_value() -> Payload { Payload(vec![NonClone], vec![NonClone, NonClone]) }
