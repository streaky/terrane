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
    pub static FUNCTIONS: [&str; 1] = ["/app::main"];
    pub static SITES: [Site; 40] = [
        /* terrane-site-row: site 0: /app::main (src/main.trn:12:24-12:53) */
        { Site { function: 0, file: 0, line: 12, column: 24, end_line: 12, end_column: 53 } },
        /* terrane-site-row: site 1: /app::main (src/main.trn:14:29-14:47) */
        { Site { function: 0, file: 0, line: 14, column: 29, end_line: 14, end_column: 47 } },
        /* terrane-site-row: site 2: /app::main (src/main.trn:14:23-14:47) */
        { Site { function: 0, file: 0, line: 14, column: 23, end_line: 14, end_column: 47 } },
        /* terrane-site-row: site 3: /app::main (src/main.trn:17:22-17:41) */
        { Site { function: 0, file: 0, line: 17, column: 22, end_line: 17, end_column: 41 } },
        /* terrane-site-row: site 4: /app::main (src/main.trn:17:16-17:41) */
        { Site { function: 0, file: 0, line: 17, column: 16, end_line: 17, end_column: 41 } },
        /* terrane-site-row: site 5: /app::main (src/main.trn:20:11-20:30) */
        { Site { function: 0, file: 0, line: 20, column: 11, end_line: 20, end_column: 30 } },
        /* terrane-site-row: site 6: /app::main (src/main.trn:21:11-21:28) */
        { Site { function: 0, file: 0, line: 21, column: 11, end_line: 21, end_column: 28 } },
        /* terrane-site-row: site 7: /app::main (src/main.trn:24:30-24:47) */
        { Site { function: 0, file: 0, line: 24, column: 30, end_line: 24, end_column: 47 } },
        /* terrane-site-row: site 8: /app::main (src/main.trn:24:24-24:47) */
        { Site { function: 0, file: 0, line: 24, column: 24, end_line: 24, end_column: 47 } },
        /* terrane-site-row: site 9: /app::main (src/main.trn:26:30-26:47) */
        { Site { function: 0, file: 0, line: 26, column: 30, end_line: 26, end_column: 47 } },
        /* terrane-site-row: site 10: /app::main (src/main.trn:26:11-26:48) */
        { Site { function: 0, file: 0, line: 26, column: 11, end_line: 26, end_column: 48 } },
        /* terrane-site-row: site 11: /app::main (src/main.trn:27:24-27:41) */
        { Site { function: 0, file: 0, line: 27, column: 24, end_line: 27, end_column: 41 } },
        /* terrane-site-row: site 12: /app::main (src/main.trn:27:18-27:41) */
        { Site { function: 0, file: 0, line: 27, column: 18, end_line: 27, end_column: 41 } },
        /* terrane-site-row: site 13: /app::main (src/main.trn:29:28-29:43) */
        { Site { function: 0, file: 0, line: 29, column: 28, end_line: 29, end_column: 43 } },
        /* terrane-site-row: site 14: /app::main (src/main.trn:29:11-29:44) */
        { Site { function: 0, file: 0, line: 29, column: 11, end_line: 29, end_column: 44 } },
        /* terrane-site-row: site 15: /app::main (src/main.trn:30:32-30:45) */
        { Site { function: 0, file: 0, line: 30, column: 32, end_line: 30, end_column: 45 } },
        /* terrane-site-row: site 16: /app::main (src/main.trn:30:26-30:45) */
        { Site { function: 0, file: 0, line: 30, column: 26, end_line: 30, end_column: 45 } },
        /* terrane-site-row: site 17: /app::main (src/main.trn:32:31-32:47) */
        { Site { function: 0, file: 0, line: 32, column: 31, end_line: 32, end_column: 47 } },
        /* terrane-site-row: site 18: /app::main (src/main.trn:32:25-32:47) */
        { Site { function: 0, file: 0, line: 32, column: 25, end_line: 32, end_column: 47 } },
        /* terrane-site-row: site 19: /app::main (src/main.trn:34:28-34:43) */
        { Site { function: 0, file: 0, line: 34, column: 28, end_line: 34, end_column: 43 } },
        /* terrane-site-row: site 20: /app::main (src/main.trn:34:22-34:43) */
        { Site { function: 0, file: 0, line: 34, column: 22, end_line: 34, end_column: 43 } },
        /* terrane-site-row: site 21: /app::main (src/main.trn:36:29-36:45) */
        { Site { function: 0, file: 0, line: 36, column: 29, end_line: 36, end_column: 45 } },
        /* terrane-site-row: site 22: /app::main (src/main.trn:36:11-36:46) */
        { Site { function: 0, file: 0, line: 36, column: 11, end_line: 36, end_column: 46 } },
        /* terrane-site-row: site 23: /app::main (src/main.trn:37:33-37:50) */
        { Site { function: 0, file: 0, line: 37, column: 33, end_line: 37, end_column: 50 } },
        /* terrane-site-row: site 24: /app::main (src/main.trn:37:27-37:50) */
        { Site { function: 0, file: 0, line: 37, column: 27, end_line: 37, end_column: 50 } },
        /* terrane-site-row: site 25: /app::main (src/main.trn:39:31-39:42) */
        { Site { function: 0, file: 0, line: 39, column: 31, end_line: 39, end_column: 42 } },
        /* terrane-site-row: site 26: /app::main (src/main.trn:39:25-39:42) */
        { Site { function: 0, file: 0, line: 39, column: 25, end_line: 39, end_column: 42 } },
        /* terrane-site-row: site 27: /app::main (src/main.trn:41:33-41:50) */
        { Site { function: 0, file: 0, line: 41, column: 33, end_line: 41, end_column: 50 } },
        /* terrane-site-row: site 28: /app::main (src/main.trn:45:28-45:39) */
        { Site { function: 0, file: 0, line: 45, column: 28, end_line: 45, end_column: 39 } },
        /* terrane-site-row: site 29: /app::main (src/main.trn:47:32-47:47) */
        { Site { function: 0, file: 0, line: 47, column: 32, end_line: 47, end_column: 47 } },
        /* terrane-site-row: site 30: /app::main (src/main.trn:48:11-48:32) */
        { Site { function: 0, file: 0, line: 48, column: 11, end_line: 48, end_column: 32 } },
        /* terrane-site-row: site 31: /app::main (src/main.trn:49:46-49:62) */
        { Site { function: 0, file: 0, line: 49, column: 46, end_line: 49, end_column: 62 } },
        /* terrane-site-row: site 32: /app::main (src/main.trn:50:11-50:40) */
        { Site { function: 0, file: 0, line: 50, column: 11, end_line: 50, end_column: 40 } },
        /* terrane-site-row: site 33: /app::main (src/main.trn:51:11-51:28) */
        { Site { function: 0, file: 0, line: 51, column: 11, end_line: 51, end_column: 28 } },
        /* terrane-site-row: site 34: /app::main (src/main.trn:55:22-55:44) */
        { Site { function: 0, file: 0, line: 55, column: 22, end_line: 55, end_column: 44 } },
        /* terrane-site-row: site 35: /app::main (src/main.trn:59:22-59:45) */
        { Site { function: 0, file: 0, line: 59, column: 22, end_line: 59, end_column: 45 } },
        /* terrane-site-row: site 36: /app::main (src/main.trn:63:22-63:36) */
        { Site { function: 0, file: 0, line: 63, column: 22, end_line: 63, end_column: 36 } },
        /* terrane-site-row: site 37: /app::main (src/main.trn:63:16-63:36) */
        { Site { function: 0, file: 0, line: 63, column: 16, end_line: 63, end_column: 36 } },
        /* terrane-site-row: site 38: /app::main (src/main.trn:67:22-67:34) */
        { Site { function: 0, file: 0, line: 67, column: 22, end_line: 67, end_column: 34 } },
        /* terrane-site-row: site 39: /app::main (src/main.trn:67:16-67:34) */
        { Site { function: 0, file: 0, line: 67, column: 16, end_line: 67, end_column: 34 } },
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
// Source: <terrane>/projected/deps/terrane-into-future-witness.trn
// Namespace: deps/terrane-into-future-witness
pub use terrane_into_future_witness::CopyGate;
pub use terrane_into_future_witness::ReadyFlag;
pub use terrane_into_future_witness::ReadyValue;
pub use terrane_into_future_witness::SizedGate;
pub use terrane_into_future_witness::Specialized;
pub use terrane_into_future_witness::UnsizedText;
pub async fn array_gate() -> Result<
    terrane_int_support::Int,
    crate::TerraneForeignError,
> {
    match crate::__terrane_dependency_await_unwind(
            crate::__terrane_dependency_unwind(|| terrane_into_future_witness::array_gate()),
            std::convert::identity,
        )
        .await
    {
        Ok(value) => Ok(terrane_int_support::Int::from_u128(value as u128)),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-into-future-witness",
                    "terrane_into_future_witness::array_gate",
                ),
            )
        }
    }
}
pub async fn array_gate_three() -> Result<bool, crate::TerraneForeignError> {
    match crate::__terrane_dependency_await_unwind(
            crate::__terrane_dependency_unwind(|| terrane_into_future_witness::array_gate_three()),
            std::convert::identity,
        )
        .await
    {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-into-future-witness",
                    "terrane_into_future_witness::array_gate_three",
                ),
            )
        }
    }
}
pub async fn broken_facade() -> Result<
    terrane_int_support::Int,
    crate::TerraneForeignError,
