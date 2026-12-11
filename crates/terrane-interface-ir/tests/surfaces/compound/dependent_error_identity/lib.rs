pub use public_owner::NewFailure;
pub fn new_version(ok: bool) -> Result<i64, public_owner::NewFailure> { if ok { Ok(1) } else { Err(public_owner::NewFailure) } }
pub fn opaque_transitive(ok: bool) -> Result<i64, hidden_owner::NewFailure> { if ok { Ok(1) } else { Err(hidden_owner::NewFailure) } }
