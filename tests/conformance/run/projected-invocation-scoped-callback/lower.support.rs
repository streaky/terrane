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
    pub static FILES: [&str; 2] = ["src/label.trn", "src/main.trn"];
    pub static FUNCTIONS: [&str; 31] = [
        "/app::exact-label",
        "/app::exact-nested",
        "/app::exact-typed",
        "/app::exact-recursive",
        "/app::exact-wrapped-binding",
        "/app::exact-ping",
        "/app::exact-pong",
        "/app::exact-inner-label",
        "/app::exact-outer-group",
        "/app::exact-reassign-helper-then-producer",
        "/app::exact-reassign-reverse",
        "/app::exact-reassign-conditional",
        "/app::exact-reassign-alias",
        "/app::exact-bound-wrapped",
        "/app::exact-mixed-branch",
        "/app::exact-helper-aggregate",
        "/app::exact-branch",
        "/app::exact-aggregate",
        "/app::direct",
        "/app::helper",
        "/app::through-helper",
        "/app::nested",
        "/app::branch",
        "/app::aggregate",
        "/app::borrowed-title",
        "/app::boot",
        "/app::update",
        "/app::update-exact",
        "/app::application-view",
        "/app::reset",
        "/app::main",
    ];
    pub static SITES: [Site; 92] = [
        /* terrane-site-row: site 0: /app::exact-label (src/label.trn:6:12-6:33) */
        { Site { function: 0, file: 0, line: 6, column: 12, end_line: 6, end_column: 33 } },
        /* terrane-site-row: site 1: /app::exact-nested (src/main.trn:11:13-11:34) */
        { Site { function: 1, file: 1, line: 11, column: 13, end_line: 11, end_column: 34 } },
        /* terrane-site-row: site 2: /app::exact-nested (src/main.trn:12:14-12:36) */
        { Site { function: 1, file: 1, line: 12, column: 14, end_line: 12, end_column: 36 } },
        /* terrane-site-row: site 3: /app::exact-nested (src/main.trn:13:12-13:41) */
        { Site { function: 1, file: 1, line: 13, column: 12, end_line: 13, end_column: 41 } },
        /* terrane-site-row: site 4: /app::exact-typed (src/main.trn:16:12-16:33) */
        { Site { function: 2, file: 1, line: 16, column: 12, end_line: 16, end_column: 33 } },
        /* terrane-site-row: site 5: /app::exact-recursive (src/main.trn:21:13-21:34) */
        { Site { function: 3, file: 1, line: 21, column: 13, end_line: 21, end_column: 34 } },
        /* terrane-site-row: site 6: /app::exact-wrapped-binding (src/main.trn:25:13-25:34) */
        { Site { function: 4, file: 1, line: 25, column: 13, end_line: 25, end_column: 34 } },
        /* terrane-site-row: site 7: /app::exact-wrapped-binding (src/main.trn:26:12-26:39) */
        { Site { function: 4, file: 1, line: 26, column: 12, end_line: 26, end_column: 39 } },
        /* terrane-site-row: site 8: /app::exact-ping (src/main.trn:31:12-31:33) */
        { Site { function: 5, file: 1, line: 31, column: 12, end_line: 31, end_column: 33 } },
        /* terrane-site-row: site 9: /app::exact-pong (src/main.trn:36:12-36:33) */
        { Site { function: 6, file: 1, line: 36, column: 12, end_line: 36, end_column: 33 } },
        /* terrane-site-row: site 10: /app::exact-inner-label (src/main.trn:39:12-39:33) */
        { Site { function: 7, file: 1, line: 39, column: 12, end_line: 39, end_column: 33 } },
        /* terrane-site-row: site 11: /app::exact-outer-group (src/main.trn:42:12-42:60) */
        { Site { function: 8, file: 1, line: 42, column: 12, end_line: 42, end_column: 60 } },
        /* terrane-site-row: site 12: /app::exact-reassign-helper-then-producer (src/main.trn:50:13-50:34) */
        { Site { function: 9, file: 1, line: 50, column: 13, end_line: 50, end_column: 34 } },
        /* terrane-site-row: site 13: /app::exact-reassign-reverse (src/main.trn:54:13-54:34) */
        { Site { function: 10, file: 1, line: 54, column: 13, end_line: 54, end_column: 34 } },
        /* terrane-site-row: site 14: /app::exact-reassign-conditional (src/main.trn:59:13-59:34) */
        { Site { function: 11, file: 1, line: 59, column: 13, end_line: 59, end_column: 34 } },
        /* terrane-site-row: site 15: /app::exact-reassign-alias (src/main.trn:65:13-65:34) */
        { Site { function: 12, file: 1, line: 65, column: 13, end_line: 65, end_column: 34 } },
        /* terrane-site-row: site 16: /app::exact-bound-wrapped (src/main.trn:72:12-72:39) */
        { Site { function: 13, file: 1, line: 72, column: 12, end_line: 72, end_column: 39 } },
        /* terrane-site-row: site 17: /app::exact-mixed-branch (src/main.trn:78:12-78:33) */
        { Site { function: 14, file: 1, line: 78, column: 12, end_line: 78, end_column: 33 } },
        /* terrane-site-row: site 18: /app::exact-helper-aggregate (src/main.trn:83:23-83:44) */
        { Site { function: 15, file: 1, line: 83, column: 23, end_line: 83, end_column: 44 } },
        /* terrane-site-row: site 19: /app::exact-helper-aggregate (src/main.trn:84:12-84:34) */
        { Site { function: 15, file: 1, line: 84, column: 12, end_line: 84, end_column: 34 } },
        /* terrane-site-row: site 20: /app::exact-branch (src/main.trn:88:24-88:45) */
        { Site { function: 16, file: 1, line: 88, column: 24, end_line: 88, end_column: 45 } },
        /* terrane-site-row: site 21: /app::exact-branch (src/main.trn:89:16-89:50) */
        { Site { function: 16, file: 1, line: 89, column: 16, end_line: 89, end_column: 50 } },
        /* terrane-site-row: site 22: /app::exact-branch (src/main.trn:90:27-90:49) */
        { Site { function: 16, file: 1, line: 90, column: 27, end_line: 90, end_column: 49 } },
        /* terrane-site-row: site 23: /app::exact-branch (src/main.trn:91:12-91:54) */
        { Site { function: 16, file: 1, line: 91, column: 12, end_line: 91, end_column: 54 } },
        /* terrane-site-row: site 24: /app::exact-aggregate (src/main.trn:94:23-94:44) */
        { Site { function: 17, file: 1, line: 94, column: 23, end_line: 94, end_column: 44 } },
        /* terrane-site-row: site 25: /app::exact-aggregate (src/main.trn:95:23-95:44) */
        { Site { function: 17, file: 1, line: 95, column: 23, end_line: 95, end_column: 44 } },
        /* terrane-site-row: site 26: /app::exact-aggregate (src/main.trn:96:12-96:34) */
        { Site { function: 17, file: 1, line: 96, column: 12, end_line: 96, end_column: 34 } },
        /* terrane-site-row: site 27: /app::direct (src/main.trn:99:19-99:28) */
        { Site { function: 18, file: 1, line: 99, column: 19, end_line: 99, end_column: 28 } },
        /* terrane-site-row: site 28: /app::direct (src/main.trn:99:12-99:28) */
        { Site { function: 18, file: 1, line: 99, column: 12, end_line: 99, end_column: 28 } },
        /* terrane-site-row: site 29: /app::helper (src/main.trn:102:12-102:24) */
        { Site { function: 19, file: 1, line: 102, column: 12, end_line: 102, end_column: 24 } },
        /* terrane-site-row: site 30: /app::through-helper (src/main.trn:105:20-105:29) */
        { Site { function: 20, file: 1, line: 105, column: 20, end_line: 105, end_column: 29 } },
        /* terrane-site-row: site 31: /app::nested (src/main.trn:108:34-108:43) */
        { Site { function: 21, file: 1, line: 108, column: 34, end_line: 108, end_column: 43 } },
        /* terrane-site-row: site 32: /app::nested (src/main.trn:108:26-108:43) */
        { Site { function: 21, file: 1, line: 108, column: 26, end_line: 108, end_column: 43 } },
        /* terrane-site-row: site 33: /app::nested (src/main.trn:108:12-108:44) */
        { Site { function: 21, file: 1, line: 108, column: 12, end_line: 108, end_column: 44 } },
        /* terrane-site-row: site 34: /app::branch (src/main.trn:112:37-112:46) */
        { Site { function: 22, file: 1, line: 112, column: 37, end_line: 112, end_column: 46 } },
        /* terrane-site-row: site 35: /app::branch (src/main.trn:112:30-112:46) */
        { Site { function: 22, file: 1, line: 112, column: 30, end_line: 112, end_column: 46 } },
        /* terrane-site-row: site 36: /app::branch (src/main.trn:112:16-112:47) */
        { Site { function: 22, file: 1, line: 112, column: 16, end_line: 112, end_column: 47 } },
        /* terrane-site-row: site 37: /app::branch (src/main.trn:113:34-113:43) */
        { Site { function: 22, file: 1, line: 113, column: 34, end_line: 113, end_column: 43 } },
        /* terrane-site-row: site 38: /app::branch (src/main.trn:113:26-113:43) */
        { Site { function: 22, file: 1, line: 113, column: 26, end_line: 113, end_column: 43 } },
        /* terrane-site-row: site 39: /app::branch (src/main.trn:113:12-113:44) */
        { Site { function: 22, file: 1, line: 113, column: 12, end_line: 113, end_column: 44 } },
        /* terrane-site-row: site 40: /app::aggregate (src/main.trn:117:37-117:52) */
        { Site { function: 23, file: 1, line: 117, column: 37, end_line: 117, end_column: 52 } },
        /* terrane-site-row: site 41: /app::aggregate (src/main.trn:117:23-117:53) */
        { Site { function: 23, file: 1, line: 117, column: 23, end_line: 117, end_column: 53 } },
        /* terrane-site-row: site 42: /app::aggregate (src/main.trn:118:37-118:52) */
        { Site { function: 23, file: 1, line: 118, column: 37, end_line: 118, end_column: 52 } },
        /* terrane-site-row: site 43: /app::aggregate (src/main.trn:118:23-118:53) */
        { Site { function: 23, file: 1, line: 118, column: 23, end_line: 118, end_column: 53 } },
        /* terrane-site-row: site 44: /app::aggregate (src/main.trn:119:37-119:52) */
        { Site { function: 23, file: 1, line: 119, column: 37, end_line: 119, end_column: 52 } },
        /* terrane-site-row: site 45: /app::aggregate (src/main.trn:119:23-119:53) */
        { Site { function: 23, file: 1, line: 119, column: 23, end_line: 119, end_column: 53 } },
        /* terrane-site-row: site 46: /app::aggregate (src/main.trn:120:26-120:39) */
        { Site { function: 23, file: 1, line: 120, column: 26, end_line: 120, end_column: 39 } },
        /* terrane-site-row: site 47: /app::aggregate (src/main.trn:120:12-120:40) */
        { Site { function: 23, file: 1, line: 120, column: 12, end_line: 120, end_column: 40 } },
        /* terrane-site-row: site 48: /app::borrowed-title (src/main.trn:127:12-127:33) */
        { Site { function: 24, file: 1, line: 127, column: 12, end_line: 127, end_column: 33 } },
        /* terrane-site-row: site 49: /app::boot (src/main.trn:130:12-130:35) */
        { Site { function: 25, file: 1, line: 130, column: 12, end_line: 130, end_column: 35 } },
        /* terrane-site-row: site 50: /app::update (src/main.trn:134:9-134:20) */
        { Site { function: 26, file: 1, line: 134, column: 9, end_line: 134, end_column: 20 } },
        /* terrane-site-row: site 51: /app::update-exact (src/main.trn:138:9-138:20) */
        { Site { function: 27, file: 1, line: 138, column: 9, end_line: 138, end_column: 20 } },
        /* terrane-site-row: site 52: /app::application-view (src/main.trn:141:12-141:38) */
        { Site { function: 28, file: 1, line: 141, column: 12, end_line: 141, end_column: 38 } },
        /* terrane-site-row: site 53: /app::reset (src/main.trn:147:5-147:17) */
        { Site { function: 29, file: 1, line: 147, column: 5, end_line: 147, end_column: 17 } },
        /* terrane-site-row: site 54: /app::main (src/main.trn:152:52-152:58) */
        { Site { function: 30, file: 1, line: 152, column: 52, end_line: 152, end_column: 58 } },
        /* terrane-site-row: site 55: /app::main (src/main.trn:152:13-152:58) */
        { Site { function: 30, file: 1, line: 152, column: 13, end_line: 152, end_column: 58 } },
        /* terrane-site-row: site 56: /app::main (src/main.trn:153:13-153:62) */
        { Site { function: 30, file: 1, line: 153, column: 13, end_line: 153, end_column: 62 } },
        /* terrane-site-row: site 57: /app::main (src/main.trn:154:13-154:68) */
        { Site { function: 30, file: 1, line: 154, column: 13, end_line: 154, end_column: 68 } },
        /* terrane-site-row: site 58: /app::main (src/main.trn:155:36-155:42) */
        { Site { function: 30, file: 1, line: 155, column: 36, end_line: 155, end_column: 42 } },
        /* terrane-site-row: site 59: /app::main (src/main.trn:155:13-155:42) */
        { Site { function: 30, file: 1, line: 155, column: 13, end_line: 155, end_column: 42 } },
        /* terrane-site-row: site 60: /app::main (src/main.trn:156:13-156:69) */
        { Site { function: 30, file: 1, line: 156, column: 13, end_line: 156, end_column: 69 } },
        /* terrane-site-row: site 61: /app::main (src/main.trn:157:13-157:69) */
        { Site { function: 30, file: 1, line: 157, column: 13, end_line: 157, end_column: 69 } },
        /* terrane-site-row: site 62: /app::main (src/main.trn:158:13-158:72) */
        { Site { function: 30, file: 1, line: 158, column: 13, end_line: 158, end_column: 72 } },
        /* terrane-site-row: site 63: /app::main (src/main.trn:159:13-159:72) */
        { Site { function: 30, file: 1, line: 159, column: 13, end_line: 159, end_column: 72 } },
        /* terrane-site-row: site 64: /app::main (src/main.trn:160:13-160:78) */
        { Site { function: 30, file: 1, line: 160, column: 13, end_line: 160, end_column: 78 } },
        /* terrane-site-row: site 65: /app::main (src/main.trn:161:13-161:67) */
        { Site { function: 30, file: 1, line: 161, column: 13, end_line: 161, end_column: 67 } },
        /* terrane-site-row: site 66: /app::main (src/main.trn:162:13-162:74) */
        { Site { function: 30, file: 1, line: 162, column: 13, end_line: 162, end_column: 74 } },
        /* terrane-site-row: site 67: /app::main (src/main.trn:163:13-163:80) */
        { Site { function: 30, file: 1, line: 163, column: 13, end_line: 163, end_column: 80 } },
        /* terrane-site-row: site 68: /app::main (src/main.trn:164:13-164:76) */
        { Site { function: 30, file: 1, line: 164, column: 13, end_line: 164, end_column: 76 } },
        /* terrane-site-row: site 69: /app::main (src/main.trn:165:13-165:75) */
        { Site { function: 30, file: 1, line: 165, column: 13, end_line: 165, end_column: 75 } },
        /* terrane-site-row: site 70: /app::main (src/main.trn:166:13-166:79) */
        { Site { function: 30, file: 1, line: 166, column: 13, end_line: 166, end_column: 79 } },
        /* terrane-site-row: site 71: /app::main (src/main.trn:167:13-167:92) */
        { Site { function: 30, file: 1, line: 167, column: 13, end_line: 167, end_column: 92 } },
        /* terrane-site-row: site 72: /app::main (src/main.trn:168:13-168:79) */
        { Site { function: 30, file: 1, line: 168, column: 13, end_line: 168, end_column: 79 } },
        /* terrane-site-row: site 73: /app::main (src/main.trn:169:13-169:83) */
        { Site { function: 30, file: 1, line: 169, column: 13, end_line: 169, end_column: 83 } },
        /* terrane-site-row: site 74: /app::main (src/main.trn:170:13-170:77) */
        { Site { function: 30, file: 1, line: 170, column: 13, end_line: 170, end_column: 77 } },
        /* terrane-site-row: site 75: /app::main (src/main.trn:173:23-173:37) */
        { Site { function: 30, file: 1, line: 173, column: 23, end_line: 173, end_column: 37 } },
        /* terrane-site-row: site 76: /app::main (src/main.trn:173:16-173:37) */
        { Site { function: 30, file: 1, line: 173, column: 16, end_line: 173, end_column: 37 } },
        /* terrane-site-row: site 77: /app::main (src/main.trn:174:52-174:60) */
        { Site { function: 30, file: 1, line: 174, column: 52, end_line: 174, end_column: 60 } },
        /* terrane-site-row: site 78: /app::main (src/main.trn:174:13-174:60) */
        { Site { function: 30, file: 1, line: 174, column: 13, end_line: 174, end_column: 60 } },
        /* terrane-site-row: site 79: /app::main (src/main.trn:175:52-175:66) */
        { Site { function: 30, file: 1, line: 175, column: 52, end_line: 175, end_column: 66 } },
        /* terrane-site-row: site 80: /app::main (src/main.trn:175:13-175:66) */
        { Site { function: 30, file: 1, line: 175, column: 13, end_line: 175, end_column: 66 } },
        /* terrane-site-row: site 81: /app::main (src/main.trn:176:52-176:58) */
        { Site { function: 30, file: 1, line: 176, column: 52, end_line: 176, end_column: 58 } },
        /* terrane-site-row: site 82: /app::main (src/main.trn:176:13-176:58) */
        { Site { function: 30, file: 1, line: 176, column: 13, end_line: 176, end_column: 58 } },
        /* terrane-site-row: site 83: /app::main (src/main.trn:177:52-177:58) */
        { Site { function: 30, file: 1, line: 177, column: 52, end_line: 177, end_column: 58 } },
        /* terrane-site-row: site 84: /app::main (src/main.trn:177:13-177:58) */
        { Site { function: 30, file: 1, line: 177, column: 13, end_line: 177, end_column: 58 } },
        /* terrane-site-row: site 85: /app::main (src/main.trn:179:51-179:57) */
        { Site { function: 30, file: 1, line: 179, column: 51, end_line: 179, end_column: 57 } },
        /* terrane-site-row: site 86: /app::main (src/main.trn:179:13-179:57) */
        { Site { function: 30, file: 1, line: 179, column: 13, end_line: 179, end_column: 57 } },
        /* terrane-site-row: site 87: /app::main (src/main.trn:181:52-181:61) */
        { Site { function: 30, file: 1, line: 181, column: 52, end_line: 181, end_column: 61 } },
        /* terrane-site-row: site 88: /app::main (src/main.trn:181:13-181:61) */
        { Site { function: 30, file: 1, line: 181, column: 13, end_line: 181, end_column: 61 } },
        /* terrane-site-row: site 89: /app::main (src/main.trn:183:13-183:48) */
        { Site { function: 30, file: 1, line: 183, column: 13, end_line: 183, end_column: 48 } },
        /* terrane-site-row: site 90: /app::main (src/main.trn:184:13-184:79) */
        { Site { function: 30, file: 1, line: 184, column: 13, end_line: 184, end_column: 79 } },
        /* terrane-site-row: site 91: /app::main (src/main.trn:185:13-185:85) */
        { Site { function: 30, file: 1, line: 185, column: 13, end_line: 185, end_column: 85 } },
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
// Source: <terrane>/projected/deps/witness.trn
// Namespace: deps/witness
pub trait ApplicationProtocol: Send {
    fn clone_box(&self) -> Box<dyn ApplicationProtocol>;
    fn separate_box(&self) -> Box<dyn ApplicationProtocol>;
    fn title(&self) -> String;
}
impl Clone for Box<dyn ApplicationProtocol> {
    fn clone(&self) -> Self {
        ApplicationProtocol::clone_box(&**self)
    }
}
pub struct Application(Box<dyn ApplicationProtocol>);
impl Clone for Application {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl Application {
    pub fn title(&self) -> String {
        self.0.title()
    }
}
impl witness::Application for Application {
    fn title(&self) -> String {
        <Application>::title(&*self)
    }
}
pub use witness::BorrowedButton;
pub use witness::BorrowedGroup;
pub use witness::BorrowedLabel;
pub use witness::BorrowedValue;
pub use witness::Button;
pub use witness::Label;
pub use witness::MutableState;
pub use witness::Row;
pub use witness::Widget;
pub fn terrane_static_trn_4d757461626c655374617465_new(
    value: String,
) -> Result<MutableState, crate::TerraneForeignError> {
    let value = value;
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::MutableState::new(value)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-invocation-scoped-witness",
                    "witness::MutableState",
                ),
            )
        }
    }
}
pub fn borrowed_button<'view>(
    value: &'view String,
) -> Result<witness::BorrowedButton<'view>, crate::TerraneForeignError> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::borrowed_button(value)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-invocation-scoped-witness",
                    "witness::borrowed_button",
                ),
            )
        }
    }
}
pub fn borrowed_button_group<'view>(
    button_value: witness::BorrowedButton<'view>,
) -> Result<witness::BorrowedGroup<'view>, crate::TerraneForeignError> {
    let button_value = button_value;
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::borrowed_button_group(button_value)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-invocation-scoped-witness",
                    "witness::borrowed_button_group",
                ),
            )
        }
    }
}
pub fn borrowed_group<'view>(
    label_value: witness::BorrowedLabel<'view>,
    button_value: witness::BorrowedButton<'view>,
) -> Result<witness::BorrowedGroup<'view>, crate::TerraneForeignError> {
    let label_value = label_value;
    let button_value = button_value;
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::borrowed_group(
            label_value,
            button_value,
        )),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-invocation-scoped-witness",
                    "witness::borrowed_group",
                ),
            )
        }
    }
}
pub fn borrowed_label<'view>(
    value: &'view String,
) -> Result<witness::BorrowedLabel<'view>, crate::TerraneForeignError> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::borrowed_label(value)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-invocation-scoped-witness",
                    "witness::borrowed_label",
                ),
            )
        }
    }
}
pub fn borrowed_label_group<'view>(
    label_value: witness::BorrowedLabel<'view>,
) -> Result<witness::BorrowedGroup<'view>, crate::TerraneForeignError> {
    let label_value = label_value;
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::borrowed_label_group(label_value)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-invocation-scoped-witness",
                    "witness::borrowed_label_group",
                ),
            )
        }
    }
}
pub fn borrowed_row<'view>(
    children: terrane_collection_support::List<witness::BorrowedLabel<'view>>,
) -> Result<witness::BorrowedGroup<'view>, crate::TerraneForeignError> {
    let children = children.into_unique_vec();
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::borrowed_row(children)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-invocation-scoped-witness",
                    "witness::borrowed_row",
                ),
            )
        }
    }
}
pub fn borrowed_value<'view>(
    value: &'view String,
) -> Result<
    witness::BorrowedValue<'view, std::string::String>,
    crate::TerraneForeignError,
> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::borrowed_value(value)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-invocation-scoped-witness",
                    "witness::borrowed_value",
                ),
            )
        }
    }
}
pub fn button(
    value: terrane_int_support::Int,
) -> Result<Button, crate::TerraneForeignError> {
    let value = terrane_int_support::coerce::<i64>(&value)
        .map_err(|error| crate::TerraneForeignError(
            crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
        ))?;
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::button(value)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-invocation-scoped-witness",
                    "witness::button",
                ),
            )
        }
    }
}
pub fn label(
    value: terrane_int_support::Int,
) -> Result<Label, crate::TerraneForeignError> {
    let value = terrane_int_support::coerce::<i64>(&value)
        .map_err(|error| crate::TerraneForeignError(
            crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
        ))?;
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::label(value)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-invocation-scoped-witness",
                    "witness::label",
                ),
            )
        }
    }
}
pub fn launch<
    TerraneBoxed0: witness::Application + 'static,
    Render: 'static + core::marker::Send + core::marker::Sync
        + for<'view> std::ops::Fn(
            &'view std::string::String,
        ) -> witness::BorrowedLabel<'view>,
>(
    application: TerraneBoxed0,
    render: Render,
) -> Result<terrane_int_support::Int, crate::TerraneForeignError> {
    let application = std::boxed::Box::new(application);
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::launch(application, render)),
    ) {
        Ok(value) => Ok(terrane_int_support::Int::from(i128::from(value))),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-invocation-scoped-witness",
                    "witness::launch",
                ),
            )
        }
    }
}
pub fn mutable_state_label<'view>(
    state: &'view MutableState,
) -> Result<witness::BorrowedLabel<'view>, crate::TerraneForeignError> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::mutable_state_label(state)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-invocation-scoped-witness",
                    "witness::mutable_state_label",
                ),
            )
        }
    }
}
pub fn reset_trace() -> Result<(), crate::TerraneForeignError> {
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::reset_trace()),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-invocation-scoped-witness",
                    "witness::reset_trace",
                ),
            )
        }
    }
}
pub fn row(
    children: terrane_collection_support::List<Widget>,
) -> Result<Row, crate::TerraneForeignError> {
    let children = children.into_vec();
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::row(children)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-invocation-scoped-witness",
                    "witness::row",
                ),
            )
        }
    }
}
pub fn traced_label(
    value: terrane_int_support::Int,
) -> Result<Label, crate::TerraneForeignError> {
    let value = terrane_int_support::coerce::<i64>(&value)
        .map_err(|error| crate::TerraneForeignError(
            crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
        ))?;
    match std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| witness::traced_label(value)),
    ) {
        Ok(value) => Ok(value),
        Err(payload) => {
            Err(
                crate::__terrane_dependency_panic(
                    payload,
                    "terrane-invocation-scoped-witness",
                    "witness::traced_label",
                ),
            )
        }
    }
}
