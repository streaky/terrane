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
    pub static FUNCTIONS: [&str; 9] = [
        "/app::right",
        "/app::left",
        "/app::named-left",
        "/app::named-right",
        "/app::quotient",
        "/app::remainder",
        "/app::combined",
        "/app::mapped",
        "/app::main",
    ];
    pub static SITES: [Site; 30] = [
        /* terrane-site-row: site 0: /app::right (case.trn:8:12-8:26) */
        { Site { function: 0, file: 0, line: 8, column: 12, end_line: 8, end_column: 26 } },
        /* terrane-site-row: site 1: /app::left (case.trn:11:12-11:26) */
        { Site { function: 1, file: 0, line: 11, column: 12, end_line: 11, end_column: 26 } },
        /* terrane-site-row: site 2: /app::named-left (case.trn:14:13-14:36) */
        { Site { function: 2, file: 0, line: 14, column: 13, end_line: 14, end_column: 36 } },
        /* terrane-site-row: site 3: /app::named-right (case.trn:17:13-17:37) */
        { Site { function: 3, file: 0, line: 17, column: 13, end_line: 17, end_column: 37 } },
        /* terrane-site-row: site 4: /app::quotient (case.trn:20:13-20:34) */
        { Site { function: 4, file: 0, line: 20, column: 13, end_line: 20, end_column: 34 } },
        /* terrane-site-row: site 5: /app::remainder (case.trn:23:13-23:37) */
        { Site { function: 5, file: 0, line: 23, column: 13, end_line: 23, end_column: 37 } },
        /* terrane-site-row: site 6: /app::combined (case.trn:26:13-26:35) */
        { Site { function: 6, file: 0, line: 26, column: 13, end_line: 26, end_column: 35 } },
        /* terrane-site-row: site 7: /app::mapped (case.trn:32:20-32:33) */
        { Site { function: 7, file: 0, line: 32, column: 20, end_line: 32, end_column: 33 } },
        /* terrane-site-row: site 8: /app::mapped (case.trn:30:39-32:34) */
        { Site { function: 7, file: 0, line: 30, column: 39, end_line: 32, end_column: 34 } },
        /* terrane-site-row: site 9: /app::mapped (case.trn:34:19-34:20) */
        { Site { function: 7, file: 0, line: 34, column: 19, end_line: 34, end_column: 20 } },
        /* terrane-site-row: site 10: /app::mapped (case.trn:34:12-34:21) */
        { Site { function: 7, file: 0, line: 34, column: 12, end_line: 34, end_column: 21 } },
        /* terrane-site-row: site 11: /app::mapped (case.trn:34:35-34:36) */
        { Site { function: 7, file: 0, line: 34, column: 35, end_line: 34, end_column: 36 } },
        /* terrane-site-row: site 12: /app::mapped (case.trn:34:28-34:37) */
        { Site { function: 7, file: 0, line: 34, column: 28, end_line: 34, end_column: 37 } },
        /* terrane-site-row: site 13: /app::main (case.trn:38:17-38:29) */
        { Site { function: 8, file: 0, line: 38, column: 17, end_line: 38, end_column: 29 } },
        /* terrane-site-row: site 14: /app::main (case.trn:42:17-42:35) */
        { Site { function: 8, file: 0, line: 42, column: 17, end_line: 42, end_column: 35 } },
        /* terrane-site-row: site 15: /app::main (case.trn:46:17-46:28) */
        { Site { function: 8, file: 0, line: 46, column: 17, end_line: 46, end_column: 28 } },
        /* terrane-site-row: site 16: /app::main (case.trn:50:17-50:34) */
        { Site { function: 8, file: 0, line: 50, column: 17, end_line: 50, end_column: 34 } },
        /* terrane-site-row: site 17: /app::main (case.trn:54:9-54:18) */
        { Site { function: 8, file: 0, line: 54, column: 9, end_line: 54, end_column: 18 } },
        /* terrane-site-row: site 18: /app::main (case.trn:55:9-55:19) */
        { Site { function: 8, file: 0, line: 55, column: 9, end_line: 55, end_column: 19 } },
        /* terrane-site-row: site 19: /app::main (case.trn:59:17-59:32) */
        { Site { function: 8, file: 0, line: 59, column: 17, end_line: 59, end_column: 32 } },
        /* terrane-site-row: site 20: /app::main (case.trn:63:17-63:33) */
        { Site { function: 8, file: 0, line: 63, column: 17, end_line: 63, end_column: 33 } },
        /* terrane-site-row: site 21: /app::main (case.trn:67:17-67:32) */
        { Site { function: 8, file: 0, line: 67, column: 17, end_line: 67, end_column: 32 } },
        /* terrane-site-row: site 22: /app::main (case.trn:74:21-74:37) */
        { Site { function: 8, file: 0, line: 74, column: 21, end_line: 74, end_column: 37 } },
        /* terrane-site-row: site 23: /app::main (case.trn:74:13-74:47) */
        { Site { function: 8, file: 0, line: 74, column: 13, end_line: 74, end_column: 47 } },
        /* terrane-site-row: site 24: /app::main (case.trn:75:27-75:50) */
        { Site { function: 8, file: 0, line: 75, column: 27, end_line: 75, end_column: 50 } },
        /* terrane-site-row: site 25: /app::main (case.trn:75:13-75:60) */
        { Site { function: 8, file: 0, line: 75, column: 13, end_line: 75, end_column: 60 } },
        /* terrane-site-row: site 26: /app::main (case.trn:77:17-77:33) */
        { Site { function: 8, file: 0, line: 77, column: 17, end_line: 77, end_column: 33 } },
        /* terrane-site-row: site 27: /app::main (case.trn:81:17-81:40) */
        { Site { function: 8, file: 0, line: 81, column: 17, end_line: 81, end_column: 40 } },
        /* terrane-site-row: site 28: /app::main (case.trn:84:13-84:29) */
        { Site { function: 8, file: 0, line: 84, column: 13, end_line: 84, end_column: 29 } },
        /* terrane-site-row: site 29: /app::main (case.trn:85:13-85:37) */
        { Site { function: 8, file: 0, line: 85, column: 13, end_line: 85, end_column: 37 } },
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
// Source: core/modifiers.trn
// Namespace: core/modifiers
#[derive(Clone)]
pub struct Modifier {
    pub operation: String,
    pub targets: terrane_collection_support::List<String>,
    pub structural: bool,
    pub repeatable: bool,
}
impl Modifier {
    pub fn terrane_construct() -> Self {
        Self {
            operation: String::new(),
            targets: terrane_collection_support::List::<
                String,
            >::new(vec![String::from("binding")]),
            structural: false,
            repeatable: false,
        }
    }
}
#[derive(Clone)]
pub struct ScopedAccess {}
impl ScopedAccess {
    pub fn terrane_construct() -> Self {
        Self {}
    }
}
#[derive(Clone)]
pub struct PipelineSequential {}
impl PipelineSequential {
    pub fn terrane_construct() -> Self {
        Self {}
    }
}
#[derive(Clone)]
pub struct InterpolationRenderer {
    pub key: String,
}
impl InterpolationRenderer {
    pub fn terrane_construct() -> Self {
        Self { key: String::new() }
    }
}
// Source: core/annotations.trn
// Namespace: core/annotations
#[derive(Clone)]
pub struct Annotation {
    pub targets: terrane_collection_support::List<AnnotationTarget>,
    pub repeatable: bool,
}
impl Annotation {
    pub fn terrane_construct() -> Self {
        Self {
            targets: terrane_collection_support::List::<
                AnnotationTarget,
            >::new(Vec::new()),
            repeatable: false,
        }
    }
}
#[derive(Clone)]
pub enum AnnotationTarget {
    Class,
    Callable,
    Parameter,
    Field,
}
#[derive(Clone)]
pub struct Descriptor {}
impl Descriptor {
    pub fn terrane_construct() -> Self {
        Self {}
    }
}
