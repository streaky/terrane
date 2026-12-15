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
enum TerraneMacroError {
    Operand(TerraneError),
    Native(TerraneForeignError),
}
impl From<TerraneError> for TerraneMacroError {
    fn from(error: TerraneError) -> Self {
        Self::Operand(error)
    }
}
impl From<TerraneForeignError> for TerraneMacroError {
    fn from(error: TerraneForeignError) -> Self {
        Self::Native(error)
    }
}
impl TerraneRaised for TerraneMacroError {
    fn raised(self, origin: TerraneSite) -> TerraneError {
        match self {
            Self::Operand(error) => error,
            Self::Native(error) => error.raised(origin),
        }
    }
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
    pub static FUNCTIONS: [&str; 11] = [
        "/app::make-mark",
        "/app::make-count",
        "/app::make-nested",
        "/app::empty-mark",
        "/app::missing-label",
        "/app::macro-value",
        "/app::literal-count",
        "/app::literal-mark",
        "/app::escaped-mark",
        "/app::literal-optional",
        "/app::main",
    ];
    pub static SITES: [Site; 50] = [
        /* terrane-site-row: site 0: /app::make-mark (src/main.trn:10:12-10:38) */
        { Site { function: 0, file: 0, line: 10, column: 12, end_line: 10, end_column: 38 } },
        /* terrane-site-row: site 1: /app::make-count (src/main.trn:12:12-12:37) */
        { Site { function: 1, file: 0, line: 12, column: 12, end_line: 12, end_column: 37 } },
        /* terrane-site-row: site 2: /app::make-nested (src/main.trn:14:12-14:42) */
        { Site { function: 2, file: 0, line: 14, column: 12, end_line: 14, end_column: 42 } },
        /* terrane-site-row: site 3: /app::empty-mark (src/main.trn:16:12-16:46) */
        { Site { function: 3, file: 0, line: 16, column: 12, end_line: 16, end_column: 46 } },
        /* terrane-site-row: site 4: /app::missing-label (src/main.trn:18:5-18:41) */
        { Site { function: 4, file: 0, line: 18, column: 5, end_line: 18, end_column: 41 } },
        /* terrane-site-row: site 5: /app::macro-value (src/main.trn:20:12-20:29) */
        { Site { function: 5, file: 0, line: 20, column: 12, end_line: 20, end_column: 29 } },
        /* terrane-site-row: site 6: /app::literal-count (src/main.trn:22:12-22:39) */
        { Site { function: 6, file: 0, line: 22, column: 12, end_line: 22, end_column: 39 } },
        /* terrane-site-row: site 7: /app::literal-mark (src/main.trn:24:12-24:39) */
        { Site { function: 7, file: 0, line: 24, column: 12, end_line: 24, end_column: 39 } },
        /* terrane-site-row: site 8: /app::escaped-mark (src/main.trn:26:12-26:38) */
        { Site { function: 8, file: 0, line: 26, column: 12, end_line: 26, end_column: 38 } },
        /* terrane-site-row: site 9: /app::literal-optional (src/main.trn:28:12-28:45) */
        { Site { function: 9, file: 0, line: 28, column: 12, end_line: 28, end_column: 45 } },
        /* terrane-site-row: site 10: /app::main (src/main.trn:30:25-30:39) */
        { Site { function: 10, file: 0, line: 30, column: 25, end_line: 30, end_column: 39 } },
        /* terrane-site-row: site 11: /app::main (src/main.trn:30:13-30:40) */
        { Site { function: 10, file: 0, line: 30, column: 13, end_line: 30, end_column: 40 } },
        /* terrane-site-row: site 12: /app::main (src/main.trn:31:27-31:41) */
        { Site { function: 10, file: 0, line: 31, column: 27, end_line: 31, end_column: 41 } },
        /* terrane-site-row: site 13: /app::main (src/main.trn:31:13-31:42) */
        { Site { function: 10, file: 0, line: 31, column: 13, end_line: 31, end_column: 42 } },
        /* terrane-site-row: site 14: /app::main (src/main.trn:32:13-32:40) */
        { Site { function: 10, file: 0, line: 32, column: 13, end_line: 32, end_column: 40 } },
        /* terrane-site-row: site 15: /app::main (src/main.trn:33:13-33:42) */
        { Site { function: 10, file: 0, line: 33, column: 13, end_line: 33, end_column: 42 } },
        /* terrane-site-row: site 16: /app::main (src/main.trn:34:13-34:39) */
        { Site { function: 10, file: 0, line: 34, column: 13, end_line: 34, end_column: 39 } },
        /* terrane-site-row: site 17: /app::main (src/main.trn:35:13-35:39) */
        { Site { function: 10, file: 0, line: 35, column: 13, end_line: 35, end_column: 39 } },
        /* terrane-site-row: site 18: /app::main (src/main.trn:36:13-36:46) */
        { Site { function: 10, file: 0, line: 36, column: 13, end_line: 36, end_column: 46 } },
        /* terrane-site-row: site 19: /app::main (src/main.trn:38:17-38:32) */
        { Site { function: 10, file: 0, line: 38, column: 17, end_line: 38, end_column: 32 } },
        /* terrane-site-row: site 20: /app::main (src/main.trn:42:29-42:44) */
        { Site { function: 10, file: 0, line: 42, column: 29, end_line: 42, end_column: 44 } },
        /* terrane-site-row: site 21: /app::main (src/main.trn:42:17-42:45) */
        { Site { function: 10, file: 0, line: 42, column: 17, end_line: 42, end_column: 45 } },
        /* terrane-site-row: site 22: /app::main (src/main.trn:46:31-46:66) */
        { Site { function: 10, file: 0, line: 46, column: 31, end_line: 46, end_column: 66 } },
        /* terrane-site-row: site 23: /app::main (src/main.trn:46:17-46:67) */
        { Site { function: 10, file: 0, line: 46, column: 17, end_line: 46, end_column: 67 } },
        /* terrane-site-row: site 24: /app::main (src/main.trn:50:17-50:51) */
        { Site { function: 10, file: 0, line: 50, column: 17, end_line: 50, end_column: 51 } },
        /* terrane-site-row: site 25: /app::main (src/main.trn:53:13-53:38) */
        { Site { function: 10, file: 0, line: 53, column: 13, end_line: 53, end_column: 38 } },
        /* terrane-site-row: site 26: /app::main (src/main.trn:54:13-54:32) */
        { Site { function: 10, file: 0, line: 54, column: 13, end_line: 54, end_column: 32 } },
        /* terrane-site-row: site 27: /app::main (src/main.trn:56:32-56:57) */
        { Site { function: 10, file: 0, line: 56, column: 32, end_line: 56, end_column: 57 } },
        /* terrane-site-row: site 28: /app::main (src/main.trn:56:17-56:58) */
        { Site { function: 10, file: 0, line: 56, column: 17, end_line: 56, end_column: 58 } },
        /* terrane-site-row: site 29: /app::main (src/main.trn:59:25-59:39) */
        { Site { function: 10, file: 0, line: 59, column: 25, end_line: 59, end_column: 39 } },
        /* terrane-site-row: site 30: /app::main (src/main.trn:59:13-59:40) */
        { Site { function: 10, file: 0, line: 59, column: 13, end_line: 59, end_column: 40 } },
        /* terrane-site-row: site 31: /app::main (src/main.trn:60:13-60:43) */
        { Site { function: 10, file: 0, line: 60, column: 13, end_line: 60, end_column: 43 } },
        /* terrane-site-row: site 32: /app::main (src/main.trn:61:19-61:32) */
        { Site { function: 10, file: 0, line: 61, column: 19, end_line: 61, end_column: 32 } },
        /* terrane-site-row: site 33: /app::main (src/main.trn:63:17-63:39) */
        { Site { function: 10, file: 0, line: 63, column: 17, end_line: 63, end_column: 39 } },
        /* terrane-site-row: site 34: /app::main (src/main.trn:67:34-67:57) */
        { Site { function: 10, file: 0, line: 67, column: 34, end_line: 67, end_column: 57 } },
        /* terrane-site-row: site 35: /app::main (src/main.trn:67:17-67:57) */
        { Site { function: 10, file: 0, line: 67, column: 17, end_line: 67, end_column: 57 } },
        /* terrane-site-row: site 36: /app::main (src/main.trn:71:41-71:45) */
        { Site { function: 10, file: 0, line: 71, column: 41, end_line: 71, end_column: 45 } },
        /* terrane-site-row: site 37: /app::main (src/main.trn:71:23-71:45) */
        { Site { function: 10, file: 0, line: 71, column: 23, end_line: 71, end_column: 45 } },
        /* terrane-site-row: site 38: /app::main (src/main.trn:75:40-75:63) */
        { Site { function: 10, file: 0, line: 75, column: 40, end_line: 75, end_column: 63 } },
        /* terrane-site-row: site 39: /app::main (src/main.trn:75:23-75:63) */
        { Site { function: 10, file: 0, line: 75, column: 23, end_line: 75, end_column: 63 } },
        /* terrane-site-row: site 40: /app::main (src/main.trn:79:25-79:60) */
        { Site { function: 10, file: 0, line: 79, column: 25, end_line: 79, end_column: 60 } },
        /* terrane-site-row: site 41: /app::main (src/main.trn:84:52-84:66) */
        { Site { function: 10, file: 0, line: 84, column: 52, end_line: 84, end_column: 66 } },
        /* terrane-site-row: site 42: /app::main (src/main.trn:84:29-84:67) */
        { Site { function: 10, file: 0, line: 84, column: 29, end_line: 84, end_column: 67 } },
        /* terrane-site-row: site 43: /app::main (src/main.trn:84:17-84:68) */
        { Site { function: 10, file: 0, line: 84, column: 17, end_line: 84, end_column: 68 } },
        /* terrane-site-row: site 44: /app::main (src/main.trn:88:17-88:53) */
        { Site { function: 10, file: 0, line: 88, column: 17, end_line: 88, end_column: 53 } },
        /* terrane-site-row: site 45: /app::main (src/main.trn:91:15-91:30) */
        { Site { function: 10, file: 0, line: 91, column: 15, end_line: 91, end_column: 30 } },
        /* terrane-site-row: site 46: /app::main (src/main.trn:92:13-92:43) */
        { Site { function: 10, file: 0, line: 92, column: 13, end_line: 92, end_column: 43 } },
        /* terrane-site-row: site 47: /app::main (src/main.trn:95:9-95:19) */
        { Site { function: 10, file: 0, line: 95, column: 9, end_line: 95, end_column: 19 } },
        /* terrane-site-row: site 48: /app::main (src/main.trn:97:13-97:43) */
        { Site { function: 10, file: 0, line: 97, column: 13, end_line: 97, end_column: 43 } },
        /* terrane-site-row: site 49: /app::main (src/main.trn:98:13-98:41) */
        { Site { function: 10, file: 0, line: 98, column: 13, end_line: 98, end_column: 41 } },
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
fn __terrane_uninitialized_binding(
    name: &str,
    path: &str,
    line: usize,
    column: usize,
) -> ! {
    eprintln!(
        "{path}:{line}:{column}: error[T0007]: `{name}` may be read before it is assigned"
    );
    std::process::exit(1);
}
// Source: <terrane>/projected/deps/terrane-recursive-descriptor-witness.trn
// Namespace: deps/terrane-recursive-descriptor-witness
pub use terrane_recursive_descriptor_witness::Count;
pub use terrane_recursive_descriptor_witness::Mark;
pub use terrane_recursive_descriptor_witness::NativeOptions;
pub use terrane_recursive_descriptor_witness::Nested;
pub use terrane_recursive_descriptor_witness::OptionalMark;
pub fn char_code(
    value: String,
) -> Result<terrane_int_support::Int, crate::TerraneForeignError> {
    let value = value
        .parse::<char>()
        .map_err(|_| crate::TerraneForeignError(
            crate::TerraneError::raised_with_message(
                crate::TerraneErrorKind::CoercionError,
                "projected `char` requires exactly one Unicode scalar",
                crate::TERRANE_NO_SITE,
            ),
        ))?;
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| terrane_recursive_descriptor_witness::char_code(
            value,
        )),
    ) {
        Ok(value) => Ok(terrane_int_support::Int::from_u128(value as u128)),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-recursive-descriptor-witness",
                    "terrane_recursive_descriptor_witness::char_code",
                ),
            )
        }
    }
}
pub fn count_value(
    value: Count,
) -> Result<terrane_int_support::Int, crate::TerraneForeignError> {
    let value = value;
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| terrane_recursive_descriptor_witness::count_value(
            value,
        )),
    ) {
        Ok(value) => Ok(terrane_int_support::Int::from(i128::from(value))),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-recursive-descriptor-witness",
                    "terrane_recursive_descriptor_witness::count_value",
                ),
            )
        }
    }
}
pub fn int_value(
    value: terrane_int_support::Int,
) -> Result<terrane_int_support::Int, crate::TerraneForeignError> {
    let value = terrane_int_support::coerce::<i64>(&value)
        .map_err(|error| crate::TerraneForeignError(
            crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
        ))?;
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| terrane_recursive_descriptor_witness::int_value(
            value,
        )),
    ) {
        Ok(value) => Ok(terrane_int_support::Int::from(i128::from(value))),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-recursive-descriptor-witness",
                    "terrane_recursive_descriptor_witness::int_value",
                ),
            )
        }
    }
}
pub fn mark_code(
    value: Mark,
) -> Result<terrane_int_support::Int, crate::TerraneForeignError> {
    let value = value;
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| terrane_recursive_descriptor_witness::mark_code(
            value,
        )),
    ) {
        Ok(value) => Ok(terrane_int_support::Int::from_u128(value as u128)),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-recursive-descriptor-witness",
                    "terrane_recursive_descriptor_witness::mark_code",
                ),
            )
        }
    }
}
pub fn mark_or_zero(
    value: OptionalMark,
) -> Result<terrane_int_support::Int, crate::TerraneForeignError> {
    let value = value;
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| terrane_recursive_descriptor_witness::mark_or_zero(
            value,
        )),
    ) {
        Ok(value) => Ok(terrane_int_support::Int::from_u128(value as u128)),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-recursive-descriptor-witness",
                    "terrane_recursive_descriptor_witness::mark_or_zero",
                ),
            )
        }
    }
}
pub fn native_options() -> Result<NativeOptions, crate::TerraneForeignError> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| terrane_recursive_descriptor_witness::native_options()),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-recursive-descriptor-witness",
                    "terrane_recursive_descriptor_witness::native_options",
                ),
            )
        }
    }
}
pub fn native_options_mark(
    value: &NativeOptions,
) -> Result<terrane_int_support::Int, crate::TerraneForeignError> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| terrane_recursive_descriptor_witness::native_options_mark(
            value,
        )),
    ) {
        Ok(value) => Ok(terrane_int_support::Int::from_u128(value as u128)),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-recursive-descriptor-witness",
                    "terrane_recursive_descriptor_witness::native_options_mark",
                ),
            )
        }
    }
}
pub fn native_options_status(
    value: &NativeOptions,
) -> Result<terrane_int_support::Int, crate::TerraneForeignError> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| terrane_recursive_descriptor_witness::native_options_status(
            value,
        )),
    ) {
        Ok(value) => Ok(terrane_int_support::Int::from(i128::from(value))),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-recursive-descriptor-witness",
                    "terrane_recursive_descriptor_witness::native_options_status",
                ),
            )
        }
    }
}
pub fn nested_count(
    value: Nested,
) -> Result<terrane_int_support::Int, crate::TerraneForeignError> {
    let value = value;
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| terrane_recursive_descriptor_witness::nested_count(
            value,
        )),
    ) {
        Ok(value) => Ok(terrane_int_support::Int::from_u128(value as u128)),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-recursive-descriptor-witness",
                    "terrane_recursive_descriptor_witness::nested_count",
                ),
            )
        }
    }
}
// Source: <terrane>/projected/deps/terrane-recursive-descriptor-witness/macros.trn
// Namespace: deps/terrane-recursive-descriptor-witness/macros
