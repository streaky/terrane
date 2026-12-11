use error_owner::ExternalError;
pub fn fail() -> Result<(), ExternalError> { Err(ExternalError) }
