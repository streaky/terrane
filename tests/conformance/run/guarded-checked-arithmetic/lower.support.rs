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
    pub static FUNCTIONS: [&str; 12] = [
        "/guarded-checked-arithmetic::transition",
        "/guarded-checked-arithmetic::transition-uint8",
        "/guarded-checked-arithmetic::transition-then",
        "/guarded-checked-arithmetic::transition-remainder",
        "/guarded-checked-arithmetic::transition-negative-coefficient",
        "/guarded-checked-arithmetic::transition-int64",
        "/guarded-checked-arithmetic::transition-int128",
        "/guarded-checked-arithmetic::both-affine",
        "/guarded-checked-arithmetic::nested-conditional",
        "/guarded-checked-arithmetic::positive-lower-bound",
        "/guarded-checked-arithmetic::global-condition",
        "/guarded-checked-arithmetic::main",
    ];
    pub static SITES: [Site; 41] = [
        /* terrane-site-row: site 0: /guarded-checked-arithmetic::transition (case.trn:10:13-10:22) */
        { Site { function: 0, file: 0, line: 10, column: 13, end_line: 10, end_column: 22 } },
        /* terrane-site-row: site 1: /guarded-checked-arithmetic::transition (case.trn:12:13-12:22) */
        { Site { function: 0, file: 0, line: 12, column: 13, end_line: 12, end_column: 22 } },
        /* terrane-site-row: site 2: /guarded-checked-arithmetic::transition (case.trn:12:13-12:26) */
        { Site { function: 0, file: 0, line: 12, column: 13, end_line: 12, end_column: 26 } },
        /* terrane-site-row: site 3: /guarded-checked-arithmetic::transition-uint8 (case.trn:18:13-18:22) */
        { Site { function: 1, file: 0, line: 18, column: 13, end_line: 18, end_column: 22 } },
        /* terrane-site-row: site 4: /guarded-checked-arithmetic::transition-uint8 (case.trn:20:13-20:22) */
        { Site { function: 1, file: 0, line: 20, column: 13, end_line: 20, end_column: 22 } },
        /* terrane-site-row: site 5: /guarded-checked-arithmetic::transition-uint8 (case.trn:20:13-20:26) */
        { Site { function: 1, file: 0, line: 20, column: 13, end_line: 20, end_column: 26 } },
        /* terrane-site-row: site 6: /guarded-checked-arithmetic::transition-then (case.trn:26:13-26:22) */
        { Site { function: 2, file: 0, line: 26, column: 13, end_line: 26, end_column: 22 } },
        /* terrane-site-row: site 7: /guarded-checked-arithmetic::transition-then (case.trn:26:13-26:26) */
        { Site { function: 2, file: 0, line: 26, column: 13, end_line: 26, end_column: 26 } },
        /* terrane-site-row: site 8: /guarded-checked-arithmetic::transition-then (case.trn:28:13-28:22) */
        { Site { function: 2, file: 0, line: 28, column: 13, end_line: 28, end_column: 22 } },
        /* terrane-site-row: site 9: /guarded-checked-arithmetic::transition-remainder (case.trn:36:13-36:22) */
        { Site { function: 3, file: 0, line: 36, column: 13, end_line: 36, end_column: 22 } },
        /* terrane-site-row: site 10: /guarded-checked-arithmetic::transition-remainder (case.trn:36:13-36:26) */
        { Site { function: 3, file: 0, line: 36, column: 13, end_line: 36, end_column: 26 } },
        /* terrane-site-row: site 11: /guarded-checked-arithmetic::transition-negative-coefficient (case.trn:42:13-42:22) */
        { Site { function: 4, file: 0, line: 42, column: 13, end_line: 42, end_column: 22 } },
        /* terrane-site-row: site 12: /guarded-checked-arithmetic::transition-negative-coefficient (case.trn:44:13-44:24) */
        { Site { function: 4, file: 0, line: 44, column: 13, end_line: 44, end_column: 24 } },
        /* terrane-site-row: site 13: /guarded-checked-arithmetic::transition-int64 (case.trn:50:13-50:22) */
        { Site { function: 5, file: 0, line: 50, column: 13, end_line: 50, end_column: 22 } },
        /* terrane-site-row: site 14: /guarded-checked-arithmetic::transition-int64 (case.trn:52:13-52:22) */
        { Site { function: 5, file: 0, line: 52, column: 13, end_line: 52, end_column: 22 } },
        /* terrane-site-row: site 15: /guarded-checked-arithmetic::transition-int64 (case.trn:52:13-52:26) */
        { Site { function: 5, file: 0, line: 52, column: 13, end_line: 52, end_column: 26 } },
        /* terrane-site-row: site 16: /guarded-checked-arithmetic::transition-int128 (case.trn:58:13-58:22) */
        { Site { function: 6, file: 0, line: 58, column: 13, end_line: 58, end_column: 22 } },
        /* terrane-site-row: site 17: /guarded-checked-arithmetic::transition-int128 (case.trn:60:13-60:22) */
        { Site { function: 6, file: 0, line: 60, column: 13, end_line: 60, end_column: 22 } },
        /* terrane-site-row: site 18: /guarded-checked-arithmetic::transition-int128 (case.trn:60:13-60:26) */
        { Site { function: 6, file: 0, line: 60, column: 13, end_line: 60, end_column: 26 } },
        /* terrane-site-row: site 19: /guarded-checked-arithmetic::both-affine (case.trn:66:13-66:22) */
        { Site { function: 7, file: 0, line: 66, column: 13, end_line: 66, end_column: 22 } },
        /* terrane-site-row: site 20: /guarded-checked-arithmetic::both-affine (case.trn:68:13-68:22) */
        { Site { function: 7, file: 0, line: 68, column: 13, end_line: 68, end_column: 22 } },
        /* terrane-site-row: site 21: /guarded-checked-arithmetic::both-affine (case.trn:68:13-68:26) */
        { Site { function: 7, file: 0, line: 68, column: 13, end_line: 68, end_column: 26 } },
        /* terrane-site-row: site 22: /guarded-checked-arithmetic::nested-conditional (case.trn:74:13-74:22) */
        { Site { function: 8, file: 0, line: 74, column: 13, end_line: 74, end_column: 22 } },
        /* terrane-site-row: site 23: /guarded-checked-arithmetic::nested-conditional (case.trn:76:13-76:22) */
        { Site { function: 8, file: 0, line: 76, column: 13, end_line: 76, end_column: 22 } },
        /* terrane-site-row: site 24: /guarded-checked-arithmetic::nested-conditional (case.trn:78:13-78:22) */
        { Site { function: 8, file: 0, line: 78, column: 13, end_line: 78, end_column: 22 } },
        /* terrane-site-row: site 25: /guarded-checked-arithmetic::nested-conditional (case.trn:78:13-78:26) */
        { Site { function: 8, file: 0, line: 78, column: 13, end_line: 78, end_column: 26 } },
        /* terrane-site-row: site 26: /guarded-checked-arithmetic::positive-lower-bound (case.trn:85:15-85:26) */
        { Site { function: 9, file: 0, line: 85, column: 15, end_line: 85, end_column: 26 } },
        /* terrane-site-row: site 27: /guarded-checked-arithmetic::positive-lower-bound (case.trn:85:15-85:32) */
        { Site { function: 9, file: 0, line: 85, column: 15, end_line: 85, end_column: 32 } },
        /* terrane-site-row: site 28: /guarded-checked-arithmetic::positive-lower-bound (case.trn:87:15-87:24) */
        { Site { function: 9, file: 0, line: 87, column: 15, end_line: 87, end_column: 24 } },
        /* terrane-site-row: site 29: /guarded-checked-arithmetic::global-condition (case.trn:95:13-95:22) */
        { Site { function: 10, file: 0, line: 95, column: 13, end_line: 95, end_column: 22 } },
        /* terrane-site-row: site 30: /guarded-checked-arithmetic::global-condition (case.trn:97:13-97:22) */
        { Site { function: 10, file: 0, line: 97, column: 13, end_line: 97, end_column: 22 } },
        /* terrane-site-row: site 31: /guarded-checked-arithmetic::global-condition (case.trn:97:13-97:26) */
        { Site { function: 10, file: 0, line: 97, column: 13, end_line: 97, end_column: 26 } },
        /* terrane-site-row: site 32: /guarded-checked-arithmetic::main (case.trn:109:15-109:24) */
        { Site { function: 11, file: 0, line: 109, column: 15, end_line: 109, end_column: 24 } },
        /* terrane-site-row: site 33: /guarded-checked-arithmetic::main (case.trn:111:15-111:24) */
        { Site { function: 11, file: 0, line: 111, column: 15, end_line: 111, end_column: 24 } },
        /* terrane-site-row: site 34: /guarded-checked-arithmetic::main (case.trn:111:15-111:28) */
        { Site { function: 11, file: 0, line: 111, column: 15, end_line: 111, end_column: 28 } },
        /* terrane-site-row: site 35: /guarded-checked-arithmetic::main (case.trn:118:22-118:38) */
        { Site { function: 11, file: 0, line: 118, column: 22, end_line: 118, end_column: 38 } },
        /* terrane-site-row: site 36: /guarded-checked-arithmetic::main (case.trn:120:22-120:38) */
        { Site { function: 11, file: 0, line: 120, column: 22, end_line: 120, end_column: 38 } },
        /* terrane-site-row: site 37: /guarded-checked-arithmetic::main (case.trn:120:22-120:42) */
        { Site { function: 11, file: 0, line: 120, column: 22, end_line: 120, end_column: 42 } },
        /* terrane-site-row: site 38: /guarded-checked-arithmetic::main (case.trn:136:20-136:36) */
        { Site { function: 11, file: 0, line: 136, column: 20, end_line: 136, end_column: 36 } },
        /* terrane-site-row: site 39: /guarded-checked-arithmetic::main (case.trn:138:20-138:36) */
        { Site { function: 11, file: 0, line: 138, column: 20, end_line: 138, end_column: 36 } },
        /* terrane-site-row: site 40: /guarded-checked-arithmetic::main (case.trn:138:20-138:40) */
        { Site { function: 11, file: 0, line: 138, column: 20, end_line: 138, end_column: 40 } },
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
static __TERRANE_GLOBAL_PARITY: std::sync::LazyLock<std::sync::Mutex<Option<i8>>> = std::sync::LazyLock::new(||
std::sync::Mutex::new(Some(0)));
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
