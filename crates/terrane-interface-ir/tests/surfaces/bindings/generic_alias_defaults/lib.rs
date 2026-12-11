pub struct Holder<T>(T);
pub type Alias<T = u8> = Holder<T>;
pub type StringAlias<T = String> = Alias<T>;