> {
    match crate::__terrane_dependency_await_unwind(
            crate::__terrane_dependency_unwind(|| terrane_into_future_witness::broken_facade()),
            std::convert::identity,
        )
        .await
    {
        Ok(value) => Ok(terrane_int_support::Int::from_u128(value as u128)),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-into-future-witness",
                    "terrane_into_future_witness::broken_facade",
                ),
            )
        }
    }
}
pub async fn broken_poll() -> Result<
    terrane_int_support::Int,
    crate::TerraneForeignError,
> {
    match crate::__terrane_dependency_await_unwind(
            crate::__terrane_dependency_unwind(|| terrane_into_future_witness::broken_poll()),
            std::convert::identity,
        )
        .await
    {
        Ok(value) => Ok(terrane_int_support::Int::from_u128(value as u128)),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-into-future-witness",
                    "terrane_into_future_witness::broken_poll",
                ),
            )
        }
    }
}
pub fn construction_count() -> Result<
    terrane_int_support::Int,
    crate::TerraneForeignError,
> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| terrane_into_future_witness::construction_count()),
    ) {
        Ok(value) => Ok(terrane_int_support::Int::from_u128(value as u128)),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-into-future-witness",
                    "terrane_into_future_witness::construction_count",
                ),
            )
        }
    }
}
pub fn conversion_count() -> Result<
    terrane_int_support::Int,
    crate::TerraneForeignError,
> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| terrane_into_future_witness::conversion_count()),
    ) {
        Ok(value) => Ok(terrane_int_support::Int::from_u128(value as u128)),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-into-future-witness",
                    "terrane_into_future_witness::conversion_count",
                ),
            )
        }
    }
}
pub async fn copy_gate_number() -> Result<
    terrane_int_support::Int,
    crate::TerraneForeignError,
> {
    match crate::__terrane_dependency_await_unwind(
            crate::__terrane_dependency_unwind(|| terrane_into_future_witness::copy_gate_number()),
            std::convert::identity,
        )
        .await
    {
        Ok(value) => Ok(terrane_int_support::Int::from(i128::from(value))),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-into-future-witness",
                    "terrane_into_future_witness::copy_gate_number",
                ),
            )
        }
    }
}
pub fn copy_gate_text() -> Result<
    terrane_into_future_witness::CopyGate<String>,
    crate::TerraneForeignError,
> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| terrane_into_future_witness::copy_gate_text()),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-into-future-witness",
                    "terrane_into_future_witness::copy_gate_text",
                ),
            )
        }
    }
}
pub fn read_copy_gate(
    value: terrane_into_future_witness::CopyGate<String>,
) -> Result<String, crate::TerraneForeignError> {
    let value = value;
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| terrane_into_future_witness::read_copy_gate(
            value,
        )),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-into-future-witness",
                    "terrane_into_future_witness::read_copy_gate",
                ),
            )
        }
    }
}
pub fn read_flag(
    value: ReadyFlag,
) -> Result<terrane_int_support::Int, crate::TerraneForeignError> {
    let value = value;
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| terrane_into_future_witness::read_flag(value)),
    ) {
        Ok(value) => Ok(terrane_int_support::Int::from_u128(value as u128)),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-into-future-witness",
                    "terrane_into_future_witness::read_flag",
                ),
            )
        }
    }
}
pub fn read_ready_value(
    value: terrane_into_future_witness::ReadyValue<u32>,
) -> Result<terrane_int_support::Int, crate::TerraneForeignError> {
    let value = value;
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| terrane_into_future_witness::read_ready_value(
            value,
        )),
    ) {
        Ok(value) => Ok(terrane_int_support::Int::from_u128(value as u128)),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-into-future-witness",
                    "terrane_into_future_witness::read_ready_value",
                ),
            )
        }
    }
}
pub fn read_sized_gate(
    value: terrane_into_future_witness::SizedGate<
        terrane_into_future_witness::UnsizedText,
    >,
) -> Result<terrane_int_support::Int, crate::TerraneForeignError> {
    let value = value;
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| terrane_into_future_witness::read_sized_gate(
            value,
        )),
    ) {
        Ok(value) => Ok(terrane_int_support::Int::from_u128(value as u128)),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-into-future-witness",
                    "terrane_into_future_witness::read_sized_gate",
                ),
            )
        }
    }
}
pub fn read_specialized(
    value: terrane_into_future_witness::Specialized<bool>,
) -> Result<bool, crate::TerraneForeignError> {
    let value = value;
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| terrane_into_future_witness::read_specialized(
            value,
        )),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-into-future-witness",
                    "terrane_into_future_witness::read_specialized",
                ),
            )
        }
    }
}
pub async fn ready_flag() -> Result<bool, crate::TerraneForeignError> {
    match crate::__terrane_dependency_await_unwind(
            crate::__terrane_dependency_unwind(|| terrane_into_future_witness::ready_flag()),
            std::convert::identity,
        )
        .await
    {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-into-future-witness",
                    "terrane_into_future_witness::ready_flag",
                ),
            )
        }
    }
}
pub async fn ready_result(
    succeed: bool,
) -> Result<terrane_int_support::Int, crate::TerraneForeignError> {
    let succeed = succeed;
    match crate::__terrane_dependency_await_unwind(
            crate::__terrane_dependency_unwind(|| terrane_into_future_witness::ready_result(
                succeed,
            )),
            std::convert::identity,
        )
        .await
    {
        Ok(Ok(value)) => Ok(terrane_int_support::Int::from_u128(value as u128)),
        Ok(Err(error)) => {
            Err(
                crate::TerraneForeignError(
                    crate::TerraneError::custom_raised(
                        crate::TERRANE_DEPENDENCY_ERROR,
                        format!(
                            "Rust dependency `{}` member `{}` failed: {error}",
                            "terrane-into-future-witness",
                            "terrane_into_future_witness::ready_result"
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
                    "terrane-into-future-witness",
                    "terrane_into_future_witness::ready_result",
                ),
            )
        }
    }
}
pub async fn relaxed_gate_str() -> Result<
    terrane_int_support::Int,
    crate::TerraneForeignError,
> {
    match crate::__terrane_dependency_await_unwind(
            crate::__terrane_dependency_unwind(|| terrane_into_future_witness::relaxed_gate_str()),
            std::convert::identity,
        )
        .await
    {
        Ok(value) => Ok(terrane_int_support::Int::from_u128(value as u128)),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-into-future-witness",
                    "terrane_into_future_witness::relaxed_gate_str",
                ),
            )
        }
    }
}
pub async fn scoped_value() -> Result<
    terrane_int_support::Int,
    crate::TerraneForeignError,
