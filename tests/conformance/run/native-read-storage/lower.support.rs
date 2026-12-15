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
    Custom(DescriptorId),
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
            Self::Custom(descriptor) => {
                __terrane_error_registry::DESCRIPTORS[usize::from(descriptor.0)]
            }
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
            Self::Custom(_) => "source error",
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
    fn custom_raised(
        descriptor: DescriptorId,
        message: impl Into<String>,
        origin: TerraneSite,
    ) -> Self {
        Self::raised_with_message(TerraneErrorKind::Custom(descriptor), message, origin)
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
#[allow(dead_code, reason = "a projected dependency may expose no Result members")]
const TERRANE_DEPENDENCY_ERROR: DescriptorId = DescriptorId(0);
#[allow(dead_code, reason = "panic catching may be disabled or not crossed")]
const TERRANE_DEPENDENCY_PANIC: DescriptorId = DescriptorId(1);
#[allow(
    dead_code,
    reason = "projected type methods may be imported without being crossed"
)]
fn __terrane_dependency_panic(
    payload: std::boxed::Box<dyn std::any::Any + Send>,
    crate_name: &'static str,
    member: &'static str,
) -> TerraneForeignError {
    let detail = payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("non-string panic payload");
    TerraneForeignError(
        TerraneError::custom_raised(
            TERRANE_DEPENDENCY_PANIC,
            format!(
                "Rust dependency `{crate_name}` member `{member}` panicked: {detail}"
            ),
            TERRANE_NO_SITE,
        ),
    )
}
mod __terrane_error_registry {
    #[allow(dead_code, reason = "custom descriptors are absent from some programs")]
    pub static DESCRIPTORS: [&str; 2] = [
        "/core/errors::dependency-error",
        "/core/errors::dependency-panic",
    ];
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
    pub static FILES: [&str; 1] = ["src/main.trn"];
    pub static FUNCTIONS: [&str; 6] = [
        "/app::joined-read",
        "/app::read-holder",
        "/app::forward-write",
        "/app::replace-during-call",
        "/app::main",
        "/app::traced-record",
    ];
    pub static SITES: [Site; 172] = [
        /* terrane-site-row: site 0: /app::joined-read (src/main.trn:19:28-19:46) */
        { Site { function: 0, file: 0, line: 19, column: 28, end_line: 19, end_column: 46 } },
        /* terrane-site-row: site 1: /app::joined-read (src/main.trn:19:17-19:54) */
        { Site { function: 0, file: 0, line: 19, column: 17, end_line: 19, end_column: 54 } },
        /* terrane-site-row: site 2: /app::read-holder (src/main.trn:26:13-26:44) */
        { Site { function: 1, file: 0, line: 26, column: 13, end_line: 26, end_column: 44 } },
        /* terrane-site-row: site 3: /app::read-holder (src/main.trn:27:13-27:46) */
        { Site { function: 1, file: 0, line: 27, column: 13, end_line: 27, end_column: 46 } },
        /* terrane-site-row: site 4: /app::read-holder (src/main.trn:28:13-28:45) */
        { Site { function: 1, file: 0, line: 28, column: 13, end_line: 28, end_column: 45 } },
        /* terrane-site-row: site 5: /app::forward-write (src/main.trn:38:5-38:38) */
        { Site { function: 2, file: 0, line: 38, column: 5, end_line: 38, end_column: 38 } },
        /* terrane-site-row: site 6: /app::replace-during-call (src/main.trn:41:5-41:23) */
        { Site { function: 3, file: 0, line: 41, column: 5, end_line: 41, end_column: 23 } },
        /* terrane-site-row: site 7: /app::main (src/main.trn:54:13-54:34) */
        { Site { function: 4, file: 0, line: 54, column: 13, end_line: 54, end_column: 34 } },
        /* terrane-site-row: site 8: /app::main (src/main.trn:55:13-55:36) */
        { Site { function: 4, file: 0, line: 55, column: 13, end_line: 55, end_column: 36 } },
        /* terrane-site-row: site 9: /app::main (src/main.trn:56:13-56:35) */
        { Site { function: 4, file: 0, line: 56, column: 13, end_line: 56, end_column: 35 } },
        /* terrane-site-row: site 10: /app::main (src/main.trn:58:13-58:44) */
        { Site { function: 4, file: 0, line: 58, column: 13, end_line: 58, end_column: 44 } },
        /* terrane-site-row: site 11: /app::main (src/main.trn:59:13-59:45) */
        { Site { function: 4, file: 0, line: 59, column: 13, end_line: 59, end_column: 45 } },
        /* terrane-site-row: site 12: /app::main (src/main.trn:62:24-62:33) */
        { Site { function: 4, file: 0, line: 62, column: 24, end_line: 62, end_column: 33 } },
        /* terrane-site-row: site 13: /app::main (src/main.trn:62:35-62:44) */
        { Site { function: 4, file: 0, line: 62, column: 35, end_line: 62, end_column: 44 } },
        /* terrane-site-row: site 14: /app::main (src/main.trn:62:13-62:44) */
        { Site { function: 4, file: 0, line: 62, column: 13, end_line: 62, end_column: 44 } },
        /* terrane-site-row: site 15: /app::main (src/main.trn:63:24-63:33) */
        { Site { function: 4, file: 0, line: 63, column: 24, end_line: 63, end_column: 33 } },
        /* terrane-site-row: site 16: /app::main (src/main.trn:63:35-63:44) */
        { Site { function: 4, file: 0, line: 63, column: 35, end_line: 63, end_column: 44 } },
        /* terrane-site-row: site 17: /app::main (src/main.trn:63:13-63:44) */
        { Site { function: 4, file: 0, line: 63, column: 13, end_line: 63, end_column: 44 } },
        /* terrane-site-row: site 18: /app::main (src/main.trn:65:24-65:33) */
        { Site { function: 4, file: 0, line: 65, column: 24, end_line: 65, end_column: 33 } },
        /* terrane-site-row: site 19: /app::main (src/main.trn:65:24-65:36) */
        { Site { function: 4, file: 0, line: 65, column: 24, end_line: 65, end_column: 36 } },
        /* terrane-site-row: site 20: /app::main (src/main.trn:65:38-65:47) */
        { Site { function: 4, file: 0, line: 65, column: 38, end_line: 65, end_column: 47 } },
        /* terrane-site-row: site 21: /app::main (src/main.trn:65:38-65:50) */
        { Site { function: 4, file: 0, line: 65, column: 38, end_line: 65, end_column: 50 } },
        /* terrane-site-row: site 22: /app::main (src/main.trn:65:13-65:50) */
        { Site { function: 4, file: 0, line: 65, column: 13, end_line: 65, end_column: 50 } },
        /* terrane-site-row: site 23: /app::main (src/main.trn:67:24-67:42) */
        { Site { function: 4, file: 0, line: 67, column: 24, end_line: 67, end_column: 42 } },
        /* terrane-site-row: site 24: /app::main (src/main.trn:67:24-67:50) */
        { Site { function: 4, file: 0, line: 67, column: 24, end_line: 67, end_column: 50 } },
        /* terrane-site-row: site 25: /app::main (src/main.trn:67:52-67:69) */
        { Site { function: 4, file: 0, line: 67, column: 52, end_line: 67, end_column: 69 } },
        /* terrane-site-row: site 26: /app::main (src/main.trn:67:52-67:78) */
        { Site { function: 4, file: 0, line: 67, column: 52, end_line: 67, end_column: 78 } },
        /* terrane-site-row: site 27: /app::main (src/main.trn:67:13-67:78) */
        { Site { function: 4, file: 0, line: 67, column: 13, end_line: 67, end_column: 78 } },
        /* terrane-site-row: site 28: /app::main (src/main.trn:68:13-68:42) */
        { Site { function: 4, file: 0, line: 68, column: 13, end_line: 68, end_column: 42 } },
        /* terrane-site-row: site 29: /app::main (src/main.trn:70:13-70:47) */
        { Site { function: 4, file: 0, line: 70, column: 13, end_line: 70, end_column: 47 } },
        /* terrane-site-row: site 30: /app::main (src/main.trn:71:5-71:31) */
        { Site { function: 4, file: 0, line: 71, column: 5, end_line: 71, end_column: 31 } },
        /* terrane-site-row: site 31: /app::main (src/main.trn:72:13-72:47) */
        { Site { function: 4, file: 0, line: 72, column: 13, end_line: 72, end_column: 47 } },
        /* terrane-site-row: site 32: /app::main (src/main.trn:73:19-73:20) */
        { Site { function: 4, file: 0, line: 73, column: 19, end_line: 73, end_column: 20 } },
        /* terrane-site-row: site 33: /app::main (src/main.trn:73:12-73:21) */
        { Site { function: 4, file: 0, line: 73, column: 12, end_line: 73, end_column: 21 } },
        /* terrane-site-row: site 34: /app::main (src/main.trn:74:24-74:25) */
        { Site { function: 4, file: 0, line: 74, column: 24, end_line: 74, end_column: 25 } },
        /* terrane-site-row: site 35: /app::main (src/main.trn:74:12-74:26) */
        { Site { function: 4, file: 0, line: 74, column: 12, end_line: 74, end_column: 26 } },
        /* terrane-site-row: site 36: /app::main (src/main.trn:77:39-77:40) */
        { Site { function: 4, file: 0, line: 77, column: 39, end_line: 77, end_column: 40 } },
        /* terrane-site-row: site 37: /app::main (src/main.trn:77:31-77:41) */
        { Site { function: 4, file: 0, line: 77, column: 31, end_line: 77, end_column: 41 } },
        /* terrane-site-row: site 38: /app::main (src/main.trn:79:18-79:19) */
        { Site { function: 4, file: 0, line: 79, column: 18, end_line: 79, end_column: 19 } },
        /* terrane-site-row: site 39: /app::main (src/main.trn:79:12-79:20) */
        { Site { function: 4, file: 0, line: 79, column: 12, end_line: 79, end_column: 20 } },
        /* terrane-site-row: site 40: /app::main (src/main.trn:79:35-79:36) */
        { Site { function: 4, file: 0, line: 79, column: 35, end_line: 79, end_column: 36 } },
        /* terrane-site-row: site 41: /app::main (src/main.trn:79:27-79:37) */
        { Site { function: 4, file: 0, line: 79, column: 27, end_line: 79, end_column: 37 } },
        /* terrane-site-row: site 42: /app::main (src/main.trn:80:13-80:37) */
        { Site { function: 4, file: 0, line: 80, column: 13, end_line: 80, end_column: 37 } },
        /* terrane-site-row: site 43: /app::main (src/main.trn:81:14-81:26) */
        { Site { function: 4, file: 0, line: 81, column: 14, end_line: 81, end_column: 26 } },
        /* terrane-site-row: site 44: /app::main (src/main.trn:82:13-82:48) */
        { Site { function: 4, file: 0, line: 82, column: 13, end_line: 82, end_column: 48 } },
        /* terrane-site-row: site 45: /app::main (src/main.trn:83:13-83:37) */
        { Site { function: 4, file: 0, line: 83, column: 13, end_line: 83, end_column: 37 } },
        /* terrane-site-row: site 46: /app::main (src/main.trn:84:13-84:50) */
        { Site { function: 4, file: 0, line: 84, column: 13, end_line: 84, end_column: 50 } },
        /* terrane-site-row: site 47: /app::main (src/main.trn:85:18-85:56) */
        { Site { function: 4, file: 0, line: 85, column: 18, end_line: 85, end_column: 56 } },
        /* terrane-site-row: site 48: /app::main (src/main.trn:87:5-87:19) */
        { Site { function: 4, file: 0, line: 87, column: 5, end_line: 87, end_column: 19 } },
        /* terrane-site-row: site 49: /app::main (src/main.trn:90:13-90:29) */
        { Site { function: 4, file: 0, line: 90, column: 13, end_line: 90, end_column: 29 } },
        /* terrane-site-row: site 50: /app::main (src/main.trn:94:13-94:44) */
        { Site { function: 4, file: 0, line: 94, column: 13, end_line: 94, end_column: 44 } },
        /* terrane-site-row: site 51: /app::main (src/main.trn:95:5-95:26) */
        { Site { function: 4, file: 0, line: 95, column: 5, end_line: 95, end_column: 26 } },
        /* terrane-site-row: site 52: /app::main (src/main.trn:98:14-98:23) */
        { Site { function: 4, file: 0, line: 98, column: 14, end_line: 98, end_column: 23 } },
        /* terrane-site-row: site 53: /app::main (src/main.trn:101:13-101:48) */
        { Site { function: 4, file: 0, line: 101, column: 13, end_line: 101, end_column: 48 } },
        /* terrane-site-row: site 54: /app::main (src/main.trn:102:13-102:49) */
        { Site { function: 4, file: 0, line: 102, column: 13, end_line: 102, end_column: 49 } },
        /* terrane-site-row: site 55: /app::main (src/main.trn:103:15-103:44) */
        { Site { function: 4, file: 0, line: 103, column: 15, end_line: 103, end_column: 44 } },
        /* terrane-site-row: site 56: /app::main (src/main.trn:105:18-105:25) */
        { Site { function: 4, file: 0, line: 105, column: 18, end_line: 105, end_column: 25 } },
        /* terrane-site-row: site 57: /app::main (src/main.trn:107:20-107:36) */
        { Site { function: 4, file: 0, line: 107, column: 20, end_line: 107, end_column: 36 } },
        /* terrane-site-row: site 58: /app::main (src/main.trn:116:38-116:55) */
        { Site { function: 4, file: 0, line: 116, column: 38, end_line: 116, end_column: 55 } },
        /* terrane-site-row: site 59: /app::main (src/main.trn:116:13-116:56) */
        { Site { function: 4, file: 0, line: 116, column: 13, end_line: 116, end_column: 56 } },
        /* terrane-site-row: site 60: /app::main (src/main.trn:118:36-118:53) */
        { Site { function: 4, file: 0, line: 118, column: 36, end_line: 118, end_column: 53 } },
        /* terrane-site-row: site 61: /app::main (src/main.trn:120:13-120:54) */
        { Site { function: 4, file: 0, line: 120, column: 13, end_line: 120, end_column: 54 } },
        /* terrane-site-row: site 62: /app::main (src/main.trn:123:19-123:32) */
        { Site { function: 4, file: 0, line: 123, column: 19, end_line: 123, end_column: 32 } },
        /* terrane-site-row: site 63: /app::main (src/main.trn:128:21-128:45) */
        { Site { function: 4, file: 0, line: 128, column: 21, end_line: 128, end_column: 45 } },
        /* terrane-site-row: site 64: /app::main (src/main.trn:130:18-130:31) */
        { Site { function: 4, file: 0, line: 130, column: 18, end_line: 130, end_column: 31 } },
        /* terrane-site-row: site 65: /app::main (src/main.trn:132:15-132:39) */
        { Site { function: 4, file: 0, line: 132, column: 15, end_line: 132, end_column: 39 } },
        /* terrane-site-row: site 66: /app::main (src/main.trn:133:20-133:53) */
        { Site { function: 4, file: 0, line: 133, column: 20, end_line: 133, end_column: 53 } },
        /* terrane-site-row: site 67: /app::main (src/main.trn:134:5-134:38) */
        { Site { function: 4, file: 0, line: 134, column: 5, end_line: 134, end_column: 38 } },
        /* terrane-site-row: site 68: /app::main (src/main.trn:135:22-135:34) */
        { Site { function: 4, file: 0, line: 135, column: 22, end_line: 135, end_column: 34 } },
        /* terrane-site-row: site 69: /app::main (src/main.trn:138:19-138:20) */
        { Site { function: 4, file: 0, line: 138, column: 19, end_line: 138, end_column: 20 } },
        /* terrane-site-row: site 70: /app::main (src/main.trn:138:12-138:21) */
        { Site { function: 4, file: 0, line: 138, column: 12, end_line: 138, end_column: 21 } },
        /* terrane-site-row: site 71: /app::main (src/main.trn:140:18-140:55) */
        { Site { function: 4, file: 0, line: 140, column: 18, end_line: 140, end_column: 55 } },
        /* terrane-site-row: site 72: /app::main (src/main.trn:144:18-144:54) */
        { Site { function: 4, file: 0, line: 144, column: 18, end_line: 144, end_column: 54 } },
        /* terrane-site-row: site 73: /app::main (src/main.trn:146:24-146:46) */
        { Site { function: 4, file: 0, line: 146, column: 24, end_line: 146, end_column: 46 } },
        /* terrane-site-row: site 74: /app::main (src/main.trn:146:13-146:54) */
        { Site { function: 4, file: 0, line: 146, column: 13, end_line: 146, end_column: 54 } },
        /* terrane-site-row: site 75: /app::main (src/main.trn:148:24-148:45) */
        { Site { function: 4, file: 0, line: 148, column: 24, end_line: 148, end_column: 45 } },
        /* terrane-site-row: site 76: /app::main (src/main.trn:148:47-148:61) */
        { Site { function: 4, file: 0, line: 148, column: 47, end_line: 148, end_column: 61 } },
        /* terrane-site-row: site 77: /app::main (src/main.trn:148:13-148:61) */
        { Site { function: 4, file: 0, line: 148, column: 13, end_line: 148, end_column: 61 } },
        /* terrane-site-row: site 78: /app::main (src/main.trn:149:24-149:49) */
        { Site { function: 4, file: 0, line: 149, column: 24, end_line: 149, end_column: 49 } },
        /* terrane-site-row: site 79: /app::main (src/main.trn:149:51-149:73) */
        { Site { function: 4, file: 0, line: 149, column: 51, end_line: 149, end_column: 73 } },
        /* terrane-site-row: site 80: /app::main (src/main.trn:149:13-149:73) */
        { Site { function: 4, file: 0, line: 149, column: 13, end_line: 149, end_column: 73 } },
        /* terrane-site-row: site 81: /app::main (src/main.trn:150:24-150:39) */
        { Site { function: 4, file: 0, line: 150, column: 24, end_line: 150, end_column: 39 } },
        /* terrane-site-row: site 82: /app::main (src/main.trn:150:41-150:56) */
        { Site { function: 4, file: 0, line: 150, column: 41, end_line: 150, end_column: 56 } },
        /* terrane-site-row: site 83: /app::main (src/main.trn:150:58-150:72) */
        { Site { function: 4, file: 0, line: 150, column: 58, end_line: 150, end_column: 72 } },
        /* terrane-site-row: site 84: /app::main (src/main.trn:150:74-150:88) */
        { Site { function: 4, file: 0, line: 150, column: 74, end_line: 150, end_column: 88 } },
        /* terrane-site-row: site 85: /app::main (src/main.trn:150:13-150:88) */
        { Site { function: 4, file: 0, line: 150, column: 13, end_line: 150, end_column: 88 } },
        /* terrane-site-row: site 86: /app::main (src/main.trn:151:24-151:39) */
        { Site { function: 4, file: 0, line: 151, column: 24, end_line: 151, end_column: 39 } },
        /* terrane-site-row: site 87: /app::main (src/main.trn:151:41-151:57) */
        { Site { function: 4, file: 0, line: 151, column: 41, end_line: 151, end_column: 57 } },
        /* terrane-site-row: site 88: /app::main (src/main.trn:151:13-151:57) */
        { Site { function: 4, file: 0, line: 151, column: 13, end_line: 151, end_column: 57 } },
        /* terrane-site-row: site 89: /app::main (src/main.trn:155:13-155:48) */
        { Site { function: 4, file: 0, line: 155, column: 13, end_line: 155, end_column: 48 } },
        /* terrane-site-row: site 90: /app::main (src/main.trn:156:5-156:39) */
        { Site { function: 4, file: 0, line: 156, column: 5, end_line: 156, end_column: 39 } },
        /* terrane-site-row: site 91: /app::main (src/main.trn:157:13-157:48) */
        { Site { function: 4, file: 0, line: 157, column: 13, end_line: 157, end_column: 48 } },
        /* terrane-site-row: site 92: /app::main (src/main.trn:158:5-158:54) */
        { Site { function: 4, file: 0, line: 158, column: 5, end_line: 158, end_column: 54 } },
        /* terrane-site-row: site 93: /app::main (src/main.trn:159:13-159:48) */
        { Site { function: 4, file: 0, line: 159, column: 13, end_line: 159, end_column: 48 } },
        /* terrane-site-row: site 94: /app::main (src/main.trn:160:21-160:22) */
        { Site { function: 4, file: 0, line: 160, column: 21, end_line: 160, end_column: 22 } },
        /* terrane-site-row: site 95: /app::main (src/main.trn:160:12-160:23) */
        { Site { function: 4, file: 0, line: 160, column: 12, end_line: 160, end_column: 23 } },
        /* terrane-site-row: site 96: /app::main (src/main.trn:160:43-160:44) */
        { Site { function: 4, file: 0, line: 160, column: 43, end_line: 160, end_column: 44 } },
        /* terrane-site-row: site 97: /app::main (src/main.trn:160:30-160:45) */
        { Site { function: 4, file: 0, line: 160, column: 30, end_line: 160, end_column: 45 } },
        /* terrane-site-row: site 98: /app::main (src/main.trn:161:22-161:52) */
        { Site { function: 4, file: 0, line: 161, column: 22, end_line: 161, end_column: 52 } },
        /* terrane-site-row: site 99: /app::main (src/main.trn:162:5-162:28) */
        { Site { function: 4, file: 0, line: 162, column: 5, end_line: 162, end_column: 28 } },
        /* terrane-site-row: site 100: /app::main (src/main.trn:163:13-163:43) */
        { Site { function: 4, file: 0, line: 163, column: 13, end_line: 163, end_column: 43 } },
        /* terrane-site-row: site 101: /app::main (src/main.trn:164:25-164:26) */
        { Site { function: 4, file: 0, line: 164, column: 25, end_line: 164, end_column: 26 } },
        /* terrane-site-row: site 102: /app::main (src/main.trn:164:12-164:27) */
        { Site { function: 4, file: 0, line: 164, column: 12, end_line: 164, end_column: 27 } },
        /* terrane-site-row: site 103: /app::main (src/main.trn:164:47-164:48) */
        { Site { function: 4, file: 0, line: 164, column: 47, end_line: 164, end_column: 48 } },
        /* terrane-site-row: site 104: /app::main (src/main.trn:164:34-164:49) */
        { Site { function: 4, file: 0, line: 164, column: 34, end_line: 164, end_column: 49 } },
        /* terrane-site-row: site 105: /app::main (src/main.trn:166:25-166:26) */
        { Site { function: 4, file: 0, line: 166, column: 25, end_line: 166, end_column: 26 } },
        /* terrane-site-row: site 106: /app::main (src/main.trn:166:12-166:27) */
        { Site { function: 4, file: 0, line: 166, column: 12, end_line: 166, end_column: 27 } },
        /* terrane-site-row: site 107: /app::main (src/main.trn:167:5-167:35) */
        { Site { function: 4, file: 0, line: 167, column: 5, end_line: 167, end_column: 35 } },
        /* terrane-site-row: site 108: /app::main (src/main.trn:168:25-168:26) */
        { Site { function: 4, file: 0, line: 168, column: 25, end_line: 168, end_column: 26 } },
        /* terrane-site-row: site 109: /app::main (src/main.trn:168:12-168:27) */
        { Site { function: 4, file: 0, line: 168, column: 12, end_line: 168, end_column: 27 } },
        /* terrane-site-row: site 110: /app::main (src/main.trn:169:18-169:31) */
        { Site { function: 4, file: 0, line: 169, column: 18, end_line: 169, end_column: 31 } },
        /* terrane-site-row: site 111: /app::main (src/main.trn:171:25-171:26) */
        { Site { function: 4, file: 0, line: 171, column: 25, end_line: 171, end_column: 26 } },
        /* terrane-site-row: site 112: /app::main (src/main.trn:171:12-171:27) */
        { Site { function: 4, file: 0, line: 171, column: 12, end_line: 171, end_column: 27 } },
        /* terrane-site-row: site 113: /app::main (src/main.trn:173:25-173:26) */
        { Site { function: 4, file: 0, line: 173, column: 25, end_line: 173, end_column: 26 } },
        /* terrane-site-row: site 114: /app::main (src/main.trn:173:12-173:27) */
        { Site { function: 4, file: 0, line: 173, column: 12, end_line: 173, end_column: 27 } },
        /* terrane-site-row: site 115: /app::main (src/main.trn:176:25-176:26) */
        { Site { function: 4, file: 0, line: 176, column: 25, end_line: 176, end_column: 26 } },
        /* terrane-site-row: site 116: /app::main (src/main.trn:176:12-176:27) */
        { Site { function: 4, file: 0, line: 176, column: 12, end_line: 176, end_column: 27 } },
        /* terrane-site-row: site 117: /app::main (src/main.trn:177:11-177:55) */
        { Site { function: 4, file: 0, line: 177, column: 11, end_line: 177, end_column: 55 } },
        /* terrane-site-row: site 118: /app::main (src/main.trn:178:25-178:26) */
        { Site { function: 4, file: 0, line: 178, column: 25, end_line: 178, end_column: 26 } },
        /* terrane-site-row: site 119: /app::main (src/main.trn:178:12-178:27) */
        { Site { function: 4, file: 0, line: 178, column: 12, end_line: 178, end_column: 27 } },
        /* terrane-site-row: site 120: /app::main (src/main.trn:181:9-181:37) */
        { Site { function: 4, file: 0, line: 181, column: 9, end_line: 181, end_column: 37 } },
        /* terrane-site-row: site 121: /app::main (src/main.trn:183:49-183:50) */
        { Site { function: 4, file: 0, line: 183, column: 49, end_line: 183, end_column: 50 } },
        /* terrane-site-row: site 122: /app::main (src/main.trn:183:36-183:51) */
        { Site { function: 4, file: 0, line: 183, column: 36, end_line: 183, end_column: 51 } },
        /* terrane-site-row: site 123: /app::main (src/main.trn:184:13-184:34) */
        { Site { function: 4, file: 0, line: 184, column: 13, end_line: 184, end_column: 34 } },
        /* terrane-site-row: site 124: /app::main (src/main.trn:184:40-184:66) */
        { Site { function: 4, file: 0, line: 184, column: 40, end_line: 184, end_column: 66 } },
        /* terrane-site-row: site 125: /app::main (src/main.trn:186:21-186:44) */
        { Site { function: 4, file: 0, line: 186, column: 21, end_line: 186, end_column: 44 } },
        /* terrane-site-row: site 126: /app::main (src/main.trn:187:13-187:31) */
        { Site { function: 4, file: 0, line: 187, column: 13, end_line: 187, end_column: 31 } },
        /* terrane-site-row: site 127: /app::main (src/main.trn:188:5-188:48) */
        { Site { function: 4, file: 0, line: 188, column: 5, end_line: 188, end_column: 48 } },
        /* terrane-site-row: site 128: /app::main (src/main.trn:189:25-189:26) */
        { Site { function: 4, file: 0, line: 189, column: 25, end_line: 189, end_column: 26 } },
        /* terrane-site-row: site 129: /app::main (src/main.trn:189:12-189:27) */
        { Site { function: 4, file: 0, line: 189, column: 12, end_line: 189, end_column: 27 } },
        /* terrane-site-row: site 130: /app::main (src/main.trn:190:20-190:29) */
        { Site { function: 4, file: 0, line: 190, column: 20, end_line: 190, end_column: 29 } },
        /* terrane-site-row: site 131: /app::main (src/main.trn:190:5-190:45) */
        { Site { function: 4, file: 0, line: 190, column: 5, end_line: 190, end_column: 45 } },
        /* terrane-site-row: site 132: /app::main (src/main.trn:191:12-191:21) */
        { Site { function: 4, file: 0, line: 191, column: 12, end_line: 191, end_column: 21 } },
        /* terrane-site-row: site 133: /app::main (src/main.trn:191:22-191:23) */
        { Site { function: 4, file: 0, line: 191, column: 22, end_line: 191, end_column: 23 } },
        /* terrane-site-row: site 134: /app::main (src/main.trn:191:12-191:24) */
        { Site { function: 4, file: 0, line: 191, column: 12, end_line: 191, end_column: 24 } },
        /* terrane-site-row: site 135: /app::main (src/main.trn:192:5-192:22) */
        { Site { function: 4, file: 0, line: 192, column: 5, end_line: 192, end_column: 22 } },
        /* terrane-site-row: site 136: /app::main (src/main.trn:194:13-194:29) */
        { Site { function: 4, file: 0, line: 194, column: 13, end_line: 194, end_column: 29 } },
        /* terrane-site-row: site 137: /app::main (src/main.trn:195:13-195:97) */
        { Site { function: 4, file: 0, line: 195, column: 13, end_line: 195, end_column: 97 } },
        /* terrane-site-row: site 138: /app::main (src/main.trn:197:13-197:80) */
        { Site { function: 4, file: 0, line: 197, column: 13, end_line: 197, end_column: 80 } },
        /* terrane-site-row: site 139: /app::main (src/main.trn:200:57-200:61) */
        { Site { function: 4, file: 0, line: 200, column: 57, end_line: 200, end_column: 61 } },
        /* terrane-site-row: site 140: /app::main (src/main.trn:200:17-200:79) */
        { Site { function: 4, file: 0, line: 200, column: 17, end_line: 200, end_column: 79 } },
        /* terrane-site-row: site 141: /app::main (src/main.trn:203:14-203:22) */
        { Site { function: 4, file: 0, line: 203, column: 14, end_line: 203, end_column: 22 } },
        /* terrane-site-row: site 142: /app::main (src/main.trn:204:13-204:34) */
        { Site { function: 4, file: 0, line: 204, column: 13, end_line: 204, end_column: 34 } },
        /* terrane-site-row: site 143: /app::main (src/main.trn:205:18-205:43) */
        { Site { function: 4, file: 0, line: 205, column: 18, end_line: 205, end_column: 43 } },
        /* terrane-site-row: site 144: /app::main (src/main.trn:206:18-206:61) */
        { Site { function: 4, file: 0, line: 206, column: 18, end_line: 206, end_column: 61 } },
        /* terrane-site-row: site 145: /app::main (src/main.trn:207:5-207:23) */
        { Site { function: 4, file: 0, line: 207, column: 5, end_line: 207, end_column: 23 } },
        /* terrane-site-row: site 146: /app::main (src/main.trn:208:13-208:33) */
        { Site { function: 4, file: 0, line: 208, column: 13, end_line: 208, end_column: 33 } },
        /* terrane-site-row: site 147: /app::main (src/main.trn:209:23-209:31) */
        { Site { function: 4, file: 0, line: 209, column: 23, end_line: 209, end_column: 31 } },
        /* terrane-site-row: site 148: /app::main (src/main.trn:210:23-210:57) */
        { Site { function: 4, file: 0, line: 210, column: 23, end_line: 210, end_column: 57 } },
        /* terrane-site-row: site 149: /app::main (src/main.trn:211:18-211:33) */
        { Site { function: 4, file: 0, line: 211, column: 18, end_line: 211, end_column: 33 } },
        /* terrane-site-row: site 150: /app::main (src/main.trn:212:23-212:31) */
        { Site { function: 4, file: 0, line: 212, column: 23, end_line: 212, end_column: 31 } },
        /* terrane-site-row: site 151: /app::main (src/main.trn:213:21-213:29) */
        { Site { function: 4, file: 0, line: 213, column: 21, end_line: 213, end_column: 29 } },
        /* terrane-site-row: site 152: /app::main (src/main.trn:216:33-216:67) */
        { Site { function: 4, file: 0, line: 216, column: 33, end_line: 216, end_column: 67 } },
        /* terrane-site-row: site 153: /app::main (src/main.trn:218:51-218:83) */
        { Site { function: 4, file: 0, line: 218, column: 51, end_line: 218, end_column: 83 } },
        /* terrane-site-row: site 154: /app::main (src/main.trn:216:31-216:69) */
        { Site { function: 4, file: 0, line: 216, column: 31, end_line: 216, end_column: 69 } },
        /* terrane-site-row: site 155: /app::main (src/main.trn:219:19-219:58) */
        { Site { function: 4, file: 0, line: 219, column: 19, end_line: 219, end_column: 58 } },
        /* terrane-site-row: site 156: /app::main (src/main.trn:220:27-220:28) */
        { Site { function: 4, file: 0, line: 220, column: 27, end_line: 220, end_column: 28 } },
        /* terrane-site-row: site 157: /app::main (src/main.trn:220:20-220:29) */
        { Site { function: 4, file: 0, line: 220, column: 20, end_line: 220, end_column: 29 } },
        /* terrane-site-row: site 158: /app::main (src/main.trn:221:13-221:40) */
        { Site { function: 4, file: 0, line: 221, column: 13, end_line: 221, end_column: 40 } },
        /* terrane-site-row: site 159: /app::main (src/main.trn:222:13-222:50) */
        { Site { function: 4, file: 0, line: 222, column: 13, end_line: 222, end_column: 50 } },
        /* terrane-site-row: site 160: /app::main (src/main.trn:223:81-223:82) */
        { Site { function: 4, file: 0, line: 223, column: 81, end_line: 223, end_column: 82 } },
        /* terrane-site-row: site 161: /app::main (src/main.trn:223:13-223:109) */
        { Site { function: 4, file: 0, line: 223, column: 13, end_line: 223, end_column: 109 } },
        /* terrane-site-row: site 162: /app::main (src/main.trn:225:85-225:89) */
        { Site { function: 4, file: 0, line: 225, column: 85, end_line: 225, end_column: 89 } },
        /* terrane-site-row: site 163: /app::main (src/main.trn:225:17-225:123) */
        { Site { function: 4, file: 0, line: 225, column: 17, end_line: 225, end_column: 123 } },
        /* terrane-site-row: site 164: /app::main (src/main.trn:228:37-228:49) */
        { Site { function: 4, file: 0, line: 228, column: 37, end_line: 228, end_column: 49 } },
        /* terrane-site-row: site 165: /app::main (src/main.trn:230:25-230:26) */
        { Site { function: 4, file: 0, line: 230, column: 25, end_line: 230, end_column: 26 } },
        /* terrane-site-row: site 166: /app::main (src/main.trn:230:17-230:27) */
        { Site { function: 4, file: 0, line: 230, column: 17, end_line: 230, end_column: 27 } },
        /* terrane-site-row: site 167: /app::main (src/main.trn:230:17-230:48) */
        { Site { function: 4, file: 0, line: 230, column: 17, end_line: 230, end_column: 48 } },
        /* terrane-site-row: site 168: /app::main (src/main.trn:233:27-233:39) */
        { Site { function: 4, file: 0, line: 233, column: 27, end_line: 233, end_column: 39 } },
        /* terrane-site-row: site 169: /app::main (src/main.trn:235:28-235:58) */
        { Site { function: 4, file: 0, line: 235, column: 28, end_line: 235, end_column: 58 } },
        /* terrane-site-row: site 170: /app::main (src/main.trn:235:13-235:59) */
        { Site { function: 4, file: 0, line: 235, column: 13, end_line: 235, end_column: 59 } },
        /* terrane-site-row: site 171: /app::traced-record (src/main.trn:239:12-239:24) */
        { Site { function: 5, file: 0, line: 239, column: 12, end_line: 239, end_column: 24 } },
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
    async fn yield_once() {
        let mut yielded = false;
        std::future::poll_fn(|cx| {
                if yielded {
                    std::task::Poll::Ready(())
                } else {
                    yielded = true;
                    cx.waker().wake_by_ref();
                    std::task::Poll::Pending
                }
            })
            .await;
    }
    yield_once().await;
    let output = future.await;
    yield_once().await;
    output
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
async fn __terrane_select_operation<F: Future>(
    draining: &std::sync::atomic::AtomicBool,
    future: F,
) -> Option<F::Output> {
    let mut future = std::pin::pin!(future);
    std::future::poll_fn(|cx| {
            if draining.load(std::sync::atomic::Ordering::Relaxed) {
                return std::task::Poll::Ready(None);
            }
            future.as_mut().poll(cx).map(Some)
        })
        .await
}
fn __terrane_block_on<F: Future>(future: F) -> F::Output {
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
    runtime.block_on(future)
}
fn __terrane_run<F: Future>(future: F) -> F::Output {
    let future = Box::pin(future);
    __terrane_block_on(future)
}
fn __terrane_dependency_unwind<T>(call: impl FnOnce() -> T) -> std::thread::Result<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(call))
}
fn __terrane_dependency_await_unwind<O, F>(
    owner: std::thread::Result<O>,
    pin: impl FnOnce(O::IntoFuture) -> F,
) -> impl Future<Output = std::thread::Result<O::Output>>
where
    O: std::future::IntoFuture,
    F: Future<Output = O::Output>,
{
    let future = owner
        .and_then(|owner| __terrane_dependency_unwind(|| owner.into_future()))
        .map(pin);
    async move {
        let mut future = std::pin::pin!(future ?);
        std::future::poll_fn(move |cx| {
                __terrane_dependency_unwind(|| future.as_mut().poll(cx))?.map(Ok)
            })
            .await
    }
}
// Source: <terrane>/projected/deps/witness.trn
// Namespace: deps/witness
pub trait InspectProtocol: Send + Sync {
    fn clone_box(&self) -> Box<dyn InspectProtocol>;
    fn separate_box(&self) -> Box<dyn InspectProtocol>;
    fn inspect_strings(
        &self,
        left: &std::vec::Vec<String>,
        right: &std::vec::Vec<String>,
    ) -> bool;
    fn inspect_text(&self, left: &str, right: &str) -> bool;
    fn marker(&self) -> bool;
    fn replace(&self, items: &mut std::vec::Vec<String>, text: String);
}
impl Clone for Box<dyn InspectProtocol> {
    fn clone(&self) -> Self {
        InspectProtocol::clone_box(&**self)
    }
}
pub struct Inspect(Box<dyn InspectProtocol>);
impl Clone for Inspect {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl Inspect {
    pub fn inspect_strings(
        &self,
        left: &std::vec::Vec<String>,
        right: &std::vec::Vec<String>,
    ) -> bool {
        self.0.inspect_strings(left, right)
    }
    pub fn inspect_text(&self, left: &str, right: &str) -> bool {
        self.0.inspect_text(left, right)
    }
    pub fn marker(&self) -> bool {
        self.0.marker()
    }
    pub fn replace(&self, items: &mut std::vec::Vec<String>, text: String) {
        self.0.replace(items, text)
    }
}
impl witness::Inspect for Inspect {
    fn marker(&self) -> bool {
        <Inspect>::marker(&*self)
    }
}
pub use witness::ReadObservation;
pub use witness::Record;
pub use witness::Ticket;
pub fn terrane_static_trn_5265636f7264_inspect(
    text: &str,
    other: &str,
) -> Result<bool, crate::TerraneForeignError> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::Record::inspect(text, other)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "native-read-witness",
                    "witness::Record",
                ),
            )
        }
    }
}
pub fn terrane_static_trn_5265636f7264_new() -> Result<
    Record,
    crate::TerraneForeignError,
> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::Record::new()),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "native-read-witness",
                    "witness::Record",
                ),
            )
        }
    }
}
pub fn add_ticket(
    items: &mut std::vec::Vec<witness::Ticket>,
) -> Result<(), crate::TerraneForeignError> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::add_ticket(items)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "native-read-witness",
                    "witness::add_ticket",
                ),
            )
        }
    }
}
pub fn append_byte(items: &mut Vec<u8>) -> Result<(), crate::TerraneForeignError> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::append_byte(items)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "native-read-witness",
                    "witness::append_byte",
                ),
            )
        }
    }
}
pub fn append_failure(
    items: &mut std::vec::Vec<String>,
) -> Result<(), crate::TerraneForeignError> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::append_failure(items)),
    ) {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(error)) => {
            Err(
                crate::TerraneForeignError(
                    crate::TerraneError::custom_raised(
                        crate::TERRANE_DEPENDENCY_ERROR,
                        format!(
                            "Rust dependency `{}` member `{}` failed: {error}",
                            "native-read-witness", "witness::append_failure"
                        ),
                        crate::TERRANE_NO_SITE,
                    ),
                ),
            )
        }
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "native-read-witness",
                    "witness::append_failure",
                ),
            )
        }
    }
}
pub async fn check_after_yield(
    items: &std::vec::Vec<witness::Ticket>,
) -> Result<bool, crate::TerraneForeignError> {
    match crate::__terrane_dependency_await_unwind(
            crate::__terrane_dependency_unwind(|| witness::check_after_yield(items)),
            std::convert::identity,
        )
        .await
    {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "native-read-witness",
                    "witness::check_after_yield",
                ),
            )
        }
    }
}
pub async fn check_both_after_yield(
    items: &std::vec::Vec<witness::Ticket>,
    text: &str,
) -> Result<bool, crate::TerraneForeignError> {
    match crate::__terrane_dependency_await_unwind(
            crate::__terrane_dependency_unwind(|| witness::check_both_after_yield(
                items,
                text,
            )),
            std::convert::identity,
        )
        .await
    {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "native-read-witness",
                    "witness::check_both_after_yield",
                ),
            )
        }
    }
}
pub fn check_tickets(
    items: &std::vec::Vec<witness::Ticket>,
) -> Result<bool, crate::TerraneForeignError> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::check_tickets(items)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "native-read-witness",
                    "witness::check_tickets",
                ),
            )
        }
    }
}
pub fn copy_first(
    source: &std::vec::Vec<String>,
    destination: &mut std::vec::Vec<String>,
) -> Result<(), crate::TerraneForeignError> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::copy_first(source, destination)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "native-read-witness",
                    "witness::copy_first",
                ),
            )
        }
    }
}
pub async fn echo_after_yield(text: &str) -> Result<String, crate::TerraneForeignError> {
    match crate::__terrane_dependency_await_unwind(
            crate::__terrane_dependency_unwind(|| witness::echo_after_yield(text)),
            std::convert::identity,
        )
        .await
    {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "native-read-witness",
                    "witness::echo_after_yield",
                ),
            )
        }
    }
}
pub fn join_four(
    first: &str,
    second: &str,
    third: &str,
    fourth: &str,
) -> Result<String, crate::TerraneForeignError> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::join_four(first, second, third, fourth)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "native-read-witness",
                    "witness::join_four",
                ),
            )
        }
    }
}
pub fn join_sequences(
    first: &std::vec::Vec<String>,
    second: terrane_collection_support::List<String>,
    third: &std::vec::Vec<String>,
) -> Result<String, crate::TerraneForeignError> {
    let second = second.into_vec();
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::join_sequences(first, second, third)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "native-read-witness",
                    "witness::join_sequences",
                ),
            )
        }
    }
}
pub fn join_text(left: &str, right: &str) -> Result<String, crate::TerraneForeignError> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::join_text(left, right)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "native-read-witness",
                    "witness::join_text",
                ),
            )
        }
    }
}
pub fn owned_text(text: String) -> Result<String, crate::TerraneForeignError> {
    let text = text;
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::owned_text(text)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "native-read-witness",
                    "witness::owned_text",
                ),
            )
        }
    }
}
pub async fn read_sequence_after_yield(
    items: &std::vec::Vec<String>,
) -> Result<ReadObservation, crate::TerraneForeignError> {
    match crate::__terrane_dependency_await_unwind(
            crate::__terrane_dependency_unwind(|| witness::read_sequence_after_yield(
                items,
            )),
            std::convert::identity,
        )
        .await
    {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "native-read-witness",
                    "witness::read_sequence_after_yield",
                ),
            )
        }
    }
}
pub async fn replace_after_yield(
    items: &mut std::vec::Vec<String>,
    text: String,
) -> Result<(), crate::TerraneForeignError> {
    let text = text;
    match crate::__terrane_dependency_await_unwind(
            crate::__terrane_dependency_unwind(|| witness::replace_after_yield(
                items,
                text,
            )),
            std::convert::identity,
        )
        .await
    {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "native-read-witness",
                    "witness::replace_after_yield",
                ),
            )
        }
    }
}
pub fn replace_first(
    items: &mut std::vec::Vec<String>,
    text: String,
) -> Result<(), crate::TerraneForeignError> {
    let text = text;
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::replace_first(items, text)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "native-read-witness",
                    "witness::replace_first",
                ),
            )
        }
    }
}
pub fn reset_byte(items: &mut Vec<u8>) -> Result<bool, crate::TerraneForeignError> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::reset_byte(items)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "native-read-witness",
                    "witness::reset_byte",
                ),
            )
        }
    }
}
pub async fn same_after_yield(
    left: &str,
    right: &str,
) -> Result<bool, crate::TerraneForeignError> {
    match crate::__terrane_dependency_await_unwind(
            crate::__terrane_dependency_unwind(|| witness::same_after_yield(
                left,
                right,
            )),
            std::convert::identity,
        )
        .await
    {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "native-read-witness",
                    "witness::same_after_yield",
                ),
            )
        }
    }
}
pub fn same_bytes(
    left: &Vec<u8>,
    right: &Vec<u8>,
) -> Result<bool, crate::TerraneForeignError> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::same_bytes(left, right)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "native-read-witness",
                    "witness::same_bytes",
                ),
            )
        }
    }
}
pub fn same_sequence(
    left: &std::vec::Vec<String>,
    right: &std::vec::Vec<String>,
) -> Result<bool, crate::TerraneForeignError> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::same_sequence(left, right)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "native-read-witness",
                    "witness::same_sequence",
                ),
            )
        }
    }
}
pub fn same_string(
    left: &String,
    right: &String,
) -> Result<bool, crate::TerraneForeignError> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::same_string(left, right)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "native-read-witness",
                    "witness::same_string",
                ),
            )
        }
    }
}
pub fn same_text(left: &str, right: &str) -> Result<bool, crate::TerraneForeignError> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::same_text(left, right)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "native-read-witness",
                    "witness::same_text",
                ),
            )
        }
    }
}
pub fn same_vector(
    left: &std::vec::Vec<String>,
    right: &std::vec::Vec<String>,
) -> Result<bool, crate::TerraneForeignError> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::same_vector(left, right)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "native-read-witness",
                    "witness::same_vector",
                ),
            )
        }
    }
}
pub fn sequence_address(
    items: &std::vec::Vec<String>,
) -> Result<terrane_int_support::Int, crate::TerraneForeignError> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::sequence_address(items)),
    ) {
        Ok(value) => Ok(terrane_int_support::Int::from_u128(value as u128)),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "native-read-witness",
                    "witness::sequence_address",
                ),
            )
        }
    }
}
pub fn swap_pair(
    items: &mut std::vec::Vec<String>,
) -> Result<(), crate::TerraneForeignError> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::swap_pair(items)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "native-read-witness",
                    "witness::swap_pair",
                ),
            )
        }
    }
}
pub fn take_text(record: &mut Record) -> Result<String, crate::TerraneForeignError> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::take_text(record)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "native-read-witness",
                    "witness::take_text",
                ),
            )
        }
    }
}
pub fn take_tickets(
    items: terrane_collection_support::List<Ticket>,
) -> Result<String, crate::TerraneForeignError> {
    let items = items.into_unique_vec();
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::take_tickets(items)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "native-read-witness",
                    "witness::take_tickets",
                ),
            )
        }
    }
}
pub fn take_vector(
    items: terrane_collection_support::List<String>,
) -> Result<terrane_int_support::Int, crate::TerraneForeignError> {
    let items = items.into_vec();
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::take_vector(items)),
    ) {
        Ok(value) => Ok(terrane_int_support::Int::from_u128(value as u128)),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "native-read-witness",
                    "witness::take_vector",
                ),
            )
        }
    }
}
pub fn tickets() -> Result<
    terrane_collection_support::List<Ticket>,
    crate::TerraneForeignError,
> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| witness::tickets())) {
        Ok(value) => Ok(terrane_collection_support::List::new(value)),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "native-read-witness",
                    "witness::tickets",
                ),
            )
        }
    }
}
pub fn update_record(record: &mut Record) -> Result<(), crate::TerraneForeignError> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::update_record(record)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "native-read-witness",
                    "witness::update_record",
                ),
            )
        }
    }
}
