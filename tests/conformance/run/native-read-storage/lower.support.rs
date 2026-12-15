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
    pub static FUNCTIONS: [&str; 4] = [
        "/app::joined-read",
        "/app::read-holder",
        "/app::forward-write",
        "/app::main",
    ];
    pub static SITES: [Site; 148] = [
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
        /* terrane-site-row: site 6: /app::main (src/main.trn:47:13-47:34) */
        { Site { function: 3, file: 0, line: 47, column: 13, end_line: 47, end_column: 34 } },
        /* terrane-site-row: site 7: /app::main (src/main.trn:48:13-48:36) */
        { Site { function: 3, file: 0, line: 48, column: 13, end_line: 48, end_column: 36 } },
        /* terrane-site-row: site 8: /app::main (src/main.trn:49:13-49:35) */
        { Site { function: 3, file: 0, line: 49, column: 13, end_line: 49, end_column: 35 } },
        /* terrane-site-row: site 9: /app::main (src/main.trn:51:13-51:44) */
        { Site { function: 3, file: 0, line: 51, column: 13, end_line: 51, end_column: 44 } },
        /* terrane-site-row: site 10: /app::main (src/main.trn:52:13-52:45) */
        { Site { function: 3, file: 0, line: 52, column: 13, end_line: 52, end_column: 45 } },
        /* terrane-site-row: site 11: /app::main (src/main.trn:55:24-55:33) */
        { Site { function: 3, file: 0, line: 55, column: 24, end_line: 55, end_column: 33 } },
        /* terrane-site-row: site 12: /app::main (src/main.trn:55:35-55:44) */
        { Site { function: 3, file: 0, line: 55, column: 35, end_line: 55, end_column: 44 } },
        /* terrane-site-row: site 13: /app::main (src/main.trn:55:13-55:44) */
        { Site { function: 3, file: 0, line: 55, column: 13, end_line: 55, end_column: 44 } },
        /* terrane-site-row: site 14: /app::main (src/main.trn:56:24-56:33) */
        { Site { function: 3, file: 0, line: 56, column: 24, end_line: 56, end_column: 33 } },
        /* terrane-site-row: site 15: /app::main (src/main.trn:56:35-56:44) */
        { Site { function: 3, file: 0, line: 56, column: 35, end_line: 56, end_column: 44 } },
        /* terrane-site-row: site 16: /app::main (src/main.trn:56:13-56:44) */
        { Site { function: 3, file: 0, line: 56, column: 13, end_line: 56, end_column: 44 } },
        /* terrane-site-row: site 17: /app::main (src/main.trn:58:24-58:33) */
        { Site { function: 3, file: 0, line: 58, column: 24, end_line: 58, end_column: 33 } },
        /* terrane-site-row: site 18: /app::main (src/main.trn:58:24-58:36) */
        { Site { function: 3, file: 0, line: 58, column: 24, end_line: 58, end_column: 36 } },
        /* terrane-site-row: site 19: /app::main (src/main.trn:58:38-58:47) */
        { Site { function: 3, file: 0, line: 58, column: 38, end_line: 58, end_column: 47 } },
        /* terrane-site-row: site 20: /app::main (src/main.trn:58:38-58:50) */
        { Site { function: 3, file: 0, line: 58, column: 38, end_line: 58, end_column: 50 } },
        /* terrane-site-row: site 21: /app::main (src/main.trn:58:13-58:50) */
        { Site { function: 3, file: 0, line: 58, column: 13, end_line: 58, end_column: 50 } },
        /* terrane-site-row: site 22: /app::main (src/main.trn:60:24-60:42) */
        { Site { function: 3, file: 0, line: 60, column: 24, end_line: 60, end_column: 42 } },
        /* terrane-site-row: site 23: /app::main (src/main.trn:60:24-60:50) */
        { Site { function: 3, file: 0, line: 60, column: 24, end_line: 60, end_column: 50 } },
        /* terrane-site-row: site 24: /app::main (src/main.trn:60:52-60:69) */
        { Site { function: 3, file: 0, line: 60, column: 52, end_line: 60, end_column: 69 } },
        /* terrane-site-row: site 25: /app::main (src/main.trn:60:52-60:78) */
        { Site { function: 3, file: 0, line: 60, column: 52, end_line: 60, end_column: 78 } },
        /* terrane-site-row: site 26: /app::main (src/main.trn:60:13-60:78) */
        { Site { function: 3, file: 0, line: 60, column: 13, end_line: 60, end_column: 78 } },
        /* terrane-site-row: site 27: /app::main (src/main.trn:61:13-61:42) */
        { Site { function: 3, file: 0, line: 61, column: 13, end_line: 61, end_column: 42 } },
        /* terrane-site-row: site 28: /app::main (src/main.trn:63:13-63:47) */
        { Site { function: 3, file: 0, line: 63, column: 13, end_line: 63, end_column: 47 } },
        /* terrane-site-row: site 29: /app::main (src/main.trn:64:5-64:31) */
        { Site { function: 3, file: 0, line: 64, column: 5, end_line: 64, end_column: 31 } },
        /* terrane-site-row: site 30: /app::main (src/main.trn:65:13-65:47) */
        { Site { function: 3, file: 0, line: 65, column: 13, end_line: 65, end_column: 47 } },
        /* terrane-site-row: site 31: /app::main (src/main.trn:66:19-66:20) */
        { Site { function: 3, file: 0, line: 66, column: 19, end_line: 66, end_column: 20 } },
        /* terrane-site-row: site 32: /app::main (src/main.trn:66:12-66:21) */
        { Site { function: 3, file: 0, line: 66, column: 12, end_line: 66, end_column: 21 } },
        /* terrane-site-row: site 33: /app::main (src/main.trn:67:24-67:25) */
        { Site { function: 3, file: 0, line: 67, column: 24, end_line: 67, end_column: 25 } },
        /* terrane-site-row: site 34: /app::main (src/main.trn:67:12-67:26) */
        { Site { function: 3, file: 0, line: 67, column: 12, end_line: 67, end_column: 26 } },
        /* terrane-site-row: site 35: /app::main (src/main.trn:70:39-70:40) */
        { Site { function: 3, file: 0, line: 70, column: 39, end_line: 70, end_column: 40 } },
        /* terrane-site-row: site 36: /app::main (src/main.trn:70:31-70:41) */
        { Site { function: 3, file: 0, line: 70, column: 31, end_line: 70, end_column: 41 } },
        /* terrane-site-row: site 37: /app::main (src/main.trn:72:18-72:19) */
        { Site { function: 3, file: 0, line: 72, column: 18, end_line: 72, end_column: 19 } },
        /* terrane-site-row: site 38: /app::main (src/main.trn:72:12-72:20) */
        { Site { function: 3, file: 0, line: 72, column: 12, end_line: 72, end_column: 20 } },
        /* terrane-site-row: site 39: /app::main (src/main.trn:72:35-72:36) */
        { Site { function: 3, file: 0, line: 72, column: 35, end_line: 72, end_column: 36 } },
        /* terrane-site-row: site 40: /app::main (src/main.trn:72:27-72:37) */
        { Site { function: 3, file: 0, line: 72, column: 27, end_line: 72, end_column: 37 } },
        /* terrane-site-row: site 41: /app::main (src/main.trn:73:13-73:37) */
        { Site { function: 3, file: 0, line: 73, column: 13, end_line: 73, end_column: 37 } },
        /* terrane-site-row: site 42: /app::main (src/main.trn:74:14-74:26) */
        { Site { function: 3, file: 0, line: 74, column: 14, end_line: 74, end_column: 26 } },
        /* terrane-site-row: site 43: /app::main (src/main.trn:75:13-75:48) */
        { Site { function: 3, file: 0, line: 75, column: 13, end_line: 75, end_column: 48 } },
        /* terrane-site-row: site 44: /app::main (src/main.trn:76:13-76:37) */
        { Site { function: 3, file: 0, line: 76, column: 13, end_line: 76, end_column: 37 } },
        /* terrane-site-row: site 45: /app::main (src/main.trn:77:13-77:50) */
        { Site { function: 3, file: 0, line: 77, column: 13, end_line: 77, end_column: 50 } },
        /* terrane-site-row: site 46: /app::main (src/main.trn:78:18-78:56) */
        { Site { function: 3, file: 0, line: 78, column: 18, end_line: 78, end_column: 56 } },
        /* terrane-site-row: site 47: /app::main (src/main.trn:80:5-80:19) */
        { Site { function: 3, file: 0, line: 80, column: 5, end_line: 80, end_column: 19 } },
        /* terrane-site-row: site 48: /app::main (src/main.trn:83:13-83:29) */
        { Site { function: 3, file: 0, line: 83, column: 13, end_line: 83, end_column: 29 } },
        /* terrane-site-row: site 49: /app::main (src/main.trn:87:13-87:44) */
        { Site { function: 3, file: 0, line: 87, column: 13, end_line: 87, end_column: 44 } },
        /* terrane-site-row: site 50: /app::main (src/main.trn:88:5-88:26) */
        { Site { function: 3, file: 0, line: 88, column: 5, end_line: 88, end_column: 26 } },
        /* terrane-site-row: site 51: /app::main (src/main.trn:91:14-91:23) */
        { Site { function: 3, file: 0, line: 91, column: 14, end_line: 91, end_column: 23 } },
        /* terrane-site-row: site 52: /app::main (src/main.trn:94:13-94:48) */
        { Site { function: 3, file: 0, line: 94, column: 13, end_line: 94, end_column: 48 } },
        /* terrane-site-row: site 53: /app::main (src/main.trn:95:13-95:49) */
        { Site { function: 3, file: 0, line: 95, column: 13, end_line: 95, end_column: 49 } },
        /* terrane-site-row: site 54: /app::main (src/main.trn:96:15-96:44) */
        { Site { function: 3, file: 0, line: 96, column: 15, end_line: 96, end_column: 44 } },
        /* terrane-site-row: site 55: /app::main (src/main.trn:98:18-98:25) */
        { Site { function: 3, file: 0, line: 98, column: 18, end_line: 98, end_column: 25 } },
        /* terrane-site-row: site 56: /app::main (src/main.trn:100:20-100:36) */
        { Site { function: 3, file: 0, line: 100, column: 20, end_line: 100, end_column: 36 } },
        /* terrane-site-row: site 57: /app::main (src/main.trn:109:38-109:55) */
        { Site { function: 3, file: 0, line: 109, column: 38, end_line: 109, end_column: 55 } },
        /* terrane-site-row: site 58: /app::main (src/main.trn:109:13-109:56) */
        { Site { function: 3, file: 0, line: 109, column: 13, end_line: 109, end_column: 56 } },
        /* terrane-site-row: site 59: /app::main (src/main.trn:111:36-111:53) */
        { Site { function: 3, file: 0, line: 111, column: 36, end_line: 111, end_column: 53 } },
        /* terrane-site-row: site 60: /app::main (src/main.trn:113:13-113:54) */
        { Site { function: 3, file: 0, line: 113, column: 13, end_line: 113, end_column: 54 } },
        /* terrane-site-row: site 61: /app::main (src/main.trn:116:19-116:32) */
        { Site { function: 3, file: 0, line: 116, column: 19, end_line: 116, end_column: 32 } },
        /* terrane-site-row: site 62: /app::main (src/main.trn:121:21-121:45) */
        { Site { function: 3, file: 0, line: 121, column: 21, end_line: 121, end_column: 45 } },
        /* terrane-site-row: site 63: /app::main (src/main.trn:123:18-123:31) */
        { Site { function: 3, file: 0, line: 123, column: 18, end_line: 123, end_column: 31 } },
        /* terrane-site-row: site 64: /app::main (src/main.trn:125:15-125:39) */
        { Site { function: 3, file: 0, line: 125, column: 15, end_line: 125, end_column: 39 } },
        /* terrane-site-row: site 65: /app::main (src/main.trn:126:20-126:53) */
        { Site { function: 3, file: 0, line: 126, column: 20, end_line: 126, end_column: 53 } },
        /* terrane-site-row: site 66: /app::main (src/main.trn:127:5-127:38) */
        { Site { function: 3, file: 0, line: 127, column: 5, end_line: 127, end_column: 38 } },
        /* terrane-site-row: site 67: /app::main (src/main.trn:128:22-128:34) */
        { Site { function: 3, file: 0, line: 128, column: 22, end_line: 128, end_column: 34 } },
        /* terrane-site-row: site 68: /app::main (src/main.trn:131:19-131:20) */
        { Site { function: 3, file: 0, line: 131, column: 19, end_line: 131, end_column: 20 } },
        /* terrane-site-row: site 69: /app::main (src/main.trn:131:12-131:21) */
        { Site { function: 3, file: 0, line: 131, column: 12, end_line: 131, end_column: 21 } },
        /* terrane-site-row: site 70: /app::main (src/main.trn:133:18-133:55) */
        { Site { function: 3, file: 0, line: 133, column: 18, end_line: 133, end_column: 55 } },
        /* terrane-site-row: site 71: /app::main (src/main.trn:137:18-137:54) */
        { Site { function: 3, file: 0, line: 137, column: 18, end_line: 137, end_column: 54 } },
        /* terrane-site-row: site 72: /app::main (src/main.trn:139:24-139:46) */
        { Site { function: 3, file: 0, line: 139, column: 24, end_line: 139, end_column: 46 } },
        /* terrane-site-row: site 73: /app::main (src/main.trn:139:13-139:54) */
        { Site { function: 3, file: 0, line: 139, column: 13, end_line: 139, end_column: 54 } },
        /* terrane-site-row: site 74: /app::main (src/main.trn:141:24-141:45) */
        { Site { function: 3, file: 0, line: 141, column: 24, end_line: 141, end_column: 45 } },
        /* terrane-site-row: site 75: /app::main (src/main.trn:141:47-141:61) */
        { Site { function: 3, file: 0, line: 141, column: 47, end_line: 141, end_column: 61 } },
        /* terrane-site-row: site 76: /app::main (src/main.trn:141:13-141:61) */
        { Site { function: 3, file: 0, line: 141, column: 13, end_line: 141, end_column: 61 } },
        /* terrane-site-row: site 77: /app::main (src/main.trn:142:24-142:49) */
        { Site { function: 3, file: 0, line: 142, column: 24, end_line: 142, end_column: 49 } },
        /* terrane-site-row: site 78: /app::main (src/main.trn:142:51-142:73) */
        { Site { function: 3, file: 0, line: 142, column: 51, end_line: 142, end_column: 73 } },
        /* terrane-site-row: site 79: /app::main (src/main.trn:142:13-142:73) */
        { Site { function: 3, file: 0, line: 142, column: 13, end_line: 142, end_column: 73 } },
        /* terrane-site-row: site 80: /app::main (src/main.trn:143:24-143:39) */
        { Site { function: 3, file: 0, line: 143, column: 24, end_line: 143, end_column: 39 } },
        /* terrane-site-row: site 81: /app::main (src/main.trn:143:41-143:56) */
        { Site { function: 3, file: 0, line: 143, column: 41, end_line: 143, end_column: 56 } },
        /* terrane-site-row: site 82: /app::main (src/main.trn:143:58-143:72) */
        { Site { function: 3, file: 0, line: 143, column: 58, end_line: 143, end_column: 72 } },
        /* terrane-site-row: site 83: /app::main (src/main.trn:143:74-143:88) */
        { Site { function: 3, file: 0, line: 143, column: 74, end_line: 143, end_column: 88 } },
        /* terrane-site-row: site 84: /app::main (src/main.trn:143:13-143:88) */
        { Site { function: 3, file: 0, line: 143, column: 13, end_line: 143, end_column: 88 } },
        /* terrane-site-row: site 85: /app::main (src/main.trn:144:24-144:39) */
        { Site { function: 3, file: 0, line: 144, column: 24, end_line: 144, end_column: 39 } },
        /* terrane-site-row: site 86: /app::main (src/main.trn:144:41-144:57) */
        { Site { function: 3, file: 0, line: 144, column: 41, end_line: 144, end_column: 57 } },
        /* terrane-site-row: site 87: /app::main (src/main.trn:144:13-144:57) */
        { Site { function: 3, file: 0, line: 144, column: 13, end_line: 144, end_column: 57 } },
        /* terrane-site-row: site 88: /app::main (src/main.trn:148:13-148:48) */
        { Site { function: 3, file: 0, line: 148, column: 13, end_line: 148, end_column: 48 } },
        /* terrane-site-row: site 89: /app::main (src/main.trn:149:5-149:39) */
        { Site { function: 3, file: 0, line: 149, column: 5, end_line: 149, end_column: 39 } },
        /* terrane-site-row: site 90: /app::main (src/main.trn:150:13-150:48) */
        { Site { function: 3, file: 0, line: 150, column: 13, end_line: 150, end_column: 48 } },
        /* terrane-site-row: site 91: /app::main (src/main.trn:151:5-151:54) */
        { Site { function: 3, file: 0, line: 151, column: 5, end_line: 151, end_column: 54 } },
        /* terrane-site-row: site 92: /app::main (src/main.trn:152:13-152:48) */
        { Site { function: 3, file: 0, line: 152, column: 13, end_line: 152, end_column: 48 } },
        /* terrane-site-row: site 93: /app::main (src/main.trn:153:21-153:22) */
        { Site { function: 3, file: 0, line: 153, column: 21, end_line: 153, end_column: 22 } },
        /* terrane-site-row: site 94: /app::main (src/main.trn:153:12-153:23) */
        { Site { function: 3, file: 0, line: 153, column: 12, end_line: 153, end_column: 23 } },
        /* terrane-site-row: site 95: /app::main (src/main.trn:153:43-153:44) */
        { Site { function: 3, file: 0, line: 153, column: 43, end_line: 153, end_column: 44 } },
        /* terrane-site-row: site 96: /app::main (src/main.trn:153:30-153:45) */
        { Site { function: 3, file: 0, line: 153, column: 30, end_line: 153, end_column: 45 } },
        /* terrane-site-row: site 97: /app::main (src/main.trn:154:22-154:52) */
        { Site { function: 3, file: 0, line: 154, column: 22, end_line: 154, end_column: 52 } },
        /* terrane-site-row: site 98: /app::main (src/main.trn:155:5-155:28) */
        { Site { function: 3, file: 0, line: 155, column: 5, end_line: 155, end_column: 28 } },
        /* terrane-site-row: site 99: /app::main (src/main.trn:156:13-156:43) */
        { Site { function: 3, file: 0, line: 156, column: 13, end_line: 156, end_column: 43 } },
        /* terrane-site-row: site 100: /app::main (src/main.trn:157:25-157:26) */
        { Site { function: 3, file: 0, line: 157, column: 25, end_line: 157, end_column: 26 } },
        /* terrane-site-row: site 101: /app::main (src/main.trn:157:12-157:27) */
        { Site { function: 3, file: 0, line: 157, column: 12, end_line: 157, end_column: 27 } },
        /* terrane-site-row: site 102: /app::main (src/main.trn:157:47-157:48) */
        { Site { function: 3, file: 0, line: 157, column: 47, end_line: 157, end_column: 48 } },
        /* terrane-site-row: site 103: /app::main (src/main.trn:157:34-157:49) */
        { Site { function: 3, file: 0, line: 157, column: 34, end_line: 157, end_column: 49 } },
        /* terrane-site-row: site 104: /app::main (src/main.trn:159:25-159:26) */
        { Site { function: 3, file: 0, line: 159, column: 25, end_line: 159, end_column: 26 } },
        /* terrane-site-row: site 105: /app::main (src/main.trn:159:12-159:27) */
        { Site { function: 3, file: 0, line: 159, column: 12, end_line: 159, end_column: 27 } },
        /* terrane-site-row: site 106: /app::main (src/main.trn:160:5-160:35) */
        { Site { function: 3, file: 0, line: 160, column: 5, end_line: 160, end_column: 35 } },
        /* terrane-site-row: site 107: /app::main (src/main.trn:161:25-161:26) */
        { Site { function: 3, file: 0, line: 161, column: 25, end_line: 161, end_column: 26 } },
        /* terrane-site-row: site 108: /app::main (src/main.trn:161:12-161:27) */
        { Site { function: 3, file: 0, line: 161, column: 12, end_line: 161, end_column: 27 } },
        /* terrane-site-row: site 109: /app::main (src/main.trn:162:18-162:31) */
        { Site { function: 3, file: 0, line: 162, column: 18, end_line: 162, end_column: 31 } },
        /* terrane-site-row: site 110: /app::main (src/main.trn:164:25-164:26) */
        { Site { function: 3, file: 0, line: 164, column: 25, end_line: 164, end_column: 26 } },
        /* terrane-site-row: site 111: /app::main (src/main.trn:164:12-164:27) */
        { Site { function: 3, file: 0, line: 164, column: 12, end_line: 164, end_column: 27 } },
        /* terrane-site-row: site 112: /app::main (src/main.trn:166:25-166:26) */
        { Site { function: 3, file: 0, line: 166, column: 25, end_line: 166, end_column: 26 } },
        /* terrane-site-row: site 113: /app::main (src/main.trn:166:12-166:27) */
        { Site { function: 3, file: 0, line: 166, column: 12, end_line: 166, end_column: 27 } },
        /* terrane-site-row: site 114: /app::main (src/main.trn:169:25-169:26) */
        { Site { function: 3, file: 0, line: 169, column: 25, end_line: 169, end_column: 26 } },
        /* terrane-site-row: site 115: /app::main (src/main.trn:169:12-169:27) */
        { Site { function: 3, file: 0, line: 169, column: 12, end_line: 169, end_column: 27 } },
        /* terrane-site-row: site 116: /app::main (src/main.trn:170:11-170:55) */
        { Site { function: 3, file: 0, line: 170, column: 11, end_line: 170, end_column: 55 } },
        /* terrane-site-row: site 117: /app::main (src/main.trn:171:25-171:26) */
        { Site { function: 3, file: 0, line: 171, column: 25, end_line: 171, end_column: 26 } },
        /* terrane-site-row: site 118: /app::main (src/main.trn:171:12-171:27) */
        { Site { function: 3, file: 0, line: 171, column: 12, end_line: 171, end_column: 27 } },
        /* terrane-site-row: site 119: /app::main (src/main.trn:174:9-174:37) */
        { Site { function: 3, file: 0, line: 174, column: 9, end_line: 174, end_column: 37 } },
        /* terrane-site-row: site 120: /app::main (src/main.trn:176:49-176:50) */
        { Site { function: 3, file: 0, line: 176, column: 49, end_line: 176, end_column: 50 } },
        /* terrane-site-row: site 121: /app::main (src/main.trn:176:36-176:51) */
        { Site { function: 3, file: 0, line: 176, column: 36, end_line: 176, end_column: 51 } },
        /* terrane-site-row: site 122: /app::main (src/main.trn:177:13-177:34) */
        { Site { function: 3, file: 0, line: 177, column: 13, end_line: 177, end_column: 34 } },
        /* terrane-site-row: site 123: /app::main (src/main.trn:177:40-177:66) */
        { Site { function: 3, file: 0, line: 177, column: 40, end_line: 177, end_column: 66 } },
        /* terrane-site-row: site 124: /app::main (src/main.trn:179:21-179:44) */
        { Site { function: 3, file: 0, line: 179, column: 21, end_line: 179, end_column: 44 } },
        /* terrane-site-row: site 125: /app::main (src/main.trn:180:13-180:31) */
        { Site { function: 3, file: 0, line: 180, column: 13, end_line: 180, end_column: 31 } },
        /* terrane-site-row: site 126: /app::main (src/main.trn:181:5-181:48) */
        { Site { function: 3, file: 0, line: 181, column: 5, end_line: 181, end_column: 48 } },
        /* terrane-site-row: site 127: /app::main (src/main.trn:182:25-182:26) */
        { Site { function: 3, file: 0, line: 182, column: 25, end_line: 182, end_column: 26 } },
        /* terrane-site-row: site 128: /app::main (src/main.trn:182:12-182:27) */
        { Site { function: 3, file: 0, line: 182, column: 12, end_line: 182, end_column: 27 } },
        /* terrane-site-row: site 129: /app::main (src/main.trn:183:20-183:29) */
        { Site { function: 3, file: 0, line: 183, column: 20, end_line: 183, end_column: 29 } },
        /* terrane-site-row: site 130: /app::main (src/main.trn:183:5-183:45) */
        { Site { function: 3, file: 0, line: 183, column: 5, end_line: 183, end_column: 45 } },
        /* terrane-site-row: site 131: /app::main (src/main.trn:184:12-184:21) */
        { Site { function: 3, file: 0, line: 184, column: 12, end_line: 184, end_column: 21 } },
        /* terrane-site-row: site 132: /app::main (src/main.trn:184:22-184:23) */
        { Site { function: 3, file: 0, line: 184, column: 22, end_line: 184, end_column: 23 } },
        /* terrane-site-row: site 133: /app::main (src/main.trn:184:12-184:24) */
        { Site { function: 3, file: 0, line: 184, column: 12, end_line: 184, end_column: 24 } },
        /* terrane-site-row: site 134: /app::main (src/main.trn:185:5-185:22) */
        { Site { function: 3, file: 0, line: 185, column: 5, end_line: 185, end_column: 22 } },
        /* terrane-site-row: site 135: /app::main (src/main.trn:187:13-187:29) */
        { Site { function: 3, file: 0, line: 187, column: 13, end_line: 187, end_column: 29 } },
        /* terrane-site-row: site 136: /app::main (src/main.trn:188:13-188:97) */
        { Site { function: 3, file: 0, line: 188, column: 13, end_line: 188, end_column: 97 } },
        /* terrane-site-row: site 137: /app::main (src/main.trn:191:57-191:61) */
        { Site { function: 3, file: 0, line: 191, column: 57, end_line: 191, end_column: 61 } },
        /* terrane-site-row: site 138: /app::main (src/main.trn:191:17-191:79) */
        { Site { function: 3, file: 0, line: 191, column: 17, end_line: 191, end_column: 79 } },
        /* terrane-site-row: site 139: /app::main (src/main.trn:194:14-194:22) */
        { Site { function: 3, file: 0, line: 194, column: 14, end_line: 194, end_column: 22 } },
        /* terrane-site-row: site 140: /app::main (src/main.trn:195:13-195:34) */
        { Site { function: 3, file: 0, line: 195, column: 13, end_line: 195, end_column: 34 } },
        /* terrane-site-row: site 141: /app::main (src/main.trn:196:18-196:43) */
        { Site { function: 3, file: 0, line: 196, column: 18, end_line: 196, end_column: 43 } },
        /* terrane-site-row: site 142: /app::main (src/main.trn:197:18-197:61) */
        { Site { function: 3, file: 0, line: 197, column: 18, end_line: 197, end_column: 61 } },
        /* terrane-site-row: site 143: /app::main (src/main.trn:198:5-198:23) */
        { Site { function: 3, file: 0, line: 198, column: 5, end_line: 198, end_column: 23 } },
        /* terrane-site-row: site 144: /app::main (src/main.trn:199:13-199:33) */
        { Site { function: 3, file: 0, line: 199, column: 13, end_line: 199, end_column: 33 } },
        /* terrane-site-row: site 145: /app::main (src/main.trn:200:23-200:31) */
        { Site { function: 3, file: 0, line: 200, column: 23, end_line: 200, end_column: 31 } },
        /* terrane-site-row: site 146: /app::main (src/main.trn:201:23-201:57) */
        { Site { function: 3, file: 0, line: 201, column: 23, end_line: 201, end_column: 57 } },
        /* terrane-site-row: site 147: /app::main (src/main.trn:202:18-202:33) */
        { Site { function: 3, file: 0, line: 202, column: 18, end_line: 202, end_column: 33 } },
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
