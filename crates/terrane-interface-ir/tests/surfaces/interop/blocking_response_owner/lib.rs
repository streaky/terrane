pub use http_types::StatusCode;

#[derive(Debug)]
pub struct Error(&'static str);

impl std::fmt::Display for Error {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.0)
    }
}

impl std::error::Error for Error {}

mod sealed {
    pub trait IntoUrl {
        fn into_url(self) -> Result<String, super::Error>;
    }

    impl IntoUrl for &str {
        fn into_url(self) -> Result<String, super::Error> {
            match self.split_once("://") {
                Some(("http" | "https", address)) if !address.is_empty() => Ok(self.to_owned()),
                _ => Err(super::Error("invalid URL")),
            }
        }
    }
}

pub trait IntoUrl: sealed::IntoUrl {}
impl IntoUrl for &str {}

pub mod blocking {
    use super::{Error, IntoUrl};
    use http_types::{HeaderMap, StatusCode};

    pub struct Response {
        status: StatusCode,
        headers: HeaderMap,
        body: Vec<u8>,
    }

    impl Response {
        pub fn headers_mut(&mut self) -> &mut HeaderMap { &mut self.headers }
        pub fn status(&self) -> StatusCode { self.status }
        pub fn text(self) -> Result<String, Error> {
            String::from_utf8(self.body).map_err(|_| Error("non-UTF-8 body"))
        }
    }

    pub fn get<T: IntoUrl>(url: T) -> Result<Response, Error> {
        let body = url.into_url()?.into_bytes();
        Ok(Response { status: StatusCode::OK, headers: HeaderMap::new(), body })
    }
}
