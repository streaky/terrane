// Vendored support crates: terrane-int-support, terrane-collection-support, terrane-scalar-support, terrane-string-support
type TerraneSite = u32;
const TERRANE_NO_SITE: TerraneSite = u32::MAX;
#[allow(dead_code, reason = "custom descriptors are absent from some lowered programs")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DescriptorId(u16);
#[allow(
    dead_code,
    reason = "one canonical runtime enum covers every compiler-owned throwable kind"
)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u16)]
enum TerraneErrorKind {
    ArithmeticOverflow,
    DivisionByZero,
    IntegerConversionOverflow,
    NegativeShiftCount,
    CoercionError,
    DecodeError,
    ReplaceError,
    IndexError,
    MissingKey,
    ResourceError,
    SourceError,
}
impl TerraneErrorKind {
    fn display_name(self) -> &'static str {
        match self {
            Self::ArithmeticOverflow => "arithmetic-overflow",
            Self::DivisionByZero => "division-by-zero",
            Self::IntegerConversionOverflow => "integer-conversion-overflow",
            Self::NegativeShiftCount => "negative-shift-count",
            Self::CoercionError => "coercion-error",
            Self::DecodeError => "decode-error",
            Self::ReplaceError => "replace-error",
            Self::IndexError => "index-error",
            Self::MissingKey => "missing-key",
            Self::ResourceError => "resource-error",
            Self::SourceError => "error",
        }
    }
    fn default_message(self) -> &'static str {
        match self {
            Self::ArithmeticOverflow => "fixed-width integer arithmetic overflow",
            Self::DivisionByZero => "integer division by zero",
            Self::IntegerConversionOverflow => "integer conversion overflow",
            Self::NegativeShiftCount => "negative integer shift count",
            Self::CoercionError => "coercion has no compatible result",
            Self::DecodeError => "invalid byte sequence for selected encoding",
            Self::ReplaceError => {
                "replacement search and replacement lists have different lengths"
            }
            Self::IndexError => "collection index is out of range",
            Self::MissingKey => "collection key is absent",
            Self::ResourceError => {
                "integer shift count cannot be represented on this target"
            }
            Self::SourceError => "source error",
        }
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
struct TerraneErrorDetail {
    message: Option<String>,
    rendered_message: Option<String>,
    cause: Option<std::boxed::Box<TerraneError>>,
    frames: Vec<TerraneSite>,
    structured: Vec<String>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TerraneError {
    kind: TerraneErrorKind,
    origin: TerraneSite,
    detail: Option<std::boxed::Box<TerraneErrorDetail>>,
}
#[cfg(target_pointer_width = "64")]
const _: () = assert!(std::mem::size_of::< TerraneError > () == 16);
#[cfg(target_pointer_width = "64")]
const _: () = assert!(std::mem::size_of::< Result < i64, TerraneError >> () == 16);
#[allow(
    dead_code,
    reason = "one canonical runtime implementation serves every lowered error shape"
)]
impl TerraneError {
    #[cold]
    #[inline(never)]
    fn raised(kind: TerraneErrorKind, origin: TerraneSite) -> Self {
        Self { kind, origin, detail: None }
    }
    #[cold]
    #[inline(never)]
    fn raised_with_message(
        kind: TerraneErrorKind,
        message: impl Into<String>,
        origin: TerraneSite,
    ) -> Self {
        Self {
            kind,
            origin,
            detail: Some(
                std::boxed::Box::new(TerraneErrorDetail {
                    message: Some(message.into()),
                    rendered_message: None,
                    cause: None,
                    frames: Vec::new(),
                    structured: Vec::new(),
                }),
            ),
        }
    }
    #[cold]
    #[inline(never)]
    fn raised_with_rendered_message(
        kind: TerraneErrorKind,
        message: impl Into<String>,
        rendered_message: Option<String>,
        origin: TerraneSite,
    ) -> Self {
        Self {
            kind,
            origin,
            detail: Some(
                std::boxed::Box::new(TerraneErrorDetail {
                    message: Some(message.into()),
                    rendered_message,
                    cause: None,
                    frames: Vec::new(),
                    structured: Vec::new(),
                }),
            ),
        }
    }
    #[cold]
    #[inline(never)]
    fn with_cause(mut self, cause: TerraneError) -> Self {
        self
            .detail
            .get_or_insert_with(|| {
                std::boxed::Box::new(TerraneErrorDetail {
                    message: None,
                    rendered_message: None,
                    cause: None,
                    frames: Vec::new(),
                    structured: Vec::new(),
                })
            })
            .cause = Some(std::boxed::Box::new(cause));
        self
    }
    #[cold]
    #[inline(never)]
    fn attributed(mut self, origin: TerraneSite) -> Self {
        debug_assert_eq!(self.origin, TERRANE_NO_SITE);
        self.origin = origin;
        self
    }
    #[cold]
    #[inline(never)]
    fn at(mut self, frame: TerraneSite) -> Self {
        self.detail
            .get_or_insert_with(|| {
                std::boxed::Box::new(TerraneErrorDetail {
                    message: None,
                    rendered_message: None,
                    cause: None,
                    frames: Vec::new(),
                    structured: Vec::new(),
                })
            })
            .frames
            .push(frame);
        self
    }
    fn message(&self) -> &str {
        self.detail
            .as_ref()
            .and_then(|detail| detail.message.as_deref())
            .unwrap_or_else(|| self.kind.default_message())
    }
    fn rendered_message(&self) -> &str {
        self.detail
            .as_ref()
            .and_then(|detail| detail.rendered_message.as_deref())
            .unwrap_or_else(|| self.message())
    }
    fn descriptor_name(&self) -> &str {
        self.kind.display_name()
    }
    fn source_frames(&self) -> Vec<String> {
        let mut frames = Vec::new();
        if self.origin != TERRANE_NO_SITE {
            frames.push(__terrane_trace::render(self.origin));
        }
        if let Some(detail) = &self.detail {
            frames
                .extend(
                    detail.frames.iter().map(|frame| __terrane_trace::render(*frame)),
                );
        }
        frames
    }
    fn with_structured_details(mut self, structured: Vec<String>) -> Self {
        self
            .detail
            .get_or_insert_with(|| {
                std::boxed::Box::new(TerraneErrorDetail {
                    message: None,
                    rendered_message: None,
                    cause: None,
                    frames: Vec::new(),
                    structured: Vec::new(),
                })
            })
            .structured = structured;
        self
    }
    fn structured_details(&self) -> &[String] {
        self.detail.as_deref().map_or(&[], |detail| detail.structured.as_slice())
    }
    #[cold]
    #[inline(never)]
    fn render(&self) -> String {
        let mut rendered = format!(
            "{}: {}", self.kind.display_name(), self.rendered_message()
        );
        if let Some(cause) = self
            .detail
            .as_ref()
            .and_then(|detail| detail.cause.as_ref())
        {
            rendered.push_str("\ncaused by: ");
            rendered.push_str(&cause.render());
        }
        if self.origin != TERRANE_NO_SITE {
            rendered.push_str("\nat ");
            rendered.push_str(&__terrane_trace::render(self.origin));
        }
        if let Some(detail) = &self.detail {
            for frame in &detail.frames {
                rendered.push_str("\nat ");
                rendered.push_str(&__terrane_trace::render(*frame));
            }
        }
        rendered
    }
}
impl std::fmt::Display for TerraneError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.render())
    }
}
#[allow(
    dead_code,
    reason = "fresh support failures are absent from some lowered programs"
)]
trait TerraneRaised {
    fn raised(self, origin: TerraneSite) -> TerraneError;
}
pub struct TerraneForeignError(TerraneError);
impl TerraneForeignError {
    pub fn render(&self) -> String {
        self.0.render()
    }
}
impl TerraneRaised for TerraneForeignError {
    fn raised(self, origin: TerraneSite) -> TerraneError {
        self.0.attributed(origin)
    }
}
impl TerraneRaised for terrane_int_support::ArithmeticError {
    fn raised(self, origin: TerraneSite) -> TerraneError {
        use terrane_int_support::ArithmeticError;
        match self {
            ArithmeticError::DivisionByZero => {
                TerraneError::raised(TerraneErrorKind::DivisionByZero, origin)
            }
            ArithmeticError::ArithmeticOverflow => {
                TerraneError::raised(TerraneErrorKind::ArithmeticOverflow, origin)
            }
            ArithmeticError::NegativeShiftCount => {
                TerraneError::raised(TerraneErrorKind::NegativeShiftCount, origin)
            }
            ArithmeticError::ShiftCountTooLarge => {
                TerraneError::raised(TerraneErrorKind::ResourceError, origin)
            }
            error @ (ArithmeticError::IntegerConversionOverflow
            | ArithmeticError::IntegerConversionOverflowDetail { .. }) => {
                TerraneError::raised_with_message(
                    TerraneErrorKind::IntegerConversionOverflow,
                    error.to_string(),
                    origin,
                )
            }
            error @ (ArithmeticError::InvalidRadix
            | ArithmeticError::InvalidRadixText) => {
                TerraneError::raised_with_message(
                    TerraneErrorKind::CoercionError,
                    error.to_string(),
                    origin,
                )
            }
        }
    }
}
impl TerraneRaised for terrane_string_support::DecodeError {
    fn raised(self, origin: TerraneSite) -> TerraneError {
        TerraneError::raised_with_message(
            TerraneErrorKind::DecodeError,
            self.to_string(),
            origin,
        )
    }
}
impl TerraneRaised for terrane_string_support::ReplaceError {
    fn raised(self, origin: TerraneSite) -> TerraneError {
        TerraneError::raised_with_message(
            TerraneErrorKind::ReplaceError,
            self.to_string(),
            origin,
        )
    }
}
impl TerraneRaised for terrane_collection_support::IndexError {
    fn raised(self, origin: TerraneSite) -> TerraneError {
        TerraneError::raised_with_message(
            TerraneErrorKind::IndexError,
            self.to_string(),
            origin,
        )
    }
}
impl TerraneRaised for terrane_collection_support::MissingKey {
    fn raised(self, origin: TerraneSite) -> TerraneError {
        TerraneError::raised_with_message(
            TerraneErrorKind::MissingKey,
            self.to_string(),
            origin,
        )
    }
}
impl TerraneRaised for terrane_collection_support::RangeStepError {
    fn raised(self, origin: TerraneSite) -> TerraneError {
        TerraneError::raised_with_message(
            TerraneErrorKind::SourceError,
            self.to_string(),
            origin,
        )
    }
}
#[allow(
    dead_code,
    reason = "terminating fresh failures are absent from some lowered programs"
)]
#[cold]
#[inline(never)]
fn __terrane_raise<E: TerraneRaised>(error: E, origin: TerraneSite) -> ! {
    __terrane_uncaught(error.raised(origin))
}
#[allow(
    dead_code,
    reason = "propagating failures are absent from some lowered programs"
)]
#[cold]
#[inline(never)]
fn __terrane_trace_error(error: TerraneError, frame: TerraneSite) -> TerraneError {
    error.at(frame)
}
#[allow(
    dead_code,
    reason = "terminating fresh failures are absent from some lowered programs"
)]
#[inline]
fn __terrane_raised<T, E: TerraneRaised>(
    result: Result<T, E>,
    origin: TerraneSite,
) -> T {
    result.unwrap_or_else(|error| __terrane_raise(error, origin))
}
#[allow(
    dead_code,
    reason = "fresh failure propagation is absent from some lowered programs"
)]
#[cold]
#[inline(never)]
fn __terrane_fresh_error<E: TerraneRaised>(
    error: E,
    origin: TerraneSite,
) -> TerraneError {
    error.raised(origin)
}
#[allow(
    dead_code,
    reason = "returning fresh failures are absent from some lowered programs"
)]
#[inline]
fn __terrane_raised_err<T, E: TerraneRaised>(
    result: Result<T, E>,
    origin: TerraneSite,
) -> Result<T, TerraneError> {
    result.map_err(|error| __terrane_fresh_error(error, origin))
}
macro_rules! __terrane_raised_completion {
    ($result:expr, $origin:expr) => {
        match $result { Ok(value) => value, Err(error) => { return
        TerraneCompletion::Error(__terrane_fresh_error(error, $origin)); } }
    };
}
#[allow(
    dead_code,
    reason = "terminating propagation is absent from some lowered programs"
)]
#[inline]
fn __terrane_traced<T>(result: Result<T, TerraneError>, frame: TerraneSite) -> T {
    result
        .unwrap_or_else(|error| __terrane_uncaught(__terrane_trace_error(error, frame)))
}
#[allow(
    dead_code,
    reason = "returning propagation is absent from some lowered programs"
)]
#[inline]
fn __terrane_traced_err<T>(
    result: Result<T, TerraneError>,
    frame: TerraneSite,
) -> Result<T, TerraneError> {
    result.map_err(|error| __terrane_trace_error(error, frame))
}
macro_rules! __terrane_traced_completion {
    ($result:expr, $frame:expr) => {
        match $result { Ok(value) => value, Err(error) => { return
        TerraneCompletion::Error(__terrane_trace_error(error, $frame)); } }
    };
}
fn __terrane_uncaught(error: TerraneError) -> ! {
    eprintln!("{}", error.render());
    std::process::exit(1);
}
fn __terrane_generated_defect(message: &str) -> ! {
    eprintln!(
        "internal compiler defect: generated program reached an impossible completion: {message}"
    );
    std::process::exit(5);
}
#[allow(dead_code)]
enum TerraneCompletion<T> {
    Normal,
    Return(T),
    Error(TerraneError),
    Break,
    Continue,
}
mod __terrane_error_registry {
    #[allow(dead_code, reason = "custom descriptors are absent from some programs")]
    pub static DESCRIPTORS: [&str; 0] = [];
}
mod __terrane_trace {
    pub struct Site {
        pub function: u32,
        pub file: u32,
        pub line: u32,
        pub column: u32,
        pub end_line: u32,
        pub end_column: u32,
    }
    pub static FILES: [&str; 1] = ["case.trn"];
    pub static FUNCTIONS: [&str; 5] = [
        "/borrowed-text-observations::indexed-read",
        "/borrowed-text-observations::indexed-contains",
        "/borrowed-text-observations::keyed-read",
        "/borrowed-text-observations::decode-input",
        "/borrowed-text-observations::main",
    ];
    pub static SITES: [Site; 58] = [
        /* terrane-site-row: site 0: /borrowed-text-observations::indexed-read (case.trn:19:27-19:33) */
        { Site { function: 0, file: 0, line: 19, column: 27, end_line: 19, end_column: 33 } },
        /* terrane-site-row: site 1: /borrowed-text-observations::indexed-read (case.trn:19:16-19:34) */
        { Site { function: 0, file: 0, line: 19, column: 16, end_line: 19, end_column: 34 } },
        /* terrane-site-row: site 2: /borrowed-text-observations::indexed-contains (case.trn:23:17-23:30) */
        { Site { function: 1, file: 0, line: 23, column: 17, end_line: 23, end_column: 30 } },
        /* terrane-site-row: site 3: /borrowed-text-observations::indexed-contains (case.trn:23:41-23:59) */
        { Site { function: 1, file: 0, line: 23, column: 41, end_line: 23, end_column: 59 } },
        /* terrane-site-row: site 4: /borrowed-text-observations::indexed-contains (case.trn:23:52-23:58) */
        { Site { function: 1, file: 0, line: 23, column: 52, end_line: 23, end_column: 58 } },
        /* terrane-site-row: site 5: /borrowed-text-observations::keyed-read (case.trn:27:16-27:38) */
        { Site { function: 2, file: 0, line: 27, column: 16, end_line: 27, end_column: 38 } },
        /* terrane-site-row: site 6: /borrowed-text-observations::decode-input (case.trn:42:12-42:31) */
        { Site { function: 3, file: 0, line: 42, column: 12, end_line: 42, end_column: 31 } },
        /* terrane-site-row: site 7: /borrowed-text-observations::main (case.trn:65:13-65:36) */
        { Site { function: 4, file: 0, line: 65, column: 13, end_line: 65, end_column: 36 } },
        /* terrane-site-row: site 8: /borrowed-text-observations::main (case.trn:72:13-72:22) */
        { Site { function: 4, file: 0, line: 72, column: 13, end_line: 72, end_column: 22 } },
        /* terrane-site-row: site 9: /borrowed-text-observations::main (case.trn:90:25-90:48) */
        { Site { function: 4, file: 0, line: 90, column: 25, end_line: 90, end_column: 48 } },
        /* terrane-site-row: site 10: /borrowed-text-observations::main (case.trn:90:12-90:49) */
        { Site { function: 4, file: 0, line: 90, column: 12, end_line: 90, end_column: 49 } },
        /* terrane-site-row: site 11: /borrowed-text-observations::main (case.trn:93:13-93:37) */
        { Site { function: 4, file: 0, line: 93, column: 13, end_line: 93, end_column: 37 } },
        /* terrane-site-row: site 12: /borrowed-text-observations::main (case.trn:99:13-99:22) */
        { Site { function: 4, file: 0, line: 99, column: 13, end_line: 99, end_column: 22 } },
        /* terrane-site-row: site 13: /borrowed-text-observations::main (case.trn:99:33-99:42) */
        { Site { function: 4, file: 0, line: 99, column: 33, end_line: 99, end_column: 42 } },
        /* terrane-site-row: site 14: /borrowed-text-observations::main (case.trn:101:13-101:26) */
        { Site { function: 4, file: 0, line: 101, column: 13, end_line: 101, end_column: 26 } },
        /* terrane-site-row: site 15: /borrowed-text-observations::main (case.trn:101:37-101:50) */
        { Site { function: 4, file: 0, line: 101, column: 37, end_line: 101, end_column: 50 } },
        /* terrane-site-row: site 16: /borrowed-text-observations::main (case.trn:103:13-103:28) */
        { Site { function: 4, file: 0, line: 103, column: 13, end_line: 103, end_column: 28 } },
        /* terrane-site-row: site 17: /borrowed-text-observations::main (case.trn:103:39-103:54) */
        { Site { function: 4, file: 0, line: 103, column: 39, end_line: 103, end_column: 54 } },
        /* terrane-site-row: site 18: /borrowed-text-observations::main (case.trn:107:13-107:20) */
        { Site { function: 4, file: 0, line: 107, column: 13, end_line: 107, end_column: 20 } },
        /* terrane-site-row: site 19: /borrowed-text-observations::main (case.trn:107:13-107:23) */
        { Site { function: 4, file: 0, line: 107, column: 13, end_line: 107, end_column: 23 } },
        /* terrane-site-row: site 20: /borrowed-text-observations::main (case.trn:108:13-108:20) */
        { Site { function: 4, file: 0, line: 108, column: 13, end_line: 108, end_column: 20 } },
        /* terrane-site-row: site 21: /borrowed-text-observations::main (case.trn:108:13-108:23) */
        { Site { function: 4, file: 0, line: 108, column: 13, end_line: 108, end_column: 23 } },
        /* terrane-site-row: site 22: /borrowed-text-observations::main (case.trn:108:34-108:41) */
        { Site { function: 4, file: 0, line: 108, column: 34, end_line: 108, end_column: 41 } },
        /* terrane-site-row: site 23: /borrowed-text-observations::main (case.trn:108:34-108:44) */
        { Site { function: 4, file: 0, line: 108, column: 34, end_line: 108, end_column: 44 } },
        /* terrane-site-row: site 24: /borrowed-text-observations::main (case.trn:109:22-109:29) */
        { Site { function: 4, file: 0, line: 109, column: 22, end_line: 109, end_column: 29 } },
        /* terrane-site-row: site 25: /borrowed-text-observations::main (case.trn:109:22-109:32) */
        { Site { function: 4, file: 0, line: 109, column: 22, end_line: 109, end_column: 32 } },
        /* terrane-site-row: site 26: /borrowed-text-observations::main (case.trn:112:13-112:31) */
        { Site { function: 4, file: 0, line: 112, column: 13, end_line: 112, end_column: 31 } },
        /* terrane-site-row: site 27: /borrowed-text-observations::main (case.trn:112:13-112:39) */
        { Site { function: 4, file: 0, line: 112, column: 13, end_line: 112, end_column: 39 } },
        /* terrane-site-row: site 28: /borrowed-text-observations::main (case.trn:112:50-112:67) */
        { Site { function: 4, file: 0, line: 112, column: 50, end_line: 112, end_column: 67 } },
        /* terrane-site-row: site 29: /borrowed-text-observations::main (case.trn:112:50-112:76) */
        { Site { function: 4, file: 0, line: 112, column: 50, end_line: 112, end_column: 76 } },
        /* terrane-site-row: site 30: /borrowed-text-observations::main (case.trn:113:13-113:54) */
        { Site { function: 4, file: 0, line: 113, column: 13, end_line: 113, end_column: 54 } },
        /* terrane-site-row: site 31: /borrowed-text-observations::main (case.trn:113:13-113:85) */
        { Site { function: 4, file: 0, line: 113, column: 13, end_line: 113, end_column: 85 } },
        /* terrane-site-row: site 32: /borrowed-text-observations::main (case.trn:113:96-113:136) */
        { Site { function: 4, file: 0, line: 113, column: 96, end_line: 113, end_column: 136 } },
        /* terrane-site-row: site 33: /borrowed-text-observations::main (case.trn:113:96-113:168) */
        { Site { function: 4, file: 0, line: 113, column: 96, end_line: 113, end_column: 168 } },
        /* terrane-site-row: site 34: /borrowed-text-observations::main (case.trn:116:17-116:27) */
        { Site { function: 4, file: 0, line: 116, column: 17, end_line: 116, end_column: 27 } },
        /* terrane-site-row: site 35: /borrowed-text-observations::main (case.trn:120:17-120:25) */
        { Site { function: 4, file: 0, line: 120, column: 17, end_line: 120, end_column: 25 } },
        /* terrane-site-row: site 36: /borrowed-text-observations::main (case.trn:120:17-120:50) */
        { Site { function: 4, file: 0, line: 120, column: 17, end_line: 120, end_column: 50 } },
        /* terrane-site-row: site 37: /borrowed-text-observations::main (case.trn:122:29-122:30) */
        { Site { function: 4, file: 0, line: 122, column: 29, end_line: 122, end_column: 30 } },
        /* terrane-site-row: site 38: /borrowed-text-observations::main (case.trn:122:16-122:31) */
        { Site { function: 4, file: 0, line: 122, column: 16, end_line: 122, end_column: 31 } },
        /* terrane-site-row: site 39: /borrowed-text-observations::main (case.trn:124:25-124:33) */
        { Site { function: 4, file: 0, line: 124, column: 25, end_line: 124, end_column: 33 } },
        /* terrane-site-row: site 40: /borrowed-text-observations::main (case.trn:124:12-124:34) */
        { Site { function: 4, file: 0, line: 124, column: 12, end_line: 124, end_column: 34 } },
        /* terrane-site-row: site 41: /borrowed-text-observations::main (case.trn:125:13-125:28) */
        { Site { function: 4, file: 0, line: 125, column: 13, end_line: 125, end_column: 28 } },
        /* terrane-site-row: site 42: /borrowed-text-observations::main (case.trn:125:52-125:60) */
        { Site { function: 4, file: 0, line: 125, column: 52, end_line: 125, end_column: 60 } },
        /* terrane-site-row: site 43: /borrowed-text-observations::main (case.trn:125:39-125:61) */
        { Site { function: 4, file: 0, line: 125, column: 39, end_line: 125, end_column: 61 } },
        /* terrane-site-row: site 44: /borrowed-text-observations::main (case.trn:127:25-127:32) */
        { Site { function: 4, file: 0, line: 127, column: 25, end_line: 127, end_column: 32 } },
        /* terrane-site-row: site 45: /borrowed-text-observations::main (case.trn:127:12-127:33) */
        { Site { function: 4, file: 0, line: 127, column: 12, end_line: 127, end_column: 33 } },
        /* terrane-site-row: site 46: /borrowed-text-observations::main (case.trn:128:13-128:28) */
        { Site { function: 4, file: 0, line: 128, column: 13, end_line: 128, end_column: 28 } },
        /* terrane-site-row: site 47: /borrowed-text-observations::main (case.trn:128:51-128:52) */
        { Site { function: 4, file: 0, line: 128, column: 51, end_line: 128, end_column: 52 } },
        /* terrane-site-row: site 48: /borrowed-text-observations::main (case.trn:128:39-128:53) */
        { Site { function: 4, file: 0, line: 128, column: 39, end_line: 128, end_column: 53 } },
        /* terrane-site-row: site 49: /borrowed-text-observations::main (case.trn:130:35-130:50) */
        { Site { function: 4, file: 0, line: 130, column: 35, end_line: 130, end_column: 50 } },
        /* terrane-site-row: site 50: /borrowed-text-observations::main (case.trn:131:12-131:38) */
        { Site { function: 4, file: 0, line: 131, column: 12, end_line: 131, end_column: 38 } },
        /* terrane-site-row: site 51: /borrowed-text-observations::main (case.trn:132:13-132:38) */
        { Site { function: 4, file: 0, line: 132, column: 13, end_line: 132, end_column: 38 } },
        /* terrane-site-row: site 52: /borrowed-text-observations::main (case.trn:132:49-132:72) */
        { Site { function: 4, file: 0, line: 132, column: 49, end_line: 132, end_column: 72 } },
        /* terrane-site-row: site 53: /borrowed-text-observations::main (case.trn:133:47-133:48) */
        { Site { function: 4, file: 0, line: 133, column: 47, end_line: 133, end_column: 48 } },
        /* terrane-site-row: site 54: /borrowed-text-observations::main (case.trn:133:34-133:49) */
        { Site { function: 4, file: 0, line: 133, column: 34, end_line: 133, end_column: 49 } },
        /* terrane-site-row: site 55: /borrowed-text-observations::main (case.trn:133:63-133:64) */
        { Site { function: 4, file: 0, line: 133, column: 63, end_line: 133, end_column: 64 } },
        /* terrane-site-row: site 56: /borrowed-text-observations::main (case.trn:133:51-133:65) */
        { Site { function: 4, file: 0, line: 133, column: 51, end_line: 133, end_column: 65 } },
        /* terrane-site-row: site 57: /borrowed-text-observations::main (case.trn:134:13-134:45) */
        { Site { function: 4, file: 0, line: 134, column: 13, end_line: 134, end_column: 45 } },
    ];
    #[cold]
    #[inline(never)]
    pub fn render(site: u32) -> String {
        let site = &SITES[usize::try_from(site).expect("site id must fit usize")];
        format!(
            "{} ({}:{}:{}-{}:{})", FUNCTIONS[usize::try_from(site.function)
            .expect("function id must fit usize")], FILES[usize::try_from(site.file)
            .expect("file id must fit usize")], site.line, site.column, site.end_line,
            site.end_column,
        )
    }
}
static TERRANE_SHARED_NEXT_THREAD_TOKEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(
    1,
);
std::thread_local! {
    static TERRANE_SHARED_THREAD_TOKEN : u64 = TERRANE_SHARED_NEXT_THREAD_TOKEN
    .try_update(std::sync::atomic::Ordering::Relaxed,
    std::sync::atomic::Ordering::Relaxed, | next | next.checked_add(1),)
    .expect("shared storage thread token space exhausted");
}
#[derive(Debug)]
pub struct TerraneSharedCell<T> {
    owner: std::sync::atomic::AtomicU64,
    value: std::sync::Mutex<T>,
}
impl<T> TerraneSharedCell<T> {
    pub fn new(value: T) -> Self {
        Self {
            owner: std::sync::atomic::AtomicU64::new(0),
            value: std::sync::Mutex::new(value),
        }
    }
    pub fn into_inner(self) -> T {
        self.value.into_inner().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
    /// Acquires exclusive shared-storage access, waiting for other threads.
    ///
    /// # Panics
    /// Panics on same-thread reentry, before attempting to wait on itself.
    ///
    /// # Errors
    /// Returns a poisoned guard if a previous holder unwound while borrowing.
    pub fn lock(&self) -> std::sync::LockResult<TerraneSharedGuard<'_, T>> {
        let token = TERRANE_SHARED_THREAD_TOKEN.with(|token| *token);
        assert!(
            self.owner.load(std::sync::atomic::Ordering::Acquire) != token,
            "shared reference borrow conflict: storage is already borrowed by this thread"
        );
        let (guard, poisoned) = match self.value.lock() {
            Ok(guard) => (guard, false),
            Err(error) => (error.into_inner(), true),
        };
        self.owner.store(token, std::sync::atomic::Ordering::Release);
        let wrapped = TerraneSharedGuard {
            owner: &self.owner,
            guard,
        };
        if poisoned { Err(std::sync::PoisonError::new(wrapped)) } else { Ok(wrapped) }
    }
}
#[derive(Debug)]
pub struct TerraneSharedGuard<'a, T> {
    owner: &'a std::sync::atomic::AtomicU64,
    guard: std::sync::MutexGuard<'a, T>,
}
impl<T> std::ops::Deref for TerraneSharedGuard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.guard
    }
}
impl<T> std::ops::DerefMut for TerraneSharedGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.guard
    }
}
impl<T> Drop for TerraneSharedGuard<'_, T> {
    fn drop(&mut self) {
        self.owner.store(0, std::sync::atomic::Ordering::Release);
    }
}
pub struct TerraneStaticObject<T> {
    current: TerraneSharedCell<std::sync::Arc<TerraneSharedCell<T>>>,
}
impl<T> TerraneStaticObject<T> {
    pub fn new(value: T) -> Self {
        Self {
            current: TerraneSharedCell::new(
                std::sync::Arc::new(TerraneSharedCell::new(value)),
            ),
        }
    }
    /// Captures the current object without retaining the replaceable slot guard.
    ///
    /// # Panics
    /// Panics if the slot is poisoned or is recursively borrowed by this thread.
    pub fn handle(&self) -> std::sync::Arc<TerraneSharedCell<T>> {
        self.current.lock().expect("static object slot lock poisoned").clone()
    }
    /// Installs a new object, releasing the slot before dropping its predecessor.
    ///
    /// # Panics
    /// Panics if the slot is poisoned, recursively borrowed, or its old object panics on drop.
    pub fn replace(&self, value: T) {
        let replacement = std::sync::Arc::new(TerraneSharedCell::new(value));
        let previous = {
            let mut current = self
                .current
                .lock()
                .expect("static object slot lock poisoned");
            std::mem::replace(&mut *current, replacement)
        };
        drop(previous);
    }
}
pub trait TerraneSharedHandle<T> {
    /// Acquires a bounded exclusive borrow of the receiver's live storage.
    ///
    /// # Errors
    /// Returns the original cell's poison state with a guard to the selected value.
    fn lock(&self) -> std::sync::LockResult<impl std::ops::DerefMut<Target = T>>;
}
impl<T> TerraneSharedHandle<T> for std::sync::Arc<TerraneSharedCell<T>> {
    fn lock(&self) -> std::sync::LockResult<impl std::ops::DerefMut<Target = T>> {
        (**self).lock()
    }
}
pub struct TerraneSharedProjection<H, U, T> {
    handle: H,
    read: fn(&U) -> &T,
    write: fn(&mut U) -> &mut T,
}
impl<H, U, T> TerraneSharedProjection<H, U, T> {
    pub fn new(handle: H, read: fn(&U) -> &T, write: fn(&mut U) -> &mut T) -> Self {
        Self { handle, read, write }
    }
}
impl<H: Clone, U, T> Clone for TerraneSharedProjection<H, U, T> {
    fn clone(&self) -> Self {
        Self::new(self.handle.clone(), self.read, self.write)
    }
}
struct TerraneSharedProjectedGuard<G, U, T> {
    guard: G,
    read: fn(&U) -> &T,
    write: fn(&mut U) -> &mut T,
}
impl<G: std::ops::Deref<Target = U>, U, T> std::ops::Deref
for TerraneSharedProjectedGuard<G, U, T> {
    type Target = T;
    fn deref(&self) -> &T {
        (self.read)(&self.guard)
    }
}
impl<G: std::ops::DerefMut<Target = U>, U, T> std::ops::DerefMut
for TerraneSharedProjectedGuard<G, U, T> {
    fn deref_mut(&mut self) -> &mut T {
        (self.write)(&mut self.guard)
    }
}
impl<H: TerraneSharedHandle<U>, U, T> TerraneSharedHandle<T>
for TerraneSharedProjection<H, U, T> {
    fn lock(&self) -> std::sync::LockResult<impl std::ops::DerefMut<Target = T>> {
        let (guard, poisoned) = match self.handle.lock() {
            Ok(guard) => (guard, false),
            Err(error) => (error.into_inner(), true),
        };
        let guard = TerraneSharedProjectedGuard {
            guard,
            read: self.read,
            write: self.write,
        };
        if poisoned { Err(std::sync::PoisonError::new(guard)) } else { Ok(guard) }
    }
}
async fn __terrane_await<F: Future>(future: F) -> F::Output {
    struct YieldOnce(bool);
    impl Future for YieldOnce {
        type Output = ();
        fn poll(
            mut self: std::pin::Pin<&mut Self>,
            context: &mut std::task::Context<'_>,
        ) -> std::task::Poll<Self::Output> {
            if self.0 {
                std::task::Poll::Ready(())
            } else {
                self.0 = true;
                context.waker().wake_by_ref();
                std::task::Poll::Pending
            }
        }
    }
    YieldOnce(false).await;
    let output = future.await;
    YieldOnce(false).await;
    output
}
#[allow(
    dead_code,
    clippy::unused_async,
    reason = "executor shutdown uses one hook for both simple and cancellation-aware runtimes"
)]
async fn __terrane_wait_projected_cleanups() {}
#[allow(
    dead_code,
    reason = "async entry support is emitted for libraries without an entrypoint"
)]
async fn __terrane_async_entry<F: Future>(future: F) -> F::Output {
    future.await
}
#[allow(
    dead_code,
    reason = "shared async support also serves packages without awaited destructors"
)]
const TERRANE_RUNTIME_CLOSING: usize = 1 << usize::BITS - 1;
#[allow(
    dead_code,
    reason = "libraries can use async support without owning an executor"
)]
struct TerraneRuntimeLiveness {
    active: std::sync::atomic::AtomicUsize,
    drain: std::sync::Mutex<()>,
    changed: std::sync::Condvar,
}
thread_local! {
    static TERRANE_RUNTIME_LIVE : std::cell::RefCell < Option < (tokio::runtime::Id,
    std::sync::Arc < TerraneRuntimeLiveness >) >> = const { std::cell::RefCell::new(None)
    };
}
#[allow(
    dead_code,
    reason = "libraries can use awaited destruction without owning an executor"
)]
struct TerraneRuntimeLivenessGuard {
    live: std::sync::Arc<TerraneRuntimeLiveness>,
    previous: Option<(tokio::runtime::Id, std::sync::Arc<TerraneRuntimeLiveness>)>,
}
impl Drop for TerraneRuntimeLivenessGuard {
    fn drop(&mut self) {
        if self
            .live
            .active
            .fetch_or(TERRANE_RUNTIME_CLOSING, std::sync::atomic::Ordering::AcqRel) != 0
        {
            let drained = self
                .live
                .drain
                .lock()
                .expect("destructor drain lock poisoned");
            let _drained = self
                .live
                .changed
                .wait_while(
                    drained,
                    |()| {
                        self.live.active.load(std::sync::atomic::Ordering::Acquire)
                            != TERRANE_RUNTIME_CLOSING
                    },
                )
                .expect("destructor drain lock poisoned");
        }
        TERRANE_RUNTIME_LIVE.with(|live| *live.borrow_mut() = self.previous.take());
    }
}
#[allow(
    dead_code,
    reason = "libraries can use awaited destruction without owning an executor"
)]
fn __terrane_runtime_liveness_enter(
    runtime: &tokio::runtime::Runtime,
    live: std::sync::Arc<TerraneRuntimeLiveness>,
) -> TerraneRuntimeLivenessGuard {
    let previous = TERRANE_RUNTIME_LIVE
        .with(|current| {
            current.borrow_mut().replace((runtime.handle().id(), live.clone()))
        });
    TerraneRuntimeLivenessGuard {
        live,
        previous,
    }
}
#[allow(
    dead_code,
    reason = "shared async support also serves packages without awaited destructors"
)]
struct TerraneDestructorPermit(std::sync::Arc<TerraneRuntimeLiveness>);
impl Drop for TerraneDestructorPermit {
    fn drop(&mut self) {
        if self.0.active.fetch_sub(1, std::sync::atomic::Ordering::AcqRel)
            == TERRANE_RUNTIME_CLOSING + 1
        {
            let _drained = self.0.drain.lock().expect("destructor drain lock poisoned");
            self.0.changed.notify_one();
        }
    }
}
fn __terrane_await_destructor<F>(future: F)
where
    F: Future<Output = ()> + Send,
{
    let permit = tokio::runtime::Handle::try_current()
        .ok()
        .and_then(|handle| {
            if handle.runtime_flavor() != tokio::runtime::RuntimeFlavor::MultiThread {
                return None;
            }
            TERRANE_RUNTIME_LIVE
                .with(|current| {
                    let current = current.borrow();
                    let (id, live) = current.as_ref()?;
                    if *id != handle.id() {
                        return None;
                    }
                    live.active
                        .try_update(
                            std::sync::atomic::Ordering::AcqRel,
                            std::sync::atomic::Ordering::Acquire,
                            |active| {
                                (active < TERRANE_RUNTIME_CLOSING - 1).then(|| active + 1)
                            },
                        )
                        .ok()?;
                    Some((handle, TerraneDestructorPermit(live.clone())))
                })
        });
    if let Some((handle, _permit)) = permit {
        tokio::task::block_in_place(|| handle.block_on(future));
        return;
    }
    std::thread::scope(|scope| {
        scope
            .spawn(|| {
                tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .expect("Terrane destructor runtime must initialize")
                    .block_on(future);
            })
            .join()
            .expect("Terrane awaited destructor must not panic");
    });
}
fn __terrane_run<F: Future>(future: F) -> F::Output {
    let live = std::sync::Arc::new(TerraneRuntimeLiveness {
        active: std::sync::atomic::AtomicUsize::new(0),
        drain: std::sync::Mutex::new(()),
        changed: std::sync::Condvar::new(),
    });
    let worker_live = live.clone();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .on_thread_start(move || {
            TERRANE_RUNTIME_LIVE
                .with(|current| {
                    *current.borrow_mut() = Some((
                        tokio::runtime::Handle::current().id(),
                        worker_live.clone(),
                    ));
                });
        })
        .enable_all()
        .build()
        .expect("Terrane async runtime must initialize");
    let _liveness = __terrane_runtime_liveness_enter(&runtime, live);
    let future = Box::pin(future);
    runtime
        .block_on(async move {
            let output = __terrane_async_entry(future).await;
            __terrane_wait_projected_cleanups().await;
            output
        })
}