> {
    match crate::__terrane_dependency_await_unwind(
            crate::__terrane_dependency_unwind(|| terrane_into_future_witness::scoped_value()),
            std::convert::identity,
        )
        .await
    {
        Ok(value) => Ok(terrane_int_support::Int::from_u128(value as u128)),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-into-future-witness",
                    "terrane_into_future_witness::scoped_value",
                ),
            )
        }
    }
}
pub async fn sized_gate_byte() -> Result<
    terrane_int_support::Int,
    crate::TerraneForeignError,
> {
    match crate::__terrane_dependency_await_unwind(
            crate::__terrane_dependency_unwind(|| terrane_into_future_witness::sized_gate_byte()),
            std::convert::identity,
        )
        .await
    {
        Ok(value) => Ok(terrane_int_support::Int::from_u128(value as u128)),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-into-future-witness",
                    "terrane_into_future_witness::sized_gate_byte",
                ),
            )
        }
    }
}
pub async fn sized_gate_key() -> Result<
    terrane_int_support::Int,
    crate::TerraneForeignError,
> {
    match crate::__terrane_dependency_await_unwind(
            crate::__terrane_dependency_unwind(|| terrane_into_future_witness::sized_gate_key()),
            std::convert::identity,
        )
        .await
    {
        Ok(value) => Ok(terrane_int_support::Int::from_u128(value as u128)),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-into-future-witness",
                    "terrane_into_future_witness::sized_gate_key",
                ),
            )
        }
    }
}
pub fn sized_gate_text() -> Result<
    terrane_into_future_witness::SizedGate<terrane_into_future_witness::UnsizedText>,
    crate::TerraneForeignError,
> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| terrane_into_future_witness::sized_gate_text()),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-into-future-witness",
                    "terrane_into_future_witness::sized_gate_text",
                ),
            )
        }
    }
}
pub async fn specialized_byte() -> Result<
    terrane_int_support::Int,
    crate::TerraneForeignError,
> {
    match crate::__terrane_dependency_await_unwind(
            crate::__terrane_dependency_unwind(|| terrane_into_future_witness::specialized_byte()),
            std::convert::identity,
        )
        .await
    {
        Ok(value) => Ok(terrane_int_support::Int::from_u128(value as u128)),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-into-future-witness",
                    "terrane_into_future_witness::specialized_byte",
                ),
            )
        }
    }
}
pub fn specialized_flag() -> Result<
    terrane_into_future_witness::Specialized<bool>,
    crate::TerraneForeignError,
> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| terrane_into_future_witness::specialized_flag()),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-into-future-witness",
                    "terrane_into_future_witness::specialized_flag",
                ),
            )
        }
    }
}
pub async fn take_flag_once() -> Result<ReadyFlag, crate::TerraneForeignError> {
    match crate::__terrane_dependency_await_unwind(
            crate::__terrane_dependency_unwind(|| terrane_into_future_witness::take_flag_once()),
            std::convert::identity,
        )
        .await
    {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-into-future-witness",
                    "terrane_into_future_witness::take_flag_once",
                ),
            )
        }
    }
}
pub async fn take_value_once() -> Result<
    terrane_into_future_witness::ReadyValue<u32>,
    crate::TerraneForeignError,
> {
    match crate::__terrane_dependency_await_unwind(
            crate::__terrane_dependency_unwind(|| terrane_into_future_witness::take_value_once()),
            std::convert::identity,
        )
        .await
    {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-into-future-witness",
                    "terrane_into_future_witness::take_value_once",
                ),
            )
        }
    }
}
