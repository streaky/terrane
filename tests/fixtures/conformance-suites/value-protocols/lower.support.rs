// Vendored support crates: terrane-int-support, terrane-collection-support, terrane-scalar-support, terrane-string-support, terrane-document-support, terrane-platform-support, terrane-regex-support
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
impl TerraneRaised for terrane_int_support::CoercionError {
    fn raised(self, origin: TerraneSite) -> TerraneError {
        TerraneError::raised_with_message(
            TerraneErrorKind::CoercionError,
            self.to_string(),
            origin,
        )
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
    pub static DESCRIPTORS: [&str; 12] = [
        "/core/regex::regex-error",
        "/core/regex::regex-match-error",
        "/initialized-async-callable-field::failure",
        "/narrowed-optional-throwing-callable::failure",
        "/quoted-interpolation::render-failure",
        "/required-throwing-callable-field::failure",
        "/string-display-composition::render-error",
        "/typed-json-boundaries::policy-error",
        "/core/testing::test-failure",
        "/core/testing::test-skip",
        "/core/process::process-identity-error",
        "/core/time::invalid-duration",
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
    pub static FILES: [&str; 65] = [
        "tests/integration/adaptive-integer-runtime-errors/case.trn",
        "tests/integration/async-mutable-capture-collections/case.trn",
        "tests/integration/bounded-arithmetic-families/case.trn",
        "tests/integration/byte-index-and-slice/case.trn",
        "tests/integration/bytes-and-legacy-digests/case.trn",
        "tests/integration/bytes-variadic-concat/case.trn",
        "tests/integration/bytes-views-encoding/case.trn",
        "tests/integration/call-list-borrow-contents/case.trn",
        "tests/integration/call-string-field-borrow/case.trn",
        "tests/integration/checked-coercion/case.trn",
        "tests/integration/collection-identity-lifetime/case.trn",
        "tests/integration/collection-lookup-errors/case.trn",
        "tests/integration/collection-property-get-call/case.trn",
        "tests/integration/collection-property-method-calls/case.trn",
        "tests/integration/collections-value-semantics/case.trn",
        "tests/integration/complete-float-surface/case.trn",
        "tests/integration/contextual-constant-arithmetic/case.trn",
        "tests/integration/core-regex/case.trn",
        "tests/integration/declared-union-reaching-arm/case.trn",
        "tests/integration/exact-float-narrowing/case.trn",
        "tests/integration/explicit-numeric-coercions/case.trn",
        "tests/integration/fixed-integer-float-destination/case.trn",
        "tests/integration/float-narrowing-special-values/case.trn",
        "tests/integration/foundational-float-math/case.trn",
        "tests/integration/function-value-name-collisions/case.trn",
        "tests/integration/initialized-async-callable-field/case.trn",
        "tests/integration/integer-coercions/case.trn",
        "tests/integration/integer-move/case.trn",
        "tests/integration/interpolation-key-reference-destinations/case.trn",
        "tests/integration/live-collection-receiver/case.trn",
        "tests/integration/local-collection-capture/case.trn",
        "tests/integration/map-entry-destructuring/case.trn",
        "tests/integration/map-key-removal/case.trn",
        "tests/integration/mixed-width-arithmetic/case.trn",
        "tests/integration/mutable-reference-capture-reuse/case.trn",
        "tests/integration/namespace-scalar-storage/case.trn",
        "tests/integration/narrowed-optional-throwing-callable/case.trn",
        "tests/integration/negative-wrapped-shift/case.trn",
        "tests/integration/nested-call-and-receiver-loans/case.trn",
        "tests/integration/null-byte-literal/case.trn",
        "tests/integration/numeric-destination-conversion/case.trn",
        "tests/integration/owned-copy-collection-capture/case.trn",
        "tests/integration/parse-radix-families/case.trn",
        "tests/integration/pipeline-borrowed-callbacks/case.trn",
        "tests/integration/positioned-yaml-events/case.trn",
        "tests/integration/quoted-interpolation/case.trn",
        "tests/integration/required-throwing-callable-field/case.trn",
        "tests/integration/scalar-reference-transparency/case.trn",
        "tests/integration/sequential-pipeline/case.trn",
        "tests/integration/stable-list-sorting/case.trn",
        "tests/integration/string-display-composition/case.trn",
        "tests/integration/text-families/case.trn",
        "tests/integration/tuple-type-boundaries/case.trn",
        "tests/integration/typed-catch-bindings/case.trn",
        "tests/integration/typed-document-decoding/case.trn",
        "tests/integration/typed-json-boundaries/case.trn",
        "tests/integration/typed-serialization-destinations/case.trn",
        "tests/integration/typed-serialization-matrix/case.trn",
        "tests/integration/typed-tuple-decode-shapes/case.trn",
        "core/regex.trn",
        "core/testing.trn",
        "core/documents.trn",
        "core/urls.trn",
        "core/process.trn",
        "core/time.trn",
    ];
    pub static FUNCTIONS: [&str; 145] = [
        "/adaptive-integer-runtime-errors::test-scenario",
        "/async-mutable-capture-collections::test-scenario",
        "/bounded-arithmetic-families::test-scenario",
        "/byte-index-and-slice::test-scenario",
        "/bytes-and-legacy-digests::test-scenario",
        "/bytes-variadic-concat::test-scenario",
        "/bytes-views-encoding::test-scenario",
        "/call-list-borrow-contents::look",
        "/call-string-field-borrow::sample-range",
        "/call-string-field-borrow::test-scenario",
        "/checked-coercion::convert",
        "/checked-coercion::test-values",
        "/collection-identity-lifetime::release-order",
        "/collection-lookup-errors::numbers",
        "/collection-lookup-errors::pair",
        "/collection-lookup-errors::test-scenario",
        "/collection-property-get-call::test-scenario",
        "/collection-property-method-calls::test-scenario",
        "/collections-value-semantics::test-scenario",
        "/complete-float-surface::exercise32",
        "/complete-float-surface::exercise64",
        "/complete-float-surface::test-scenario",
        "/contextual-constant-arithmetic::test-scenario",
        "/core-regex::first-match",
        "/core-regex::test-scenario",
        "/declared-union-reaching-arm::observe",
        "/exact-float-narrowing::test-scenario",
        "/explicit-numeric-coercions::test-values",
        "/fixed-integer-float-destination::test-scenario",
        "/float-narrowing-special-values::test-scenario",
        "/foundational-float-math::test-scenario",
        "/function-value-name-collisions::test-scenario",
        "/initialized-async-callable-field::bad",
        "/initialized-async-callable-field::test-scenario",
        "/integer-coercions::test-values",
        "/integer-move::constant-operands",
        "/integer-move::large",
        "/integer-move::test-scenario",
        "/interpolation-key-reference-destinations::test-scenario",
        "/live-collection-receiver::get-list",
        "/live-collection-receiver::get-tuple",
        "/live-collection-receiver::test-scenario",
        "/local-collection-capture::local",
        "/local-collection-capture::test-scenario",
        "/map-entry-destructuring::test-scenario",
        "/map-key-removal::test-scenario",
        "/mixed-width-arithmetic::test-values",
        "/mutable-reference-capture-reuse::test-scenario",
        "/namespace-scalar-storage",
        "/narrowed-optional-throwing-callable::bad",
        "/narrowed-optional-throwing-callable::test-scenario",
        "/negative-wrapped-shift::test-scenario",
        "/nested-call-and-receiver-loans::test-scenario",
        "/null-byte-literal::test-scenario",
        "/numeric-destination-conversion::test-values",
        "/owned-copy-collection-capture::go",
        "/parse-radix-families::from-hex",
        "/parse-radix-families::fail",
        "/parse-radix-families::test-scenario",
        "/pipeline-borrowed-callbacks::collect-other",
        "/pipeline-borrowed-callbacks::observe-state",
        "/positioned-yaml-events::failure",
        "/positioned-yaml-events::test-scenario",
        "/quoted-interpolation::interpolate",
        "/quoted-interpolation::generic-text",
        "/quoted-interpolation::generic-key",
        "/quoted-interpolation::borrowed-text",
        "/quoted-interpolation::erased-text",
        "/quoted-interpolation::test-scenario",
        "/quoted-interpolation::unrelated-catch",
        "/quoted-interpolation::test-renderer-bindings",
        "/required-throwing-callable-field::bad",
        "/required-throwing-callable-field::test-scenario",
        "/scalar-reference-transparency::test-scenario",
        "/sequential-pipeline::large-source",
        "/sequential-pipeline::failing-map",
        "/sequential-pipeline::test-scenario",
        "/sequential-pipeline::inspect-copy-contracts",
        "/stable-list-sorting::test-scenario",
        "/string-display-composition::to-string",
        "/string-display-composition::render-generic",
        "/string-display-composition::test-composition",
        "/text-families::test-scenario",
        "/tuple-type-boundaries::test-scenario",
        "/typed-catch-bindings::test-scenario",
        "/typed-document-decoding::test-scenario",
        "/typed-json-boundaries::unknown-policy",
        "/typed-json-boundaries::test-scenario",
        "/typed-serialization-destinations::test-destinations",
        "/typed-serialization-matrix::test-matrix",
        "/typed-tuple-decode-shapes::test-scenario",
        "/core/regex::matches",
        "/core/regex::match",
        "/core/regex::captures",
        "/core/regex::check-match-error",
        "/core/regex::compile",
        "/core/testing::fail",
        "/core/testing::skip",
        "/core/testing::assert",
        "/core/testing::deny",
        "/core/testing::fail-comparison",
        "/core/testing::fail-values",
        "/core/testing::fail-near",
        "/core/testing::assert-equal-int",
        "/core/testing::assert-not-equal-int",
        "/core/testing::assert-equal-string",
        "/core/testing::assert-not-equal-string",
        "/core/testing::assert-equal-bool",
        "/core/testing::assert-not-equal-bool",
        "/core/testing::assert-equal-float64",
        "/core/testing::assert-not-equal-float64",
        "/core/testing::assert-equal-bytes",
        "/core/testing::assert-not-equal-bytes",
        "/core/testing::assert-present-int",
        "/core/testing::assert-none-int",
        "/core/testing::assert-present-string",
        "/core/testing::assert-none-string",
        "/core/testing::assert-present-bool",
        "/core/testing::assert-none-bool",
        "/core/testing::assert-present-float64",
        "/core/testing::assert-none-float64",
        "/core/testing::assert-present-bytes",
        "/core/testing::assert-none-bytes",
        "/core/testing::assert-near",
        "/core/testing::assert-throws",
        "/core/testing::test-arguments",
        "/core/testing::test-deadline",
        "/core/testing::advance-time",
        "/core/documents::mapping-required-fields",
        "/core/documents::decode-document",
        "/core/urls::get",
        "/core/urls::get-all",
        "/core/process::current-executable",
        "/core/process::arguments",
        "/core/process::environment",
        "/core/process::parse-command-line",
        "/core/time::multiply",
        "/core/time::seconds",
        "/core/time::milliseconds",
        "/core/time::microseconds",
        "/core/time::nanoseconds",
        "/core/time::duration-until",
        "/core/time::at",
        "/core/time::sleep-until",
        "/core/time::interval",
    ];
    pub static SITES: [Site; 767] = [
        /* terrane-site-row: site 0: /adaptive-integer-runtime-errors::test-scenario (tests/integration/adaptive-integer-runtime-errors/case.trn:9:12-9:24) */
        { Site { function: 0, file: 0, line: 9, column: 12, end_line: 9, end_column: 24 } },
        /* terrane-site-row: site 1: /adaptive-integer-runtime-errors::test-scenario (tests/integration/adaptive-integer-runtime-errors/case.trn:13:13-13:35) */
        { Site { function: 0, file: 0, line: 13, column: 13, end_line: 13, end_column: 35 } },
        /* terrane-site-row: site 2: /adaptive-integer-runtime-errors::test-scenario (tests/integration/adaptive-integer-runtime-errors/case.trn:17:13-17:32) */
        { Site { function: 0, file: 0, line: 17, column: 13, end_line: 17, end_column: 32 } },
        /* terrane-site-row: site 3: /adaptive-integer-runtime-errors::test-scenario (tests/integration/adaptive-integer-runtime-errors/case.trn:24:12-24:26) */
        { Site { function: 0, file: 0, line: 24, column: 12, end_line: 24, end_column: 26 } },
        /* terrane-site-row: site 4: /adaptive-integer-runtime-errors::test-scenario (tests/integration/adaptive-integer-runtime-errors/case.trn:28:13-28:38) */
        { Site { function: 0, file: 0, line: 28, column: 13, end_line: 28, end_column: 38 } },
        /* terrane-site-row: site 5: /adaptive-integer-runtime-errors::test-scenario (tests/integration/adaptive-integer-runtime-errors/case.trn:32:11-32:25) */
        { Site { function: 0, file: 0, line: 32, column: 11, end_line: 32, end_column: 25 } },
        /* terrane-site-row: site 6: /adaptive-integer-runtime-errors::test-scenario (tests/integration/adaptive-integer-runtime-errors/case.trn:34:13-34:44) */
        { Site { function: 0, file: 0, line: 34, column: 13, end_line: 34, end_column: 44 } },
        /* terrane-site-row: site 7: /adaptive-integer-runtime-errors::test-scenario (tests/integration/adaptive-integer-runtime-errors/case.trn:39:12-39:28) */
        { Site { function: 0, file: 0, line: 39, column: 12, end_line: 39, end_column: 28 } },
        /* terrane-site-row: site 8: /async-mutable-capture-collections::test-scenario (tests/integration/async-mutable-capture-collections/case.trn:26:13-26:38) */
        { Site { function: 1, file: 1, line: 26, column: 13, end_line: 26, end_column: 38 } },
        /* terrane-site-row: site 9: /async-mutable-capture-collections::test-scenario (tests/integration/async-mutable-capture-collections/case.trn:36:27-36:28) */
        { Site { function: 1, file: 1, line: 36, column: 27, end_line: 36, end_column: 28 } },
        /* terrane-site-row: site 10: /async-mutable-capture-collections::test-scenario (tests/integration/async-mutable-capture-collections/case.trn:36:20-36:29) */
        { Site { function: 1, file: 1, line: 36, column: 20, end_line: 36, end_column: 29 } },
        /* terrane-site-row: site 11: /async-mutable-capture-collections::test-scenario (tests/integration/async-mutable-capture-collections/case.trn:36:43-36:49) */
        { Site { function: 1, file: 1, line: 36, column: 43, end_line: 36, end_column: 49 } },
        /* terrane-site-row: site 12: /async-mutable-capture-collections::test-scenario (tests/integration/async-mutable-capture-collections/case.trn:36:36-36:50) */
        { Site { function: 1, file: 1, line: 36, column: 36, end_line: 36, end_column: 50 } },
        /* terrane-site-row: site 13: /async-mutable-capture-collections::test-scenario (tests/integration/async-mutable-capture-collections/case.trn:36:57-36:74) */
        { Site { function: 1, file: 1, line: 36, column: 57, end_line: 36, end_column: 74 } },
        /* terrane-site-row: site 14: /bounded-arithmetic-families::test-scenario (tests/integration/bounded-arithmetic-families/case.trn:14:11-14:26) */
        { Site { function: 2, file: 2, line: 14, column: 11, end_line: 14, end_column: 26 } },
        /* terrane-site-row: site 15: /bounded-arithmetic-families::test-scenario (tests/integration/bounded-arithmetic-families/case.trn:14:30-14:48) */
        { Site { function: 2, file: 2, line: 14, column: 30, end_line: 14, end_column: 48 } },
        /* terrane-site-row: site 16: /bounded-arithmetic-families::test-scenario (tests/integration/bounded-arithmetic-families/case.trn:17:11-17:35) */
        { Site { function: 2, file: 2, line: 17, column: 11, end_line: 17, end_column: 35 } },
        /* terrane-site-row: site 17: /bounded-arithmetic-families::test-scenario (tests/integration/bounded-arithmetic-families/case.trn:18:3-18:31) */
        { Site { function: 2, file: 2, line: 18, column: 3, end_line: 18, end_column: 31 } },
        /* terrane-site-row: site 18: /bounded-arithmetic-families::test-scenario (tests/integration/bounded-arithmetic-families/case.trn:20:3-20:10) */
        { Site { function: 2, file: 2, line: 20, column: 3, end_line: 20, end_column: 10 } },
        /* terrane-site-row: site 19: /bounded-arithmetic-families::test-scenario (tests/integration/bounded-arithmetic-families/case.trn:21:3-21:10) */
        { Site { function: 2, file: 2, line: 21, column: 3, end_line: 21, end_column: 10 } },
        /* terrane-site-row: site 20: /bounded-arithmetic-families::test-scenario (tests/integration/bounded-arithmetic-families/case.trn:31:11-31:34) */
        { Site { function: 2, file: 2, line: 31, column: 11, end_line: 31, end_column: 34 } },
        /* terrane-site-row: site 21: /bounded-arithmetic-families::test-scenario (tests/integration/bounded-arithmetic-families/case.trn:31:38-31:65) */
        { Site { function: 2, file: 2, line: 31, column: 38, end_line: 31, end_column: 65 } },
        /* terrane-site-row: site 22: /bounded-arithmetic-families::test-scenario (tests/integration/bounded-arithmetic-families/case.trn:32:18-32:48) */
        { Site { function: 2, file: 2, line: 32, column: 18, end_line: 32, end_column: 48 } },
        /* terrane-site-row: site 23: /bounded-arithmetic-families::test-scenario (tests/integration/bounded-arithmetic-families/case.trn:33:56-33:82) */
        { Site { function: 2, file: 2, line: 33, column: 56, end_line: 33, end_column: 82 } },
        /* terrane-site-row: site 24: /bounded-arithmetic-families::test-scenario (tests/integration/bounded-arithmetic-families/case.trn:34:18-34:51) */
        { Site { function: 2, file: 2, line: 34, column: 18, end_line: 34, end_column: 51 } },
        /* terrane-site-row: site 25: /bounded-arithmetic-families::test-scenario (tests/integration/bounded-arithmetic-families/case.trn:35:11-35:37) */
        { Site { function: 2, file: 2, line: 35, column: 11, end_line: 35, end_column: 37 } },
        /* terrane-site-row: site 26: /bounded-arithmetic-families::test-scenario (tests/integration/bounded-arithmetic-families/case.trn:35:41-35:71) */
        { Site { function: 2, file: 2, line: 35, column: 41, end_line: 35, end_column: 71 } },
        /* terrane-site-row: site 27: /bounded-arithmetic-families::test-scenario (tests/integration/bounded-arithmetic-families/case.trn:36:56-36:85) */
        { Site { function: 2, file: 2, line: 36, column: 56, end_line: 36, end_column: 85 } },
        /* terrane-site-row: site 28: /byte-index-and-slice::test-scenario (tests/integration/byte-index-and-slice/case.trn:8:15-8:16) */
        { Site { function: 3, file: 3, line: 8, column: 15, end_line: 8, end_column: 16 } },
        /* terrane-site-row: site 29: /byte-index-and-slice::test-scenario (tests/integration/byte-index-and-slice/case.trn:8:10-8:17) */
        { Site { function: 3, file: 3, line: 8, column: 10, end_line: 8, end_column: 17 } },
        /* terrane-site-row: site 30: /byte-index-and-slice::test-scenario (tests/integration/byte-index-and-slice/case.trn:8:24-8:25) */
        { Site { function: 3, file: 3, line: 8, column: 24, end_line: 8, end_column: 25 } },
        /* terrane-site-row: site 31: /byte-index-and-slice::test-scenario (tests/integration/byte-index-and-slice/case.trn:8:19-8:26) */
        { Site { function: 3, file: 3, line: 8, column: 19, end_line: 8, end_column: 26 } },
        /* terrane-site-row: site 32: /byte-index-and-slice::test-scenario (tests/integration/byte-index-and-slice/case.trn:9:23-9:34) */
        { Site { function: 3, file: 3, line: 9, column: 23, end_line: 9, end_column: 34 } },
        /* terrane-site-row: site 33: /byte-index-and-slice::test-scenario (tests/integration/byte-index-and-slice/case.trn:9:18-9:35) */
        { Site { function: 3, file: 3, line: 9, column: 18, end_line: 9, end_column: 35 } },
        /* terrane-site-row: site 34: /byte-index-and-slice::test-scenario (tests/integration/byte-index-and-slice/case.trn:10:11-10:30) */
        { Site { function: 3, file: 3, line: 10, column: 11, end_line: 10, end_column: 30 } },
        /* terrane-site-row: site 35: /byte-index-and-slice::test-scenario (tests/integration/byte-index-and-slice/case.trn:11:24-11:38) */
        { Site { function: 3, file: 3, line: 11, column: 24, end_line: 11, end_column: 38 } },
        /* terrane-site-row: site 36: /byte-index-and-slice::test-scenario (tests/integration/byte-index-and-slice/case.trn:11:19-11:39) */
        { Site { function: 3, file: 3, line: 11, column: 19, end_line: 11, end_column: 39 } },
        /* terrane-site-row: site 37: /byte-index-and-slice::test-scenario (tests/integration/byte-index-and-slice/case.trn:12:18-12:19) */
        { Site { function: 3, file: 3, line: 12, column: 18, end_line: 12, end_column: 19 } },
        /* terrane-site-row: site 38: /byte-index-and-slice::test-scenario (tests/integration/byte-index-and-slice/case.trn:12:10-12:20) */
        { Site { function: 3, file: 3, line: 12, column: 10, end_line: 12, end_column: 20 } },
        /* terrane-site-row: site 39: /byte-index-and-slice::test-scenario (tests/integration/byte-index-and-slice/case.trn:12:30-12:31) */
        { Site { function: 3, file: 3, line: 12, column: 30, end_line: 12, end_column: 31 } },
        /* terrane-site-row: site 40: /byte-index-and-slice::test-scenario (tests/integration/byte-index-and-slice/case.trn:12:22-12:32) */
        { Site { function: 3, file: 3, line: 12, column: 22, end_line: 12, end_column: 32 } },
        /* terrane-site-row: site 41: /byte-index-and-slice::test-scenario (tests/integration/byte-index-and-slice/case.trn:12:42-12:43) */
        { Site { function: 3, file: 3, line: 12, column: 42, end_line: 12, end_column: 43 } },
        /* terrane-site-row: site 42: /byte-index-and-slice::test-scenario (tests/integration/byte-index-and-slice/case.trn:12:34-12:44) */
        { Site { function: 3, file: 3, line: 12, column: 34, end_line: 12, end_column: 44 } },
        /* terrane-site-row: site 43: /byte-index-and-slice::test-scenario (tests/integration/byte-index-and-slice/case.trn:13:22-13:53) */
        { Site { function: 3, file: 3, line: 13, column: 22, end_line: 13, end_column: 53 } },
        /* terrane-site-row: site 44: /byte-index-and-slice::test-scenario (tests/integration/byte-index-and-slice/case.trn:13:17-13:54) */
        { Site { function: 3, file: 3, line: 13, column: 17, end_line: 13, end_column: 54 } },
        /* terrane-site-row: site 45: /byte-index-and-slice::test-scenario (tests/integration/byte-index-and-slice/case.trn:15:22-15:41) */
        { Site { function: 3, file: 3, line: 15, column: 22, end_line: 15, end_column: 41 } },
        /* terrane-site-row: site 46: /byte-index-and-slice::test-scenario (tests/integration/byte-index-and-slice/case.trn:15:17-15:42) */
        { Site { function: 3, file: 3, line: 15, column: 17, end_line: 15, end_column: 42 } },
        /* terrane-site-row: site 47: /byte-index-and-slice::test-scenario (tests/integration/byte-index-and-slice/case.trn:16:16-16:17) */
        { Site { function: 3, file: 3, line: 16, column: 16, end_line: 16, end_column: 17 } },
        /* terrane-site-row: site 48: /byte-index-and-slice::test-scenario (tests/integration/byte-index-and-slice/case.trn:16:10-16:18) */
        { Site { function: 3, file: 3, line: 16, column: 10, end_line: 16, end_column: 18 } },
        /* terrane-site-row: site 49: /byte-index-and-slice::test-scenario (tests/integration/byte-index-and-slice/case.trn:18:17-18:28) */
        { Site { function: 3, file: 3, line: 18, column: 17, end_line: 18, end_column: 28 } },
        /* terrane-site-row: site 50: /byte-index-and-slice::test-scenario (tests/integration/byte-index-and-slice/case.trn:18:12-18:29) */
        { Site { function: 3, file: 3, line: 18, column: 12, end_line: 18, end_column: 29 } },
        /* terrane-site-row: site 51: /byte-index-and-slice::test-scenario (tests/integration/byte-index-and-slice/case.trn:22:17-22:28) */
        { Site { function: 3, file: 3, line: 22, column: 17, end_line: 22, end_column: 28 } },
        /* terrane-site-row: site 52: /byte-index-and-slice::test-scenario (tests/integration/byte-index-and-slice/case.trn:22:12-22:29) */
        { Site { function: 3, file: 3, line: 22, column: 12, end_line: 22, end_column: 29 } },
        /* terrane-site-row: site 53: /byte-index-and-slice::test-scenario (tests/integration/byte-index-and-slice/case.trn:26:18-26:20) */
        { Site { function: 3, file: 3, line: 26, column: 18, end_line: 26, end_column: 20 } },
        /* terrane-site-row: site 54: /byte-index-and-slice::test-scenario (tests/integration/byte-index-and-slice/case.trn:26:12-26:21) */
        { Site { function: 3, file: 3, line: 26, column: 12, end_line: 26, end_column: 21 } },
        /* terrane-site-row: site 55: /bytes-and-legacy-digests::test-scenario (tests/integration/bytes-and-legacy-digests/case.trn:12:11-12:28) */
        { Site { function: 4, file: 4, line: 12, column: 11, end_line: 12, end_column: 28 } },
        /* terrane-site-row: site 56: /bytes-variadic-concat::test-scenario (tests/integration/bytes-variadic-concat/case.trn:7:11-7:32) */
        { Site { function: 5, file: 5, line: 7, column: 11, end_line: 7, end_column: 32 } },
        /* terrane-site-row: site 57: /bytes-variadic-concat::test-scenario (tests/integration/bytes-variadic-concat/case.trn:9:11-9:33) */
        { Site { function: 5, file: 5, line: 9, column: 11, end_line: 9, end_column: 33 } },
        /* terrane-site-row: site 58: /bytes-views-encoding::test-scenario (tests/integration/bytes-views-encoding/case.trn:24:20-24:40) */
        { Site { function: 6, file: 6, line: 24, column: 20, end_line: 24, end_column: 40 } },
        /* terrane-site-row: site 59: /bytes-views-encoding::test-scenario (tests/integration/bytes-views-encoding/case.trn:26:25-26:65) */
        { Site { function: 6, file: 6, line: 26, column: 25, end_line: 26, end_column: 65 } },
        /* terrane-site-row: site 60: /bytes-views-encoding::test-scenario (tests/integration/bytes-views-encoding/case.trn:27:25-27:65) */
        { Site { function: 6, file: 6, line: 27, column: 25, end_line: 27, end_column: 65 } },
        /* terrane-site-row: site 61: /bytes-views-encoding::test-scenario (tests/integration/bytes-views-encoding/case.trn:28:25-28:65) */
        { Site { function: 6, file: 6, line: 28, column: 25, end_line: 28, end_column: 65 } },
        /* terrane-site-row: site 62: /bytes-views-encoding::test-scenario (tests/integration/bytes-views-encoding/case.trn:29:25-29:65) */
        { Site { function: 6, file: 6, line: 29, column: 25, end_line: 29, end_column: 65 } },
        /* terrane-site-row: site 63: /bytes-views-encoding::test-scenario (tests/integration/bytes-views-encoding/case.trn:35:11-35:36) */
        { Site { function: 6, file: 6, line: 35, column: 11, end_line: 35, end_column: 36 } },
        /* terrane-site-row: site 64: /bytes-views-encoding::test-scenario (tests/integration/bytes-views-encoding/case.trn:37:11-37:39) */
        { Site { function: 6, file: 6, line: 37, column: 11, end_line: 37, end_column: 39 } },
        /* terrane-site-row: site 65: /bytes-views-encoding::test-scenario (tests/integration/bytes-views-encoding/case.trn:40:13-40:40) */
        { Site { function: 6, file: 6, line: 40, column: 13, end_line: 40, end_column: 40 } },
        /* terrane-site-row: site 66: /bytes-views-encoding::test-scenario (tests/integration/bytes-views-encoding/case.trn:51:23-51:24) */
        { Site { function: 6, file: 6, line: 51, column: 23, end_line: 51, end_column: 24 } },
        /* terrane-site-row: site 67: /bytes-views-encoding::test-scenario (tests/integration/bytes-views-encoding/case.trn:51:10-51:25) */
        { Site { function: 6, file: 6, line: 51, column: 10, end_line: 51, end_column: 25 } },
        /* terrane-site-row: site 68: /bytes-views-encoding::test-scenario (tests/integration/bytes-views-encoding/case.trn:52:11-52:36) */
        { Site { function: 6, file: 6, line: 52, column: 11, end_line: 52, end_column: 36 } },
        /* terrane-site-row: site 69: /call-list-borrow-contents::look (tests/integration/call-list-borrow-contents/case.trn:4:14-4:15) */
        { Site { function: 7, file: 7, line: 4, column: 14, end_line: 4, end_column: 15 } },
        /* terrane-site-row: site 70: /call-list-borrow-contents::look (tests/integration/call-list-borrow-contents/case.trn:4:12-4:16) */
        { Site { function: 7, file: 7, line: 4, column: 12, end_line: 4, end_column: 16 } },
        /* terrane-site-row: site 71: /call-list-borrow-contents::look (tests/integration/call-list-borrow-contents/case.trn:4:21-4:22) */
        { Site { function: 7, file: 7, line: 4, column: 21, end_line: 4, end_column: 22 } },
        /* terrane-site-row: site 72: /call-list-borrow-contents::look (tests/integration/call-list-borrow-contents/case.trn:4:19-4:23) */
        { Site { function: 7, file: 7, line: 4, column: 19, end_line: 4, end_column: 23 } },
        /* terrane-site-row: site 73: /call-string-field-borrow::sample-range (tests/integration/call-string-field-borrow/case.trn:7:20-7:21) */
        { Site { function: 8, file: 8, line: 7, column: 20, end_line: 7, end_column: 21 } },
        /* terrane-site-row: site 74: /call-string-field-borrow::sample-range (tests/integration/call-string-field-borrow/case.trn:7:12-7:22) */
        { Site { function: 8, file: 8, line: 7, column: 12, end_line: 7, end_column: 22 } },
        /* terrane-site-row: site 75: /call-string-field-borrow::test-scenario (tests/integration/call-string-field-borrow/case.trn:49:18-49:19) */
        { Site { function: 9, file: 8, line: 49, column: 18, end_line: 49, end_column: 19 } },
        /* terrane-site-row: site 76: /call-string-field-borrow::test-scenario (tests/integration/call-string-field-borrow/case.trn:49:12-49:20) */
        { Site { function: 9, file: 8, line: 49, column: 12, end_line: 49, end_column: 20 } },
        /* terrane-site-row: site 77: /call-string-field-borrow::test-scenario (tests/integration/call-string-field-borrow/case.trn:50:20-50:21) */
        { Site { function: 9, file: 8, line: 50, column: 20, end_line: 50, end_column: 21 } },
        /* terrane-site-row: site 78: /call-string-field-borrow::test-scenario (tests/integration/call-string-field-borrow/case.trn:50:12-50:22) */
        { Site { function: 9, file: 8, line: 50, column: 12, end_line: 50, end_column: 22 } },
        /* terrane-site-row: site 79: /call-string-field-borrow::test-scenario (tests/integration/call-string-field-borrow/case.trn:56:26-56:27) */
        { Site { function: 9, file: 8, line: 56, column: 26, end_line: 56, end_column: 27 } },
        /* terrane-site-row: site 80: /call-string-field-borrow::test-scenario (tests/integration/call-string-field-borrow/case.trn:56:12-56:28) */
        { Site { function: 9, file: 8, line: 56, column: 12, end_line: 56, end_column: 28 } },
        /* terrane-site-row: site 81: /call-string-field-borrow::test-scenario (tests/integration/call-string-field-borrow/case.trn:57:20-57:21) */
        { Site { function: 9, file: 8, line: 57, column: 20, end_line: 57, end_column: 21 } },
        /* terrane-site-row: site 82: /call-string-field-borrow::test-scenario (tests/integration/call-string-field-borrow/case.trn:57:12-57:22) */
        { Site { function: 9, file: 8, line: 57, column: 12, end_line: 57, end_column: 22 } },
        /* terrane-site-row: site 83: /checked-coercion::convert (tests/integration/checked-coercion/case.trn:9:14-9:18) */
        { Site { function: 10, file: 9, line: 9, column: 14, end_line: 9, end_column: 18 } },
        /* terrane-site-row: site 84: /checked-coercion::test-values (tests/integration/checked-coercion/case.trn:19:13-19:19) */
        { Site { function: 11, file: 9, line: 19, column: 13, end_line: 19, end_column: 19 } },
        /* terrane-site-row: site 85: /checked-coercion::test-values (tests/integration/checked-coercion/case.trn:21:20-21:33) */
        { Site { function: 11, file: 9, line: 21, column: 20, end_line: 21, end_column: 33 } },
        /* terrane-site-row: site 86: /checked-coercion::test-values (tests/integration/checked-coercion/case.trn:22:23-22:38) */
        { Site { function: 11, file: 9, line: 22, column: 23, end_line: 22, end_column: 38 } },
        /* terrane-site-row: site 87: /collection-identity-lifetime::release-order (tests/integration/collection-identity-lifetime/case.trn:17:3-17:50) */
        { Site { function: 12, file: 10, line: 17, column: 3, end_line: 17, end_column: 50 } },
        /* terrane-site-row: site 88: /collection-identity-lifetime::release-order (tests/integration/collection-identity-lifetime/case.trn:20:22-20:38) */
        { Site { function: 12, file: 10, line: 20, column: 22, end_line: 20, end_column: 38 } },
        /* terrane-site-row: site 89: /collection-identity-lifetime::release-order (tests/integration/collection-identity-lifetime/case.trn:24:5-24:21) */
        { Site { function: 12, file: 10, line: 24, column: 5, end_line: 24, end_column: 21 } },
        /* terrane-site-row: site 90: /collection-identity-lifetime::release-order (tests/integration/collection-identity-lifetime/case.trn:33:3-33:57) */
        { Site { function: 12, file: 10, line: 33, column: 3, end_line: 33, end_column: 57 } },
        /* terrane-site-row: site 91: /collection-identity-lifetime::release-order (tests/integration/collection-identity-lifetime/case.trn:34:10-34:21) */
        { Site { function: 12, file: 10, line: 34, column: 10, end_line: 34, end_column: 21 } },
        /* terrane-site-row: site 92: /collection-identity-lifetime::release-order (tests/integration/collection-identity-lifetime/case.trn:34:28-34:40) */
        { Site { function: 12, file: 10, line: 34, column: 28, end_line: 34, end_column: 40 } },
        /* terrane-site-row: site 93: /collection-lookup-errors::numbers (tests/integration/collection-lookup-errors/case.trn:6:17-6:31) */
        { Site { function: 13, file: 11, line: 6, column: 17, end_line: 6, end_column: 31 } },
        /* terrane-site-row: site 94: /collection-lookup-errors::pair (tests/integration/collection-lookup-errors/case.trn:9:18-9:32) */
        { Site { function: 14, file: 11, line: 9, column: 18, end_line: 9, end_column: 32 } },
        /* terrane-site-row: site 95: /collection-lookup-errors::test-scenario (tests/integration/collection-lookup-errors/case.trn:22:19-22:20) */
        { Site { function: 15, file: 11, line: 22, column: 19, end_line: 22, end_column: 20 } },
        /* terrane-site-row: site 96: /collection-lookup-errors::test-scenario (tests/integration/collection-lookup-errors/case.trn:22:12-22:21) */
        { Site { function: 15, file: 11, line: 22, column: 12, end_line: 22, end_column: 21 } },
        /* terrane-site-row: site 97: /collection-lookup-errors::test-scenario (tests/integration/collection-lookup-errors/case.trn:29:12-29:35) */
        { Site { function: 15, file: 11, line: 29, column: 12, end_line: 29, end_column: 35 } },
        /* terrane-site-row: site 98: /collection-lookup-errors::test-scenario (tests/integration/collection-lookup-errors/case.trn:42:10-42:52) */
        { Site { function: 15, file: 11, line: 42, column: 10, end_line: 42, end_column: 52 } },
        /* terrane-site-row: site 99: /collection-lookup-errors::test-scenario (tests/integration/collection-lookup-errors/case.trn:43:11-43:33) */
        { Site { function: 15, file: 11, line: 43, column: 11, end_line: 43, end_column: 33 } },
        /* terrane-site-row: site 100: /collection-lookup-errors::test-scenario (tests/integration/collection-lookup-errors/case.trn:43:37-43:62) */
        { Site { function: 15, file: 11, line: 43, column: 37, end_line: 43, end_column: 62 } },
        /* terrane-site-row: site 101: /collection-lookup-errors::test-scenario (tests/integration/collection-lookup-errors/case.trn:46:10-46:21) */
        { Site { function: 15, file: 11, line: 46, column: 10, end_line: 46, end_column: 21 } },
        /* terrane-site-row: site 102: /collection-lookup-errors::test-scenario (tests/integration/collection-lookup-errors/case.trn:46:24-46:42) */
        { Site { function: 15, file: 11, line: 46, column: 24, end_line: 46, end_column: 42 } },
        /* terrane-site-row: site 103: /collection-lookup-errors::test-scenario (tests/integration/collection-lookup-errors/case.trn:47:15-47:16) */
        { Site { function: 15, file: 11, line: 47, column: 15, end_line: 47, end_column: 16 } },
        /* terrane-site-row: site 104: /collection-lookup-errors::test-scenario (tests/integration/collection-lookup-errors/case.trn:47:10-47:17) */
        { Site { function: 15, file: 11, line: 47, column: 10, end_line: 47, end_column: 17 } },
        /* terrane-site-row: site 105: /collection-lookup-errors::test-scenario (tests/integration/collection-lookup-errors/case.trn:49:11-49:22) */
        { Site { function: 15, file: 11, line: 49, column: 11, end_line: 49, end_column: 22 } },
        /* terrane-site-row: site 106: /collection-lookup-errors::test-scenario (tests/integration/collection-lookup-errors/case.trn:49:11-49:43) */
        { Site { function: 15, file: 11, line: 49, column: 11, end_line: 49, end_column: 43 } },
        /* terrane-site-row: site 107: /collection-lookup-errors::test-scenario (tests/integration/collection-lookup-errors/case.trn:51:14-51:26) */
        { Site { function: 15, file: 11, line: 51, column: 14, end_line: 51, end_column: 26 } },
        /* terrane-site-row: site 108: /collection-lookup-errors::test-scenario (tests/integration/collection-lookup-errors/case.trn:51:13-51:44) */
        { Site { function: 15, file: 11, line: 51, column: 13, end_line: 51, end_column: 44 } },
        /* terrane-site-row: site 109: /collection-lookup-errors::test-scenario (tests/integration/collection-lookup-errors/case.trn:52:14-52:23) */
        { Site { function: 15, file: 11, line: 52, column: 14, end_line: 52, end_column: 23 } },
        /* terrane-site-row: site 110: /collection-lookup-errors::test-scenario (tests/integration/collection-lookup-errors/case.trn:52:13-52:41) */
        { Site { function: 15, file: 11, line: 52, column: 13, end_line: 52, end_column: 41 } },
        /* terrane-site-row: site 111: /collection-lookup-errors::test-scenario (tests/integration/collection-lookup-errors/case.trn:53:14-53:23) */
        { Site { function: 15, file: 11, line: 53, column: 14, end_line: 53, end_column: 23 } },
        /* terrane-site-row: site 112: /collection-lookup-errors::test-scenario (tests/integration/collection-lookup-errors/case.trn:57:14-57:26) */
        { Site { function: 15, file: 11, line: 57, column: 14, end_line: 57, end_column: 26 } },
        /* terrane-site-row: site 113: /collection-lookup-errors::test-scenario (tests/integration/collection-lookup-errors/case.trn:57:13-57:44) */
        { Site { function: 15, file: 11, line: 57, column: 13, end_line: 57, end_column: 44 } },
        /* terrane-site-row: site 114: /collection-property-get-call::test-scenario (tests/integration/collection-property-get-call/case.trn:7:13-7:30) */
        { Site { function: 16, file: 12, line: 7, column: 13, end_line: 7, end_column: 30 } },
        /* terrane-site-row: site 115: /collection-property-method-calls::test-scenario (tests/integration/collection-property-method-calls/case.trn:10:38-10:39) */
        { Site { function: 17, file: 13, line: 10, column: 38, end_line: 10, end_column: 39 } },
        /* terrane-site-row: site 116: /collection-property-method-calls::test-scenario (tests/integration/collection-property-method-calls/case.trn:10:29-10:40) */
        { Site { function: 17, file: 13, line: 10, column: 29, end_line: 10, end_column: 40 } },
        /* terrane-site-row: site 117: /collection-property-method-calls::test-scenario (tests/integration/collection-property-method-calls/case.trn:11:19-11:20) */
        { Site { function: 17, file: 13, line: 11, column: 19, end_line: 11, end_column: 20 } },
        /* terrane-site-row: site 118: /collection-property-method-calls::test-scenario (tests/integration/collection-property-method-calls/case.trn:11:12-11:21) */
        { Site { function: 17, file: 13, line: 11, column: 12, end_line: 11, end_column: 21 } },
        /* terrane-site-row: site 119: /collection-property-method-calls::test-scenario (tests/integration/collection-property-method-calls/case.trn:11:30-11:31) */
        { Site { function: 17, file: 13, line: 11, column: 30, end_line: 11, end_column: 31 } },
        /* terrane-site-row: site 120: /collection-property-method-calls::test-scenario (tests/integration/collection-property-method-calls/case.trn:11:23-11:32) */
        { Site { function: 17, file: 13, line: 11, column: 23, end_line: 11, end_column: 32 } },
        /* terrane-site-row: site 121: /collections-value-semantics::test-scenario (tests/integration/collections-value-semantics/case.trn:8:3-8:21) */
        { Site { function: 18, file: 14, line: 8, column: 3, end_line: 8, end_column: 21 } },
        /* terrane-site-row: site 122: /collections-value-semantics::test-scenario (tests/integration/collections-value-semantics/case.trn:9:59-9:60) */
        { Site { function: 18, file: 14, line: 9, column: 59, end_line: 9, end_column: 60 } },
        /* terrane-site-row: site 123: /collections-value-semantics::test-scenario (tests/integration/collections-value-semantics/case.trn:9:47-9:61) */
        { Site { function: 18, file: 14, line: 9, column: 47, end_line: 9, end_column: 61 } },
        /* terrane-site-row: site 124: /collections-value-semantics::test-scenario (tests/integration/collections-value-semantics/case.trn:9:75-9:76) */
        { Site { function: 18, file: 14, line: 9, column: 75, end_line: 9, end_column: 76 } },
        /* terrane-site-row: site 125: /collections-value-semantics::test-scenario (tests/integration/collections-value-semantics/case.trn:9:63-9:77) */
        { Site { function: 18, file: 14, line: 9, column: 63, end_line: 9, end_column: 77 } },
        /* terrane-site-row: site 126: /collections-value-semantics::test-scenario (tests/integration/collections-value-semantics/case.trn:15:10-15:27) */
        { Site { function: 18, file: 14, line: 15, column: 10, end_line: 15, end_column: 27 } },
        /* terrane-site-row: site 127: /collections-value-semantics::test-scenario (tests/integration/collections-value-semantics/case.trn:21:28-21:29) */
        { Site { function: 18, file: 14, line: 21, column: 28, end_line: 21, end_column: 29 } },
        /* terrane-site-row: site 128: /collections-value-semantics::test-scenario (tests/integration/collections-value-semantics/case.trn:21:23-21:30) */
        { Site { function: 18, file: 14, line: 21, column: 23, end_line: 21, end_column: 30 } },
        /* terrane-site-row: site 129: /collections-value-semantics::test-scenario (tests/integration/collections-value-semantics/case.trn:24:13-24:24) */
        { Site { function: 18, file: 14, line: 24, column: 13, end_line: 24, end_column: 24 } },
        /* terrane-site-row: site 130: /collections-value-semantics::test-scenario (tests/integration/collections-value-semantics/case.trn:27:15-27:38) */
        { Site { function: 18, file: 14, line: 27, column: 15, end_line: 27, end_column: 38 } },
        /* terrane-site-row: site 131: /collections-value-semantics::test-scenario (tests/integration/collections-value-semantics/case.trn:31:11-31:26) */
        { Site { function: 18, file: 14, line: 31, column: 11, end_line: 31, end_column: 26 } },
        /* terrane-site-row: site 132: /collections-value-semantics::test-scenario (tests/integration/collections-value-semantics/case.trn:36:5-36:19) */
        { Site { function: 18, file: 14, line: 36, column: 5, end_line: 36, end_column: 19 } },
        /* terrane-site-row: site 133: /collections-value-semantics::test-scenario (tests/integration/collections-value-semantics/case.trn:41:36-41:63) */
        { Site { function: 18, file: 14, line: 41, column: 36, end_line: 41, end_column: 63 } },
        /* terrane-site-row: site 134: /collections-value-semantics::test-scenario (tests/integration/collections-value-semantics/case.trn:56:29-56:41) */
        { Site { function: 18, file: 14, line: 56, column: 29, end_line: 56, end_column: 41 } },
        /* terrane-site-row: site 135: /collections-value-semantics::test-scenario (tests/integration/collections-value-semantics/case.trn:58:10-58:22) */
        { Site { function: 18, file: 14, line: 58, column: 10, end_line: 58, end_column: 22 } },
        /* terrane-site-row: site 136: /collections-value-semantics::test-scenario (tests/integration/collections-value-semantics/case.trn:58:24-58:36) */
        { Site { function: 18, file: 14, line: 58, column: 24, end_line: 58, end_column: 36 } },
        /* terrane-site-row: site 137: /complete-float-surface::exercise32 (tests/integration/complete-float-surface/case.trn:50:29-50:38) */
        { Site { function: 19, file: 15, line: 50, column: 29, end_line: 50, end_column: 38 } },
        /* terrane-site-row: site 138: /complete-float-surface::exercise32 (tests/integration/complete-float-surface/case.trn:50:67-50:84) */
        { Site { function: 19, file: 15, line: 50, column: 67, end_line: 50, end_column: 84 } },
        /* terrane-site-row: site 139: /complete-float-surface::exercise64 (tests/integration/complete-float-surface/case.trn:115:69-115:86) */
        { Site { function: 20, file: 15, line: 115, column: 69, end_line: 115, end_column: 86 } },
        /* terrane-site-row: site 140: /complete-float-surface::test-scenario (tests/integration/complete-float-surface/case.trn:134:3-134:14) */
        { Site { function: 21, file: 15, line: 134, column: 3, end_line: 134, end_column: 14 } },
        /* terrane-site-row: site 141: /complete-float-surface::test-scenario (tests/integration/complete-float-surface/case.trn:135:3-135:14) */
        { Site { function: 21, file: 15, line: 135, column: 3, end_line: 135, end_column: 14 } },
        /* terrane-site-row: site 142: /contextual-constant-arithmetic::test-scenario (tests/integration/contextual-constant-arithmetic/case.trn:14:17-14:29) */
        { Site { function: 22, file: 16, line: 14, column: 17, end_line: 14, end_column: 29 } },
        /* terrane-site-row: site 143: /core-regex::first-match (tests/integration/core-regex/case.trn:7:10-7:29) */
        { Site { function: 23, file: 17, line: 7, column: 10, end_line: 7, end_column: 29 } },
        /* terrane-site-row: site 144: /core-regex::test-scenario (tests/integration/core-regex/case.trn:22:13-22:75) */
        { Site { function: 24, file: 17, line: 22, column: 13, end_line: 22, end_column: 75 } },
        /* terrane-site-row: site 145: /core-regex::test-scenario (tests/integration/core-regex/case.trn:24:11-24:34) */
        { Site { function: 24, file: 17, line: 24, column: 11, end_line: 24, end_column: 34 } },
        /* terrane-site-row: site 146: /core-regex::test-scenario (tests/integration/core-regex/case.trn:25:11-25:33) */
        { Site { function: 24, file: 17, line: 25, column: 11, end_line: 25, end_column: 33 } },
        /* terrane-site-row: site 147: /core-regex::test-scenario (tests/integration/core-regex/case.trn:26:27-26:55) */
        { Site { function: 24, file: 17, line: 26, column: 27, end_line: 26, end_column: 55 } },
        /* terrane-site-row: site 148: /core-regex::test-scenario (tests/integration/core-regex/case.trn:31:11-31:35) */
        { Site { function: 24, file: 17, line: 31, column: 11, end_line: 31, end_column: 35 } },
        /* terrane-site-row: site 149: /core-regex::test-scenario (tests/integration/core-regex/case.trn:56:9-56:21) */
        { Site { function: 24, file: 17, line: 56, column: 9, end_line: 56, end_column: 21 } },
        /* terrane-site-row: site 150: /core-regex::test-scenario (tests/integration/core-regex/case.trn:60:16-60:66) */
        { Site { function: 24, file: 17, line: 60, column: 16, end_line: 60, end_column: 66 } },
        /* terrane-site-row: site 151: /core-regex::test-scenario (tests/integration/core-regex/case.trn:61:14-61:58) */
        { Site { function: 24, file: 17, line: 61, column: 14, end_line: 61, end_column: 58 } },
        /* terrane-site-row: site 152: /core-regex::test-scenario (tests/integration/core-regex/case.trn:67:11-67:52) */
        { Site { function: 24, file: 17, line: 67, column: 11, end_line: 67, end_column: 52 } },
        /* terrane-site-row: site 153: /core-regex::test-scenario (tests/integration/core-regex/case.trn:69:14-69:53) */
        { Site { function: 24, file: 17, line: 69, column: 14, end_line: 69, end_column: 53 } },
        /* terrane-site-row: site 154: /core-regex::test-scenario (tests/integration/core-regex/case.trn:70:11-70:40) */
        { Site { function: 24, file: 17, line: 70, column: 11, end_line: 70, end_column: 40 } },
        /* terrane-site-row: site 155: /core-regex::test-scenario (tests/integration/core-regex/case.trn:71:11-71:41) */
        { Site { function: 24, file: 17, line: 71, column: 11, end_line: 71, end_column: 41 } },
        /* terrane-site-row: site 156: /core-regex::test-scenario (tests/integration/core-regex/case.trn:72:16-72:42) */
        { Site { function: 24, file: 17, line: 72, column: 16, end_line: 72, end_column: 42 } },
        /* terrane-site-row: site 157: /core-regex::test-scenario (tests/integration/core-regex/case.trn:73:11-73:42) */
        { Site { function: 24, file: 17, line: 73, column: 11, end_line: 73, end_column: 42 } },
        /* terrane-site-row: site 158: /core-regex::test-scenario (tests/integration/core-regex/case.trn:75:15-75:40) */
        { Site { function: 24, file: 17, line: 75, column: 15, end_line: 75, end_column: 40 } },
        /* terrane-site-row: site 159: /core-regex::test-scenario (tests/integration/core-regex/case.trn:78:9-78:33) */
        { Site { function: 24, file: 17, line: 78, column: 9, end_line: 78, end_column: 33 } },
        /* terrane-site-row: site 160: /core-regex::test-scenario (tests/integration/core-regex/case.trn:82:9-82:31) */
        { Site { function: 24, file: 17, line: 82, column: 9, end_line: 82, end_column: 31 } },
        /* terrane-site-row: site 161: /core-regex::test-scenario (tests/integration/core-regex/case.trn:86:9-86:34) */
        { Site { function: 24, file: 17, line: 86, column: 9, end_line: 86, end_column: 34 } },
        /* terrane-site-row: site 162: /core-regex::test-scenario (tests/integration/core-regex/case.trn:89:11-89:35) */
        { Site { function: 24, file: 17, line: 89, column: 11, end_line: 89, end_column: 35 } },
        /* terrane-site-row: site 163: /core-regex::test-scenario (tests/integration/core-regex/case.trn:91:13-91:57) */
        { Site { function: 24, file: 17, line: 91, column: 13, end_line: 91, end_column: 57 } },
        /* terrane-site-row: site 164: /core-regex::test-scenario (tests/integration/core-regex/case.trn:92:11-92:37) */
        { Site { function: 24, file: 17, line: 92, column: 11, end_line: 92, end_column: 37 } },
        /* terrane-site-row: site 165: /core-regex::test-scenario (tests/integration/core-regex/case.trn:94:12-94:28) */
        { Site { function: 24, file: 17, line: 94, column: 12, end_line: 94, end_column: 28 } },
        /* terrane-site-row: site 166: /core-regex::test-scenario (tests/integration/core-regex/case.trn:96:11-96:37) */
        { Site { function: 24, file: 17, line: 96, column: 11, end_line: 96, end_column: 37 } },
        /* terrane-site-row: site 167: /declared-union-reaching-arm::observe (tests/integration/declared-union-reaching-arm/case.trn:15:23-15:24) */
        { Site { function: 25, file: 18, line: 15, column: 23, end_line: 15, end_column: 24 } },
        /* terrane-site-row: site 168: /declared-union-reaching-arm::observe (tests/integration/declared-union-reaching-arm/case.trn:15:16-15:25) */
        { Site { function: 25, file: 18, line: 15, column: 16, end_line: 15, end_column: 25 } },
        /* terrane-site-row: site 169: /exact-float-narrowing::test-scenario (tests/integration/exact-float-narrowing/case.trn:4:20-4:26) */
        { Site { function: 26, file: 19, line: 4, column: 20, end_line: 4, end_column: 26 } },
        /* terrane-site-row: site 170: /explicit-numeric-coercions::test-values (tests/integration/explicit-numeric-coercions/case.trn:10:23-10:38) */
        { Site { function: 27, file: 20, line: 10, column: 23, end_line: 10, end_column: 38 } },
        /* terrane-site-row: site 171: /explicit-numeric-coercions::test-values (tests/integration/explicit-numeric-coercions/case.trn:11:23-11:38) */
        { Site { function: 27, file: 20, line: 11, column: 23, end_line: 11, end_column: 38 } },
        /* terrane-site-row: site 172: /explicit-numeric-coercions::test-values (tests/integration/explicit-numeric-coercions/case.trn:23:22-23:36) */
        { Site { function: 27, file: 20, line: 23, column: 22, end_line: 23, end_column: 36 } },
        /* terrane-site-row: site 173: /explicit-numeric-coercions::test-values (tests/integration/explicit-numeric-coercions/case.trn:29:24-29:41) */
        { Site { function: 27, file: 20, line: 29, column: 24, end_line: 29, end_column: 41 } },
        /* terrane-site-row: site 174: /explicit-numeric-coercions::test-values (tests/integration/explicit-numeric-coercions/case.trn:31:19-31:31) */
        { Site { function: 27, file: 20, line: 31, column: 19, end_line: 31, end_column: 31 } },
        /* terrane-site-row: site 175: /explicit-numeric-coercions::test-values (tests/integration/explicit-numeric-coercions/case.trn:44:26-44:40) */
        { Site { function: 27, file: 20, line: 44, column: 26, end_line: 44, end_column: 40 } },
        /* terrane-site-row: site 176: /explicit-numeric-coercions::test-values (tests/integration/explicit-numeric-coercions/case.trn:50:26-50:42) */
        { Site { function: 27, file: 20, line: 50, column: 26, end_line: 50, end_column: 42 } },
        /* terrane-site-row: site 177: /fixed-integer-float-destination::test-scenario (tests/integration/fixed-integer-float-destination/case.trn:6:28-6:36) */
        { Site { function: 28, file: 21, line: 6, column: 28, end_line: 6, end_column: 36 } },
        /* terrane-site-row: site 178: /fixed-integer-float-destination::test-scenario (tests/integration/fixed-integer-float-destination/case.trn:8:30-8:40) */
        { Site { function: 28, file: 21, line: 8, column: 30, end_line: 8, end_column: 40 } },
        /* terrane-site-row: site 179: /fixed-integer-float-destination::test-scenario (tests/integration/fixed-integer-float-destination/case.trn:10:29-10:38) */
        { Site { function: 28, file: 21, line: 10, column: 29, end_line: 10, end_column: 38 } },
        /* terrane-site-row: site 180: /fixed-integer-float-destination::test-scenario (tests/integration/fixed-integer-float-destination/case.trn:12:31-12:42) */
        { Site { function: 28, file: 21, line: 12, column: 31, end_line: 12, end_column: 42 } },
        /* terrane-site-row: site 181: /fixed-integer-float-destination::test-scenario (tests/integration/fixed-integer-float-destination/case.trn:14:28-14:36) */
        { Site { function: 28, file: 21, line: 14, column: 28, end_line: 14, end_column: 36 } },
        /* terrane-site-row: site 182: /fixed-integer-float-destination::test-scenario (tests/integration/fixed-integer-float-destination/case.trn:16:29-16:52) */
        { Site { function: 28, file: 21, line: 16, column: 29, end_line: 16, end_column: 52 } },
        /* terrane-site-row: site 183: /fixed-integer-float-destination::test-scenario (tests/integration/fixed-integer-float-destination/case.trn:27:26-27:35) */
        { Site { function: 28, file: 21, line: 27, column: 26, end_line: 27, end_column: 35 } },
        /* terrane-site-row: site 184: /fixed-integer-float-destination::test-scenario (tests/integration/fixed-integer-float-destination/case.trn:34:26-34:35) */
        { Site { function: 28, file: 21, line: 34, column: 26, end_line: 34, end_column: 35 } },
        /* terrane-site-row: site 185: /float-narrowing-special-values::test-scenario (tests/integration/float-narrowing-special-values/case.trn:10:27-10:40) */
        { Site { function: 29, file: 22, line: 10, column: 27, end_line: 10, end_column: 40 } },
        /* terrane-site-row: site 186: /float-narrowing-special-values::test-scenario (tests/integration/float-narrowing-special-values/case.trn:11:31-11:48) */
        { Site { function: 29, file: 22, line: 11, column: 31, end_line: 11, end_column: 48 } },
        /* terrane-site-row: site 187: /float-narrowing-special-values::test-scenario (tests/integration/float-narrowing-special-values/case.trn:12:31-12:48) */
        { Site { function: 29, file: 22, line: 12, column: 31, end_line: 12, end_column: 48 } },
        /* terrane-site-row: site 188: /float-narrowing-special-values::test-scenario (tests/integration/float-narrowing-special-values/case.trn:13:30-13:37) */
        { Site { function: 29, file: 22, line: 13, column: 30, end_line: 13, end_column: 37 } },
        /* terrane-site-row: site 189: /foundational-float-math::test-scenario (tests/integration/foundational-float-math/case.trn:13:37-13:38) */
        { Site { function: 30, file: 23, line: 13, column: 37, end_line: 13, end_column: 38 } },
        /* terrane-site-row: site 190: /foundational-float-math::test-scenario (tests/integration/foundational-float-math/case.trn:13:30-13:39) */
        { Site { function: 30, file: 23, line: 13, column: 30, end_line: 13, end_column: 39 } },
        /* terrane-site-row: site 191: /foundational-float-math::test-scenario (tests/integration/foundational-float-math/case.trn:13:55-13:56) */
        { Site { function: 30, file: 23, line: 13, column: 55, end_line: 13, end_column: 56 } },
        /* terrane-site-row: site 192: /foundational-float-math::test-scenario (tests/integration/foundational-float-math/case.trn:13:48-13:57) */
        { Site { function: 30, file: 23, line: 13, column: 48, end_line: 13, end_column: 57 } },
        /* terrane-site-row: site 193: /foundational-float-math::test-scenario (tests/integration/foundational-float-math/case.trn:24:37-24:38) */
        { Site { function: 30, file: 23, line: 24, column: 37, end_line: 24, end_column: 38 } },
        /* terrane-site-row: site 194: /foundational-float-math::test-scenario (tests/integration/foundational-float-math/case.trn:24:30-24:39) */
        { Site { function: 30, file: 23, line: 24, column: 30, end_line: 24, end_column: 39 } },
        /* terrane-site-row: site 195: /foundational-float-math::test-scenario (tests/integration/foundational-float-math/case.trn:24:55-24:56) */
        { Site { function: 30, file: 23, line: 24, column: 55, end_line: 24, end_column: 56 } },
        /* terrane-site-row: site 196: /foundational-float-math::test-scenario (tests/integration/foundational-float-math/case.trn:24:48-24:57) */
        { Site { function: 30, file: 23, line: 24, column: 48, end_line: 24, end_column: 57 } },
        /* terrane-site-row: site 197: /function-value-name-collisions::test-scenario (tests/integration/function-value-name-collisions/case.trn:12:5-12:26) */
        { Site { function: 31, file: 24, line: 12, column: 5, end_line: 12, end_column: 26 } },
        /* terrane-site-row: site 198: /function-value-name-collisions::test-scenario (tests/integration/function-value-name-collisions/case.trn:13:5-13:27) */
        { Site { function: 31, file: 24, line: 13, column: 5, end_line: 13, end_column: 27 } },
        /* terrane-site-row: site 199: /function-value-name-collisions::test-scenario (tests/integration/function-value-name-collisions/case.trn:15:5-15:44) */
        { Site { function: 31, file: 24, line: 15, column: 5, end_line: 15, end_column: 44 } },
        /* terrane-site-row: site 200: /function-value-name-collisions::test-scenario (tests/integration/function-value-name-collisions/case.trn:18:9-18:29) */
        { Site { function: 31, file: 24, line: 18, column: 9, end_line: 18, end_column: 29 } },
        /* terrane-site-row: site 201: /function-value-name-collisions::test-scenario (tests/integration/function-value-name-collisions/case.trn:20:9-20:22) */
        { Site { function: 31, file: 24, line: 20, column: 9, end_line: 20, end_column: 22 } },
        /* terrane-site-row: site 202: /initialized-async-callable-field::bad (tests/integration/initialized-async-callable-field/case.trn:10:5-10:28) */
        { Site { function: 32, file: 25, line: 10, column: 5, end_line: 10, end_column: 28 } },
        /* terrane-site-row: site 203: /initialized-async-callable-field::test-scenario (tests/integration/initialized-async-callable-field/case.trn:15:19-15:25) */
        { Site { function: 33, file: 25, line: 15, column: 19, end_line: 15, end_column: 25 } },
        /* terrane-site-row: site 204: /initialized-async-callable-field::test-scenario (tests/integration/initialized-async-callable-field/case.trn:18:23-18:29) */
        { Site { function: 33, file: 25, line: 18, column: 23, end_line: 18, end_column: 29 } },
        /* terrane-site-row: site 205: /integer-coercions::test-values (tests/integration/integer-coercions/case.trn:6:11-6:14) */
        { Site { function: 34, file: 26, line: 6, column: 11, end_line: 6, end_column: 14 } },
        /* terrane-site-row: site 206: /integer-move::constant-operands (tests/integration/integer-move/case.trn:8:5-8:72) */
        { Site { function: 35, file: 27, line: 8, column: 5, end_line: 8, end_column: 72 } },
        /* terrane-site-row: site 207: /integer-move::constant-operands (tests/integration/integer-move/case.trn:9:5-9:76) */
        { Site { function: 35, file: 27, line: 9, column: 5, end_line: 9, end_column: 76 } },
        /* terrane-site-row: site 208: /integer-move::constant-operands (tests/integration/integer-move/case.trn:10:5-10:78) */
        { Site { function: 35, file: 27, line: 10, column: 5, end_line: 10, end_column: 78 } },
        /* terrane-site-row: site 209: /integer-move::constant-operands (tests/integration/integer-move/case.trn:11:5-11:78) */
        { Site { function: 35, file: 27, line: 11, column: 5, end_line: 11, end_column: 78 } },
        /* terrane-site-row: site 210: /integer-move::constant-operands (tests/integration/integer-move/case.trn:12:5-12:31) */
        { Site { function: 35, file: 27, line: 12, column: 5, end_line: 12, end_column: 31 } },
        /* terrane-site-row: site 211: /integer-move::large (tests/integration/integer-move/case.trn:40:5-40:59) */
        { Site { function: 36, file: 27, line: 40, column: 5, end_line: 40, end_column: 59 } },
        /* terrane-site-row: site 212: /integer-move::large (tests/integration/integer-move/case.trn:41:5-41:28) */
        { Site { function: 36, file: 27, line: 41, column: 5, end_line: 41, end_column: 28 } },
        /* terrane-site-row: site 213: /integer-move::large (tests/integration/integer-move/case.trn:42:5-42:102) */
        { Site { function: 36, file: 27, line: 42, column: 5, end_line: 42, end_column: 102 } },
        /* terrane-site-row: site 214: /integer-move::test-scenario (tests/integration/integer-move/case.trn:56:5-56:25) */
        { Site { function: 37, file: 27, line: 56, column: 5, end_line: 56, end_column: 25 } },
        /* terrane-site-row: site 215: /integer-move::test-scenario (tests/integration/integer-move/case.trn:60:5-60:11) */
        { Site { function: 37, file: 27, line: 60, column: 5, end_line: 60, end_column: 11 } },
        /* terrane-site-row: site 216: /interpolation-key-reference-destinations::test-scenario (tests/integration/interpolation-key-reference-destinations/case.trn:51:5-51:67) */
        { Site { function: 38, file: 28, line: 51, column: 5, end_line: 51, end_column: 67 } },
        /* terrane-site-row: site 217: /interpolation-key-reference-destinations::test-scenario (tests/integration/interpolation-key-reference-destinations/case.trn:52:5-52:55) */
        { Site { function: 38, file: 28, line: 52, column: 5, end_line: 52, end_column: 55 } },
        /* terrane-site-row: site 218: /interpolation-key-reference-destinations::test-scenario (tests/integration/interpolation-key-reference-destinations/case.trn:53:5-53:72) */
        { Site { function: 38, file: 28, line: 53, column: 5, end_line: 53, end_column: 72 } },
        /* terrane-site-row: site 219: /interpolation-key-reference-destinations::test-scenario (tests/integration/interpolation-key-reference-destinations/case.trn:55:5-55:60) */
        { Site { function: 38, file: 28, line: 55, column: 5, end_line: 55, end_column: 60 } },
        /* terrane-site-row: site 220: /interpolation-key-reference-destinations::test-scenario (tests/integration/interpolation-key-reference-destinations/case.trn:57:5-57:85) */
        { Site { function: 38, file: 28, line: 57, column: 5, end_line: 57, end_column: 85 } },
        /* terrane-site-row: site 221: /interpolation-key-reference-destinations::test-scenario (tests/integration/interpolation-key-reference-destinations/case.trn:58:5-58:49) */
        { Site { function: 38, file: 28, line: 58, column: 5, end_line: 58, end_column: 49 } },
        /* terrane-site-row: site 222: /interpolation-key-reference-destinations::test-scenario (tests/integration/interpolation-key-reference-destinations/case.trn:60:5-60:102) */
        { Site { function: 38, file: 28, line: 60, column: 5, end_line: 60, end_column: 102 } },
        /* terrane-site-row: site 223: /interpolation-key-reference-destinations::test-scenario (tests/integration/interpolation-key-reference-destinations/case.trn:61:5-61:50) */
        { Site { function: 38, file: 28, line: 61, column: 5, end_line: 61, end_column: 50 } },
        /* terrane-site-row: site 224: /interpolation-key-reference-destinations::test-scenario (tests/integration/interpolation-key-reference-destinations/case.trn:62:5-62:100) */
        { Site { function: 38, file: 28, line: 62, column: 5, end_line: 62, end_column: 100 } },
        /* terrane-site-row: site 225: /interpolation-key-reference-destinations::test-scenario (tests/integration/interpolation-key-reference-destinations/case.trn:63:5-63:82) */
        { Site { function: 38, file: 28, line: 63, column: 5, end_line: 63, end_column: 82 } },
        /* terrane-site-row: site 226: /interpolation-key-reference-destinations::test-scenario (tests/integration/interpolation-key-reference-destinations/case.trn:64:5-64:68) */
        { Site { function: 38, file: 28, line: 64, column: 5, end_line: 64, end_column: 68 } },
        /* terrane-site-row: site 227: /interpolation-key-reference-destinations::test-scenario (tests/integration/interpolation-key-reference-destinations/case.trn:65:5-65:68) */
        { Site { function: 38, file: 28, line: 65, column: 5, end_line: 65, end_column: 68 } },
        /* terrane-site-row: site 228: /interpolation-key-reference-destinations::test-scenario (tests/integration/interpolation-key-reference-destinations/case.trn:66:5-66:77) */
        { Site { function: 38, file: 28, line: 66, column: 5, end_line: 66, end_column: 77 } },
        /* terrane-site-row: site 229: /live-collection-receiver::get-list (tests/integration/live-collection-receiver/case.trn:30:19-30:33) */
        { Site { function: 39, file: 29, line: 30, column: 19, end_line: 30, end_column: 33 } },
        /* terrane-site-row: site 230: /live-collection-receiver::get-tuple (tests/integration/live-collection-receiver/case.trn:34:20-34:34) */
        { Site { function: 40, file: 29, line: 34, column: 20, end_line: 34, end_column: 34 } },
        /* terrane-site-row: site 231: /live-collection-receiver::test-scenario (tests/integration/live-collection-receiver/case.trn:42:13-42:44) */
        { Site { function: 41, file: 29, line: 42, column: 13, end_line: 42, end_column: 44 } },
        /* terrane-site-row: site 232: /live-collection-receiver::test-scenario (tests/integration/live-collection-receiver/case.trn:44:20-44:42) */
        { Site { function: 41, file: 29, line: 44, column: 20, end_line: 44, end_column: 42 } },
        /* terrane-site-row: site 233: /live-collection-receiver::test-scenario (tests/integration/live-collection-receiver/case.trn:44:12-44:43) */
        { Site { function: 41, file: 29, line: 44, column: 12, end_line: 44, end_column: 43 } },
        /* terrane-site-row: site 234: /live-collection-receiver::test-scenario (tests/integration/live-collection-receiver/case.trn:46:13-46:40) */
        { Site { function: 41, file: 29, line: 46, column: 13, end_line: 46, end_column: 40 } },
        /* terrane-site-row: site 235: /live-collection-receiver::test-scenario (tests/integration/live-collection-receiver/case.trn:50:13-50:30) */
        { Site { function: 41, file: 29, line: 50, column: 13, end_line: 50, end_column: 30 } },
        /* terrane-site-row: site 236: /live-collection-receiver::test-scenario (tests/integration/live-collection-receiver/case.trn:50:50-50:59) */
        { Site { function: 41, file: 29, line: 50, column: 50, end_line: 50, end_column: 59 } },
        /* terrane-site-row: site 237: /live-collection-receiver::test-scenario (tests/integration/live-collection-receiver/case.trn:50:13-50:60) */
        { Site { function: 41, file: 29, line: 50, column: 13, end_line: 50, end_column: 60 } },
        /* terrane-site-row: site 238: /live-collection-receiver::test-scenario (tests/integration/live-collection-receiver/case.trn:51:12-51:21) */
        { Site { function: 41, file: 29, line: 51, column: 12, end_line: 51, end_column: 21 } },
        /* terrane-site-row: site 239: /live-collection-receiver::test-scenario (tests/integration/live-collection-receiver/case.trn:51:35-51:44) */
        { Site { function: 41, file: 29, line: 51, column: 35, end_line: 51, end_column: 44 } },
        /* terrane-site-row: site 240: /live-collection-receiver::test-scenario (tests/integration/live-collection-receiver/case.trn:54:13-54:48) */
        { Site { function: 41, file: 29, line: 54, column: 13, end_line: 54, end_column: 48 } },
        /* terrane-site-row: site 241: /live-collection-receiver::test-scenario (tests/integration/live-collection-receiver/case.trn:58:12-58:45) */
        { Site { function: 41, file: 29, line: 58, column: 12, end_line: 58, end_column: 45 } },
        /* terrane-site-row: site 242: /live-collection-receiver::test-scenario (tests/integration/live-collection-receiver/case.trn:59:12-59:23) */
        { Site { function: 41, file: 29, line: 59, column: 12, end_line: 59, end_column: 23 } },
        /* terrane-site-row: site 243: /live-collection-receiver::test-scenario (tests/integration/live-collection-receiver/case.trn:61:13-61:46) */
        { Site { function: 41, file: 29, line: 61, column: 13, end_line: 61, end_column: 46 } },
        /* terrane-site-row: site 244: /live-collection-receiver::test-scenario (tests/integration/live-collection-receiver/case.trn:62:12-62:23) */
        { Site { function: 41, file: 29, line: 62, column: 12, end_line: 62, end_column: 23 } },
        /* terrane-site-row: site 245: /live-collection-receiver::test-scenario (tests/integration/live-collection-receiver/case.trn:64:13-64:46) */
        { Site { function: 41, file: 29, line: 64, column: 13, end_line: 64, end_column: 46 } },
        /* terrane-site-row: site 246: /live-collection-receiver::test-scenario (tests/integration/live-collection-receiver/case.trn:65:12-65:23) */
        { Site { function: 41, file: 29, line: 65, column: 12, end_line: 65, end_column: 23 } },
        /* terrane-site-row: site 247: /live-collection-receiver::test-scenario (tests/integration/live-collection-receiver/case.trn:67:17-67:26) */
        { Site { function: 41, file: 29, line: 67, column: 17, end_line: 67, end_column: 26 } },
        /* terrane-site-row: site 248: /live-collection-receiver::test-scenario (tests/integration/live-collection-receiver/case.trn:67:17-67:42) */
        { Site { function: 41, file: 29, line: 67, column: 17, end_line: 67, end_column: 42 } },
        /* terrane-site-row: site 249: /live-collection-receiver::test-scenario (tests/integration/live-collection-receiver/case.trn:71:18-71:37) */
        { Site { function: 41, file: 29, line: 71, column: 18, end_line: 71, end_column: 37 } },
        /* terrane-site-row: site 250: /live-collection-receiver::test-scenario (tests/integration/live-collection-receiver/case.trn:71:17-71:54) */
        { Site { function: 41, file: 29, line: 71, column: 17, end_line: 71, end_column: 54 } },
        /* terrane-site-row: site 251: /live-collection-receiver::test-scenario (tests/integration/live-collection-receiver/case.trn:74:14-74:28) */
        { Site { function: 41, file: 29, line: 74, column: 14, end_line: 74, end_column: 28 } },
        /* terrane-site-row: site 252: /live-collection-receiver::test-scenario (tests/integration/live-collection-receiver/case.trn:74:13-74:44) */
        { Site { function: 41, file: 29, line: 74, column: 13, end_line: 74, end_column: 44 } },
        /* terrane-site-row: site 253: /local-collection-capture::local (tests/integration/local-collection-capture/case.trn:13:26-13:27) */
        { Site { function: 42, file: 30, line: 13, column: 26, end_line: 13, end_column: 27 } },
        /* terrane-site-row: site 254: /local-collection-capture::local (tests/integration/local-collection-capture/case.trn:13:16-13:28) */
        { Site { function: 42, file: 30, line: 13, column: 16, end_line: 13, end_column: 28 } },
        /* terrane-site-row: site 255: /local-collection-capture::test-scenario (tests/integration/local-collection-capture/case.trn:22:26-22:27) */
        { Site { function: 43, file: 30, line: 22, column: 26, end_line: 22, end_column: 27 } },
        /* terrane-site-row: site 256: /local-collection-capture::test-scenario (tests/integration/local-collection-capture/case.trn:22:16-22:28) */
        { Site { function: 43, file: 30, line: 22, column: 16, end_line: 22, end_column: 28 } },
        /* terrane-site-row: site 257: /map-entry-destructuring::test-scenario (tests/integration/map-entry-destructuring/case.trn:11:10-11:26) */
        { Site { function: 44, file: 31, line: 11, column: 10, end_line: 11, end_column: 26 } },
        /* terrane-site-row: site 258: /map-entry-destructuring::test-scenario (tests/integration/map-entry-destructuring/case.trn:11:28-11:45) */
        { Site { function: 44, file: 31, line: 11, column: 28, end_line: 11, end_column: 45 } },
        /* terrane-site-row: site 259: /map-key-removal::test-scenario (tests/integration/map-key-removal/case.trn:15:17-15:41) */
        { Site { function: 45, file: 32, line: 15, column: 17, end_line: 15, end_column: 41 } },
        /* terrane-site-row: site 260: /map-key-removal::test-scenario (tests/integration/map-key-removal/case.trn:25:5-25:30) */
        { Site { function: 45, file: 32, line: 25, column: 5, end_line: 25, end_column: 30 } },
        /* terrane-site-row: site 261: /map-key-removal::test-scenario (tests/integration/map-key-removal/case.trn:31:11-31:37) */
        { Site { function: 45, file: 32, line: 31, column: 11, end_line: 31, end_column: 37 } },
        /* terrane-site-row: site 262: /map-key-removal::test-scenario (tests/integration/map-key-removal/case.trn:40:3-40:35) */
        { Site { function: 45, file: 32, line: 40, column: 3, end_line: 40, end_column: 35 } },
        /* terrane-site-row: site 263: /map-key-removal::test-scenario (tests/integration/map-key-removal/case.trn:44:3-44:24) */
        { Site { function: 45, file: 32, line: 44, column: 3, end_line: 44, end_column: 24 } },
        /* terrane-site-row: site 264: /map-key-removal::test-scenario (tests/integration/map-key-removal/case.trn:49:29-49:50) */
        { Site { function: 45, file: 32, line: 49, column: 29, end_line: 49, end_column: 50 } },
        /* terrane-site-row: site 265: /map-key-removal::test-scenario (tests/integration/map-key-removal/case.trn:51:20-51:40) */
        { Site { function: 45, file: 32, line: 51, column: 20, end_line: 51, end_column: 40 } },
        /* terrane-site-row: site 266: /mixed-width-arithmetic::test-values (tests/integration/mixed-width-arithmetic/case.trn:7:17-7:29) */
        { Site { function: 46, file: 33, line: 7, column: 17, end_line: 7, end_column: 29 } },
        /* terrane-site-row: site 267: /mixed-width-arithmetic::test-values (tests/integration/mixed-width-arithmetic/case.trn:8:20-8:35) */
        { Site { function: 46, file: 33, line: 8, column: 20, end_line: 8, end_column: 35 } },
        /* terrane-site-row: site 268: /mutable-reference-capture-reuse::test-scenario (tests/integration/mutable-reference-capture-reuse/case.trn:8:17-8:18) */
        { Site { function: 47, file: 34, line: 8, column: 17, end_line: 8, end_column: 18 } },
        /* terrane-site-row: site 269: /mutable-reference-capture-reuse::test-scenario (tests/integration/mutable-reference-capture-reuse/case.trn:8:10-8:19) */
        { Site { function: 47, file: 34, line: 8, column: 10, end_line: 8, end_column: 19 } },
        /* terrane-site-row: site 270: /mutable-reference-capture-reuse::test-scenario (tests/integration/mutable-reference-capture-reuse/case.trn:8:34-8:35) */
        { Site { function: 47, file: 34, line: 8, column: 34, end_line: 8, end_column: 35 } },
        /* terrane-site-row: site 271: /mutable-reference-capture-reuse::test-scenario (tests/integration/mutable-reference-capture-reuse/case.trn:8:27-8:36) */
        { Site { function: 47, file: 34, line: 8, column: 27, end_line: 8, end_column: 36 } },
        /* terrane-site-row: site 272: /mutable-reference-capture-reuse::test-scenario (tests/integration/mutable-reference-capture-reuse/case.trn:8:51-8:52) */
        { Site { function: 47, file: 34, line: 8, column: 51, end_line: 8, end_column: 52 } },
        /* terrane-site-row: site 273: /mutable-reference-capture-reuse::test-scenario (tests/integration/mutable-reference-capture-reuse/case.trn:8:44-8:53) */
        { Site { function: 47, file: 34, line: 8, column: 44, end_line: 8, end_column: 53 } },
        /* terrane-site-row: site 274: /namespace-scalar-storage (tests/integration/namespace-scalar-storage/case.trn:9:17-9:34) */
        { Site { function: 48, file: 35, line: 9, column: 17, end_line: 9, end_column: 34 } },
        /* terrane-site-row: site 275: /narrowed-optional-throwing-callable::bad (tests/integration/narrowed-optional-throwing-callable/case.trn:8:5-8:28) */
        { Site { function: 49, file: 36, line: 8, column: 5, end_line: 8, end_column: 28 } },
        /* terrane-site-row: site 276: /narrowed-optional-throwing-callable::test-scenario (tests/integration/narrowed-optional-throwing-callable/case.trn:13:21-13:30) */
        { Site { function: 50, file: 36, line: 13, column: 21, end_line: 13, end_column: 30 } },
        /* terrane-site-row: site 277: /negative-wrapped-shift::test-scenario (tests/integration/negative-wrapped-shift/case.trn:6:13-6:38) */
        { Site { function: 51, file: 37, line: 6, column: 13, end_line: 6, end_column: 38 } },
        /* terrane-site-row: site 278: /nested-call-and-receiver-loans::test-scenario (tests/integration/nested-call-and-receiver-loans/case.trn:38:28-38:29) */
        { Site { function: 52, file: 38, line: 38, column: 28, end_line: 38, end_column: 29 } },
        /* terrane-site-row: site 279: /nested-call-and-receiver-loans::test-scenario (tests/integration/nested-call-and-receiver-loans/case.trn:38:12-38:30) */
        { Site { function: 52, file: 38, line: 38, column: 12, end_line: 38, end_column: 30 } },
        /* terrane-site-row: site 280: /nested-call-and-receiver-loans::test-scenario (tests/integration/nested-call-and-receiver-loans/case.trn:39:28-39:29) */
        { Site { function: 52, file: 38, line: 39, column: 28, end_line: 39, end_column: 29 } },
        /* terrane-site-row: site 281: /nested-call-and-receiver-loans::test-scenario (tests/integration/nested-call-and-receiver-loans/case.trn:39:12-39:30) */
        { Site { function: 52, file: 38, line: 39, column: 12, end_line: 39, end_column: 30 } },
        /* terrane-site-row: site 282: /null-byte-literal::test-scenario (tests/integration/null-byte-literal/case.trn:6:23-6:39) */
        { Site { function: 53, file: 39, line: 6, column: 23, end_line: 6, end_column: 39 } },
        /* terrane-site-row: site 283: /numeric-destination-conversion::test-values (tests/integration/numeric-destination-conversion/case.trn:11:23-11:28) */
        { Site { function: 54, file: 40, line: 11, column: 23, end_line: 11, end_column: 28 } },
        /* terrane-site-row: site 284: /numeric-destination-conversion::test-values (tests/integration/numeric-destination-conversion/case.trn:13:19-13:24) */
        { Site { function: 54, file: 40, line: 13, column: 19, end_line: 13, end_column: 24 } },
        /* terrane-site-row: site 285: /numeric-destination-conversion::test-values (tests/integration/numeric-destination-conversion/case.trn:27:10-27:19) */
        { Site { function: 54, file: 40, line: 27, column: 10, end_line: 27, end_column: 19 } },
        /* terrane-site-row: site 286: /owned-copy-collection-capture::go (tests/integration/owned-copy-collection-capture/case.trn:15:22-15:23) */
        { Site { function: 55, file: 41, line: 15, column: 22, end_line: 15, end_column: 23 } },
        /* terrane-site-row: site 287: /owned-copy-collection-capture::go (tests/integration/owned-copy-collection-capture/case.trn:15:16-15:24) */
        { Site { function: 55, file: 41, line: 15, column: 16, end_line: 15, end_column: 24 } },
        /* terrane-site-row: site 288: /parse-radix-families::from-hex (tests/integration/parse-radix-families/case.trn:4:10-4:26) */
        { Site { function: 56, file: 42, line: 4, column: 10, end_line: 4, end_column: 26 } },
        /* terrane-site-row: site 289: /parse-radix-families::fail (tests/integration/parse-radix-families/case.trn:7:3-7:23) */
        { Site { function: 57, file: 42, line: 7, column: 3, end_line: 7, end_column: 23 } },
        /* terrane-site-row: site 290: /parse-radix-families::test-scenario (tests/integration/parse-radix-families/case.trn:15:16-15:36) */
        { Site { function: 58, file: 42, line: 15, column: 16, end_line: 15, end_column: 36 } },
        /* terrane-site-row: site 291: /parse-radix-families::test-scenario (tests/integration/parse-radix-families/case.trn:18:11-18:26) */
        { Site { function: 58, file: 42, line: 18, column: 11, end_line: 18, end_column: 26 } },
        /* terrane-site-row: site 292: /parse-radix-families::test-scenario (tests/integration/parse-radix-families/case.trn:22:11-22:27) */
        { Site { function: 58, file: 42, line: 22, column: 11, end_line: 22, end_column: 27 } },
        /* terrane-site-row: site 293: /parse-radix-families::test-scenario (tests/integration/parse-radix-families/case.trn:24:11-24:26) */
        { Site { function: 58, file: 42, line: 24, column: 11, end_line: 24, end_column: 26 } },
        /* terrane-site-row: site 294: /parse-radix-families::test-scenario (tests/integration/parse-radix-families/case.trn:27:11-27:27) */
        { Site { function: 58, file: 42, line: 27, column: 11, end_line: 27, end_column: 27 } },
        /* terrane-site-row: site 295: /parse-radix-families::test-scenario (tests/integration/parse-radix-families/case.trn:29:11-29:50) */
        { Site { function: 58, file: 42, line: 29, column: 11, end_line: 29, end_column: 50 } },
        /* terrane-site-row: site 296: /parse-radix-families::test-scenario (tests/integration/parse-radix-families/case.trn:30:11-30:31) */
        { Site { function: 58, file: 42, line: 30, column: 11, end_line: 30, end_column: 31 } },
        /* terrane-site-row: site 297: /parse-radix-families::test-scenario (tests/integration/parse-radix-families/case.trn:33:13-33:30) */
        { Site { function: 58, file: 42, line: 33, column: 13, end_line: 33, end_column: 30 } },
        /* terrane-site-row: site 298: /pipeline-borrowed-callbacks::collect-other (tests/integration/pipeline-borrowed-callbacks/case.trn:20:19-20:20) */
        { Site { function: 59, file: 43, line: 20, column: 19, end_line: 20, end_column: 20 } },
        /* terrane-site-row: site 299: /pipeline-borrowed-callbacks::collect-other (tests/integration/pipeline-borrowed-callbacks/case.trn:20:12-20:21) */
        { Site { function: 59, file: 43, line: 20, column: 12, end_line: 20, end_column: 21 } },
        /* terrane-site-row: site 300: /pipeline-borrowed-callbacks::collect-other (tests/integration/pipeline-borrowed-callbacks/case.trn:20:35-20:36) */
        { Site { function: 59, file: 43, line: 20, column: 35, end_line: 20, end_column: 36 } },
        /* terrane-site-row: site 301: /pipeline-borrowed-callbacks::collect-other (tests/integration/pipeline-borrowed-callbacks/case.trn:20:28-20:37) */
        { Site { function: 59, file: 43, line: 20, column: 28, end_line: 20, end_column: 37 } },
        /* terrane-site-row: site 302: /pipeline-borrowed-callbacks::collect-other (tests/integration/pipeline-borrowed-callbacks/case.trn:29:27-29:28) */
        { Site { function: 59, file: 43, line: 29, column: 27, end_line: 29, end_column: 28 } },
        /* terrane-site-row: site 303: /pipeline-borrowed-callbacks::collect-other (tests/integration/pipeline-borrowed-callbacks/case.trn:29:12-29:29) */
        { Site { function: 59, file: 43, line: 29, column: 12, end_line: 29, end_column: 29 } },
        /* terrane-site-row: site 304: /pipeline-borrowed-callbacks::collect-other (tests/integration/pipeline-borrowed-callbacks/case.trn:52:22-52:23) */
        { Site { function: 59, file: 43, line: 52, column: 22, end_line: 52, end_column: 23 } },
        /* terrane-site-row: site 305: /pipeline-borrowed-callbacks::collect-other (tests/integration/pipeline-borrowed-callbacks/case.trn:52:12-52:24) */
        { Site { function: 59, file: 43, line: 52, column: 12, end_line: 52, end_column: 24 } },
        /* terrane-site-row: site 306: /pipeline-borrowed-callbacks::observe-state (tests/integration/pipeline-borrowed-callbacks/case.trn:70:18-70:19) */
        { Site { function: 60, file: 43, line: 70, column: 18, end_line: 70, end_column: 19 } },
        /* terrane-site-row: site 307: /pipeline-borrowed-callbacks::observe-state (tests/integration/pipeline-borrowed-callbacks/case.trn:70:12-70:20) */
        { Site { function: 60, file: 43, line: 70, column: 12, end_line: 70, end_column: 20 } },
        /* terrane-site-row: site 308: /pipeline-borrowed-callbacks::observe-state (tests/integration/pipeline-borrowed-callbacks/case.trn:70:34-70:35) */
        { Site { function: 60, file: 43, line: 70, column: 34, end_line: 70, end_column: 35 } },
        /* terrane-site-row: site 309: /pipeline-borrowed-callbacks::observe-state (tests/integration/pipeline-borrowed-callbacks/case.trn:70:27-70:36) */
        { Site { function: 60, file: 43, line: 70, column: 27, end_line: 70, end_column: 36 } },
        /* terrane-site-row: site 310: /positioned-yaml-events::failure (tests/integration/positioned-yaml-events/case.trn:7:5-7:51) */
        { Site { function: 61, file: 44, line: 7, column: 5, end_line: 7, end_column: 51 } },
        /* terrane-site-row: site 311: /positioned-yaml-events::failure (tests/integration/positioned-yaml-events/case.trn:8:5-8:49) */
        { Site { function: 61, file: 44, line: 8, column: 5, end_line: 8, end_column: 49 } },
        /* terrane-site-row: site 312: /positioned-yaml-events::failure (tests/integration/positioned-yaml-events/case.trn:9:5-9:52) */
        { Site { function: 61, file: 44, line: 9, column: 5, end_line: 9, end_column: 52 } },
        /* terrane-site-row: site 313: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:15:48-15:49) */
        { Site { function: 62, file: 44, line: 15, column: 48, end_line: 15, end_column: 49 } },
        /* terrane-site-row: site 314: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:15:35-15:50) */
        { Site { function: 62, file: 44, line: 15, column: 35, end_line: 15, end_column: 50 } },
        /* terrane-site-row: site 315: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:15:5-15:55) */
        { Site { function: 62, file: 44, line: 15, column: 5, end_line: 15, end_column: 55 } },
        /* terrane-site-row: site 316: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:16:5-16:74) */
        { Site { function: 62, file: 44, line: 16, column: 5, end_line: 16, end_column: 74 } },
        /* terrane-site-row: site 317: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:18:13-18:22) */
        { Site { function: 62, file: 44, line: 18, column: 13, end_line: 18, end_column: 22 } },
        /* terrane-site-row: site 318: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:18:44-18:53) */
        { Site { function: 62, file: 44, line: 18, column: 44, end_line: 18, end_column: 53 } },
        /* terrane-site-row: site 319: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:18:77-18:86) */
        { Site { function: 62, file: 44, line: 18, column: 77, end_line: 18, end_column: 86 } },
        /* terrane-site-row: site 320: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:18:5-18:100) */
        { Site { function: 62, file: 44, line: 18, column: 5, end_line: 18, end_column: 100 } },
        /* terrane-site-row: site 321: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:19:13-19:22) */
        { Site { function: 62, file: 44, line: 19, column: 13, end_line: 19, end_column: 22 } },
        /* terrane-site-row: site 322: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:19:39-19:48) */
        { Site { function: 62, file: 44, line: 19, column: 39, end_line: 19, end_column: 48 } },
        /* terrane-site-row: site 323: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:19:70-19:79) */
        { Site { function: 62, file: 44, line: 19, column: 70, end_line: 19, end_column: 79 } },
        /* terrane-site-row: site 324: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:19:95-19:104) */
        { Site { function: 62, file: 44, line: 19, column: 95, end_line: 19, end_column: 104 } },
        /* terrane-site-row: site 325: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:19:5-19:113) */
        { Site { function: 62, file: 44, line: 19, column: 5, end_line: 19, end_column: 113 } },
        /* terrane-site-row: site 326: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:20:31-20:32) */
        { Site { function: 62, file: 44, line: 20, column: 31, end_line: 20, end_column: 32 } },
        /* terrane-site-row: site 327: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:20:24-20:33) */
        { Site { function: 62, file: 44, line: 20, column: 24, end_line: 20, end_column: 33 } },
        /* terrane-site-row: site 328: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:21:5-21:99) */
        { Site { function: 62, file: 44, line: 21, column: 5, end_line: 21, end_column: 99 } },
        /* terrane-site-row: site 329: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:22:13-22:22) */
        { Site { function: 62, file: 44, line: 22, column: 13, end_line: 22, end_column: 22 } },
        /* terrane-site-row: site 330: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:22:39-22:48) */
        { Site { function: 62, file: 44, line: 22, column: 39, end_line: 22, end_column: 48 } },
        /* terrane-site-row: site 331: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:22:63-22:72) */
        { Site { function: 62, file: 44, line: 22, column: 63, end_line: 22, end_column: 72 } },
        /* terrane-site-row: site 332: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:22:89-22:98) */
        { Site { function: 62, file: 44, line: 22, column: 89, end_line: 22, end_column: 98 } },
        /* terrane-site-row: site 333: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:22:5-22:108) */
        { Site { function: 62, file: 44, line: 22, column: 5, end_line: 22, end_column: 108 } },
        /* terrane-site-row: site 334: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:23:13-23:22) */
        { Site { function: 62, file: 44, line: 23, column: 13, end_line: 23, end_column: 22 } },
        /* terrane-site-row: site 335: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:23:42-23:51) */
        { Site { function: 62, file: 44, line: 23, column: 42, end_line: 23, end_column: 51 } },
        /* terrane-site-row: site 336: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:23:74-23:83) */
        { Site { function: 62, file: 44, line: 23, column: 74, end_line: 23, end_column: 83 } },
        /* terrane-site-row: site 337: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:23:5-23:96) */
        { Site { function: 62, file: 44, line: 23, column: 5, end_line: 23, end_column: 96 } },
        /* terrane-site-row: site 338: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:24:13-24:22) */
        { Site { function: 62, file: 44, line: 24, column: 13, end_line: 24, end_column: 22 } },
        /* terrane-site-row: site 339: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:24:45-24:54) */
        { Site { function: 62, file: 44, line: 24, column: 45, end_line: 24, end_column: 54 } },
        /* terrane-site-row: site 340: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:24:82-24:91) */
        { Site { function: 62, file: 44, line: 24, column: 82, end_line: 24, end_column: 91 } },
        /* terrane-site-row: site 341: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:24:5-24:112) */
        { Site { function: 62, file: 44, line: 24, column: 5, end_line: 24, end_column: 112 } },
        /* terrane-site-row: site 342: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:25:5-25:72) */
        { Site { function: 62, file: 44, line: 25, column: 5, end_line: 25, end_column: 72 } },
        /* terrane-site-row: site 343: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:29:5-29:31) */
        { Site { function: 62, file: 44, line: 29, column: 5, end_line: 29, end_column: 31 } },
        /* terrane-site-row: site 344: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:31:13-31:21) */
        { Site { function: 62, file: 44, line: 31, column: 13, end_line: 31, end_column: 21 } },
        /* terrane-site-row: site 345: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:31:41-31:49) */
        { Site { function: 62, file: 44, line: 31, column: 41, end_line: 31, end_column: 49 } },
        /* terrane-site-row: site 346: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:31:70-31:78) */
        { Site { function: 62, file: 44, line: 31, column: 70, end_line: 31, end_column: 78 } },
        /* terrane-site-row: site 347: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:31:5-31:89) */
        { Site { function: 62, file: 44, line: 31, column: 5, end_line: 31, end_column: 89 } },
        /* terrane-site-row: site 348: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:32:13-32:21) */
        { Site { function: 62, file: 44, line: 32, column: 13, end_line: 32, end_column: 21 } },
        /* terrane-site-row: site 349: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:32:37-32:45) */
        { Site { function: 62, file: 44, line: 32, column: 37, end_line: 32, end_column: 45 } },
        /* terrane-site-row: site 350: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:32:5-32:55) */
        { Site { function: 62, file: 44, line: 32, column: 5, end_line: 32, end_column: 55 } },
        /* terrane-site-row: site 351: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:33:13-33:21) */
        { Site { function: 62, file: 44, line: 33, column: 13, end_line: 33, end_column: 21 } },
        /* terrane-site-row: site 352: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:33:42-33:50) */
        { Site { function: 62, file: 44, line: 33, column: 42, end_line: 33, end_column: 50 } },
        /* terrane-site-row: site 353: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:33:61-33:69) */
        { Site { function: 62, file: 44, line: 33, column: 61, end_line: 33, end_column: 69 } },
        /* terrane-site-row: site 354: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:33:81-33:89) */
        { Site { function: 62, file: 44, line: 33, column: 81, end_line: 33, end_column: 89 } },
        /* terrane-site-row: site 355: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:33:5-33:101) */
        { Site { function: 62, file: 44, line: 33, column: 5, end_line: 33, end_column: 101 } },
        /* terrane-site-row: site 356: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:34:13-34:21) */
        { Site { function: 62, file: 44, line: 34, column: 13, end_line: 34, end_column: 21 } },
        /* terrane-site-row: site 357: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:34:41-34:49) */
        { Site { function: 62, file: 44, line: 34, column: 41, end_line: 34, end_column: 49 } },
        /* terrane-site-row: site 358: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:34:67-34:75) */
        { Site { function: 62, file: 44, line: 34, column: 67, end_line: 34, end_column: 75 } },
        /* terrane-site-row: site 359: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:34:5-34:87) */
        { Site { function: 62, file: 44, line: 34, column: 5, end_line: 34, end_column: 87 } },
        /* terrane-site-row: site 360: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:35:13-35:21) */
        { Site { function: 62, file: 44, line: 35, column: 13, end_line: 35, end_column: 21 } },
        /* terrane-site-row: site 361: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:35:45-35:53) */
        { Site { function: 62, file: 44, line: 35, column: 45, end_line: 35, end_column: 53 } },
        /* terrane-site-row: site 362: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:35:81-35:89) */
        { Site { function: 62, file: 44, line: 35, column: 81, end_line: 35, end_column: 89 } },
        /* terrane-site-row: site 363: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:35:5-35:108) */
        { Site { function: 62, file: 44, line: 35, column: 5, end_line: 35, end_column: 108 } },
        /* terrane-site-row: site 364: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:36:13-36:21) */
        { Site { function: 62, file: 44, line: 36, column: 13, end_line: 36, end_column: 21 } },
        /* terrane-site-row: site 365: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:36:36-36:44) */
        { Site { function: 62, file: 44, line: 36, column: 36, end_line: 36, end_column: 44 } },
        /* terrane-site-row: site 366: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:36:5-36:56) */
        { Site { function: 62, file: 44, line: 36, column: 5, end_line: 36, end_column: 56 } },
        /* terrane-site-row: site 367: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:37:5-37:67) */
        { Site { function: 62, file: 44, line: 37, column: 5, end_line: 37, end_column: 67 } },
        /* terrane-site-row: site 368: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:38:5-38:54) */
        { Site { function: 62, file: 44, line: 38, column: 5, end_line: 38, end_column: 54 } },
        /* terrane-site-row: site 369: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:39:5-39:45) */
        { Site { function: 62, file: 44, line: 39, column: 5, end_line: 39, end_column: 45 } },
        /* terrane-site-row: site 370: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:40:5-40:50) */
        { Site { function: 62, file: 44, line: 40, column: 5, end_line: 40, end_column: 50 } },
        /* terrane-site-row: site 371: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:42:5-42:33) */
        { Site { function: 62, file: 44, line: 42, column: 5, end_line: 42, end_column: 33 } },
        /* terrane-site-row: site 372: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:43:5-43:54) */
        { Site { function: 62, file: 44, line: 43, column: 5, end_line: 43, end_column: 54 } },
        /* terrane-site-row: site 373: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:48:34-48:49) */
        { Site { function: 62, file: 44, line: 48, column: 34, end_line: 48, end_column: 49 } },
        /* terrane-site-row: site 374: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:48:5-48:70) */
        { Site { function: 62, file: 44, line: 48, column: 5, end_line: 48, end_column: 70 } },
        /* terrane-site-row: site 375: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:49:5-49:52) */
        { Site { function: 62, file: 44, line: 49, column: 5, end_line: 49, end_column: 52 } },
        /* terrane-site-row: site 376: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:50:5-50:52) */
        { Site { function: 62, file: 44, line: 50, column: 5, end_line: 50, end_column: 52 } },
        /* terrane-site-row: site 377: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:52:5-52:28) */
        { Site { function: 62, file: 44, line: 52, column: 5, end_line: 52, end_column: 28 } },
        /* terrane-site-row: site 378: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:53:42-53:57) */
        { Site { function: 62, file: 44, line: 53, column: 42, end_line: 53, end_column: 57 } },
        /* terrane-site-row: site 379: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:53:5-53:80) */
        { Site { function: 62, file: 44, line: 53, column: 5, end_line: 53, end_column: 80 } },
        /* terrane-site-row: site 380: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:54:5-54:52) */
        { Site { function: 62, file: 44, line: 54, column: 5, end_line: 54, end_column: 52 } },
        /* terrane-site-row: site 381: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:55:5-55:44) */
        { Site { function: 62, file: 44, line: 55, column: 5, end_line: 55, end_column: 44 } },
        /* terrane-site-row: site 382: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:56:5-56:45) */
        { Site { function: 62, file: 44, line: 56, column: 5, end_line: 56, end_column: 45 } },
        /* terrane-site-row: site 383: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:58:35-58:51) */
        { Site { function: 62, file: 44, line: 58, column: 35, end_line: 58, end_column: 51 } },
        /* terrane-site-row: site 384: /positioned-yaml-events::test-scenario (tests/integration/positioned-yaml-events/case.trn:58:5-58:66) */
        { Site { function: 62, file: 44, line: 58, column: 5, end_line: 58, end_column: 66 } },
        /* terrane-site-row: site 385: /quoted-interpolation::interpolate (tests/integration/quoted-interpolation/case.trn:45:9-45:39) */
        { Site { function: 63, file: 45, line: 45, column: 9, end_line: 45, end_column: 39 } },
        /* terrane-site-row: site 386: /quoted-interpolation::generic-text (tests/integration/quoted-interpolation/case.trn:67:22-67:27) */
        { Site { function: 64, file: 45, line: 67, column: 22, end_line: 67, end_column: 27 } },
        /* terrane-site-row: site 387: /quoted-interpolation::generic-key (tests/integration/quoted-interpolation/case.trn:70:20-70:25) */
        { Site { function: 65, file: 45, line: 70, column: 20, end_line: 70, end_column: 25 } },
        /* terrane-site-row: site 388: /quoted-interpolation::borrowed-text (tests/integration/quoted-interpolation/case.trn:83:23-83:28) */
        { Site { function: 66, file: 45, line: 83, column: 23, end_line: 83, end_column: 28 } },
        /* terrane-site-row: site 389: /quoted-interpolation::erased-text (tests/integration/quoted-interpolation/case.trn:86:21-86:26) */
        { Site { function: 67, file: 45, line: 86, column: 21, end_line: 86, end_column: 26 } },
        /* terrane-site-row: site 390: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:90:5-90:70) */
        { Site { function: 68, file: 45, line: 90, column: 5, end_line: 90, end_column: 70 } },
        /* terrane-site-row: site 391: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:91:5-91:53) */
        { Site { function: 68, file: 45, line: 91, column: 5, end_line: 91, end_column: 53 } },
        /* terrane-site-row: site 392: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:92:5-92:57) */
        { Site { function: 68, file: 45, line: 92, column: 5, end_line: 92, end_column: 57 } },
        /* terrane-site-row: site 393: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:93:5-93:46) */
        { Site { function: 68, file: 45, line: 93, column: 5, end_line: 93, end_column: 46 } },
        /* terrane-site-row: site 394: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:94:5-94:64) */
        { Site { function: 68, file: 45, line: 94, column: 5, end_line: 94, end_column: 64 } },
        /* terrane-site-row: site 395: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:95:5-95:83) */
        { Site { function: 68, file: 45, line: 95, column: 5, end_line: 95, end_column: 83 } },
        /* terrane-site-row: site 396: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:96:5-96:88) */
        { Site { function: 68, file: 45, line: 96, column: 5, end_line: 96, end_column: 88 } },
        /* terrane-site-row: site 397: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:97:5-97:86) */
        { Site { function: 68, file: 45, line: 97, column: 5, end_line: 97, end_column: 86 } },
        /* terrane-site-row: site 398: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:98:5-98:51) */
        { Site { function: 68, file: 45, line: 98, column: 5, end_line: 98, end_column: 51 } },
        /* terrane-site-row: site 399: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:99:5-99:93) */
        { Site { function: 68, file: 45, line: 99, column: 5, end_line: 99, end_column: 93 } },
        /* terrane-site-row: site 400: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:100:5-100:72) */
        { Site { function: 68, file: 45, line: 100, column: 5, end_line: 100, end_column: 72 } },
        /* terrane-site-row: site 401: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:101:5-101:42) */
        { Site { function: 68, file: 45, line: 101, column: 5, end_line: 101, end_column: 42 } },
        /* terrane-site-row: site 402: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:102:5-102:35) */
        { Site { function: 68, file: 45, line: 102, column: 5, end_line: 102, end_column: 35 } },
        /* terrane-site-row: site 403: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:103:5-103:39) */
        { Site { function: 68, file: 45, line: 103, column: 5, end_line: 103, end_column: 39 } },
        /* terrane-site-row: site 404: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:105:5-105:76) */
        { Site { function: 68, file: 45, line: 105, column: 5, end_line: 105, end_column: 76 } },
        /* terrane-site-row: site 405: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:106:5-106:89) */
        { Site { function: 68, file: 45, line: 106, column: 5, end_line: 106, end_column: 89 } },
        /* terrane-site-row: site 406: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:107:5-107:83) */
        { Site { function: 68, file: 45, line: 107, column: 5, end_line: 107, end_column: 83 } },
        /* terrane-site-row: site 407: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:109:5-109:76) */
        { Site { function: 68, file: 45, line: 109, column: 5, end_line: 109, end_column: 76 } },
        /* terrane-site-row: site 408: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:111:5-111:65) */
        { Site { function: 68, file: 45, line: 111, column: 5, end_line: 111, end_column: 65 } },
        /* terrane-site-row: site 409: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:112:5-112:56) */
        { Site { function: 68, file: 45, line: 112, column: 5, end_line: 112, end_column: 56 } },
        /* terrane-site-row: site 410: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:113:5-113:58) */
        { Site { function: 68, file: 45, line: 113, column: 5, end_line: 113, end_column: 58 } },
        /* terrane-site-row: site 411: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:114:5-114:51) */
        { Site { function: 68, file: 45, line: 114, column: 5, end_line: 114, end_column: 51 } },
        /* terrane-site-row: site 412: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:116:5-116:61) */
        { Site { function: 68, file: 45, line: 116, column: 5, end_line: 116, end_column: 61 } },
        /* terrane-site-row: site 413: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:117:5-117:43) */
        { Site { function: 68, file: 45, line: 117, column: 5, end_line: 117, end_column: 43 } },
        /* terrane-site-row: site 414: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:118:5-118:57) */
        { Site { function: 68, file: 45, line: 118, column: 5, end_line: 118, end_column: 57 } },
        /* terrane-site-row: site 415: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:119:27-119:42) */
        { Site { function: 68, file: 45, line: 119, column: 27, end_line: 119, end_column: 42 } },
        /* terrane-site-row: site 416: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:119:5-119:56) */
        { Site { function: 68, file: 45, line: 119, column: 5, end_line: 119, end_column: 56 } },
        /* terrane-site-row: site 417: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:120:27-120:45) */
        { Site { function: 68, file: 45, line: 120, column: 27, end_line: 120, end_column: 45 } },
        /* terrane-site-row: site 418: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:120:5-120:80) */
        { Site { function: 68, file: 45, line: 120, column: 5, end_line: 120, end_column: 80 } },
        /* terrane-site-row: site 419: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:121:27-121:41) */
        { Site { function: 68, file: 45, line: 121, column: 27, end_line: 121, end_column: 41 } },
        /* terrane-site-row: site 420: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:121:5-121:53) */
        { Site { function: 68, file: 45, line: 121, column: 5, end_line: 121, end_column: 53 } },
        /* terrane-site-row: site 421: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:122:27-122:44) */
        { Site { function: 68, file: 45, line: 122, column: 27, end_line: 122, end_column: 44 } },
        /* terrane-site-row: site 422: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:122:5-122:78) */
        { Site { function: 68, file: 45, line: 122, column: 5, end_line: 122, end_column: 78 } },
        /* terrane-site-row: site 423: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:123:27-123:46) */
        { Site { function: 68, file: 45, line: 123, column: 27, end_line: 123, end_column: 46 } },
        /* terrane-site-row: site 424: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:123:5-123:82) */
        { Site { function: 68, file: 45, line: 123, column: 5, end_line: 123, end_column: 82 } },
        /* terrane-site-row: site 425: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:125:27-125:46) */
        { Site { function: 68, file: 45, line: 125, column: 27, end_line: 125, end_column: 46 } },
        /* terrane-site-row: site 426: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:125:5-125:81) */
        { Site { function: 68, file: 45, line: 125, column: 5, end_line: 125, end_column: 81 } },
        /* terrane-site-row: site 427: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:127:27-127:46) */
        { Site { function: 68, file: 45, line: 127, column: 27, end_line: 127, end_column: 46 } },
        /* terrane-site-row: site 428: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:127:5-127:63) */
        { Site { function: 68, file: 45, line: 127, column: 5, end_line: 127, end_column: 63 } },
        /* terrane-site-row: site 429: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:128:27-128:41) */
        { Site { function: 68, file: 45, line: 128, column: 27, end_line: 128, end_column: 41 } },
        /* terrane-site-row: site 430: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:128:5-128:54) */
        { Site { function: 68, file: 45, line: 128, column: 5, end_line: 128, end_column: 54 } },
        /* terrane-site-row: site 431: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:129:27-129:44) */
        { Site { function: 68, file: 45, line: 129, column: 27, end_line: 129, end_column: 44 } },
        /* terrane-site-row: site 432: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:129:5-129:78) */
        { Site { function: 68, file: 45, line: 129, column: 5, end_line: 129, end_column: 78 } },
        /* terrane-site-row: site 433: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:130:27-130:45) */
        { Site { function: 68, file: 45, line: 130, column: 27, end_line: 130, end_column: 45 } },
        /* terrane-site-row: site 434: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:130:5-130:61) */
        { Site { function: 68, file: 45, line: 130, column: 5, end_line: 130, end_column: 61 } },
        /* terrane-site-row: site 435: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:132:27-132:47) */
        { Site { function: 68, file: 45, line: 132, column: 27, end_line: 132, end_column: 47 } },
        /* terrane-site-row: site 436: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:132:5-132:61) */
        { Site { function: 68, file: 45, line: 132, column: 5, end_line: 132, end_column: 61 } },
        /* terrane-site-row: site 437: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:135:5-135:58) */
        { Site { function: 68, file: 45, line: 135, column: 5, end_line: 135, end_column: 58 } },
        /* terrane-site-row: site 438: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:136:5-136:68) */
        { Site { function: 68, file: 45, line: 136, column: 5, end_line: 136, end_column: 68 } },
        /* terrane-site-row: site 439: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:137:5-137:44) */
        { Site { function: 68, file: 45, line: 137, column: 5, end_line: 137, end_column: 44 } },
        /* terrane-site-row: site 440: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:138:5-138:76) */
        { Site { function: 68, file: 45, line: 138, column: 5, end_line: 138, end_column: 76 } },
        /* terrane-site-row: site 441: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:139:5-139:56) */
        { Site { function: 68, file: 45, line: 139, column: 5, end_line: 139, end_column: 56 } },
        /* terrane-site-row: site 442: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:140:5-140:82) */
        { Site { function: 68, file: 45, line: 140, column: 5, end_line: 140, end_column: 82 } },
        /* terrane-site-row: site 443: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:141:5-141:64) */
        { Site { function: 68, file: 45, line: 141, column: 5, end_line: 141, end_column: 64 } },
        /* terrane-site-row: site 444: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:142:5-142:98) */
        { Site { function: 68, file: 45, line: 142, column: 5, end_line: 142, end_column: 98 } },
        /* terrane-site-row: site 445: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:144:15-144:39) */
        { Site { function: 68, file: 45, line: 144, column: 15, end_line: 144, end_column: 39 } },
        /* terrane-site-row: site 446: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:145:9-145:22) */
        { Site { function: 68, file: 45, line: 145, column: 9, end_line: 145, end_column: 22 } },
        /* terrane-site-row: site 447: /quoted-interpolation::test-scenario (tests/integration/quoted-interpolation/case.trn:147:9-147:21) */
        { Site { function: 68, file: 45, line: 147, column: 9, end_line: 147, end_column: 21 } },
        /* terrane-site-row: site 448: /quoted-interpolation::unrelated-catch (tests/integration/quoted-interpolation/case.trn:151:9-151:39) */
        { Site { function: 69, file: 45, line: 151, column: 9, end_line: 151, end_column: 39 } },
        /* terrane-site-row: site 449: /quoted-interpolation::test-renderer-bindings (tests/integration/quoted-interpolation/case.trn:158:5-158:70) */
        { Site { function: 70, file: 45, line: 158, column: 5, end_line: 158, end_column: 70 } },
        /* terrane-site-row: site 450: /quoted-interpolation::test-renderer-bindings (tests/integration/quoted-interpolation/case.trn:161:5-161:68) */
        { Site { function: 70, file: 45, line: 161, column: 5, end_line: 161, end_column: 68 } },
        /* terrane-site-row: site 451: /quoted-interpolation::test-renderer-bindings (tests/integration/quoted-interpolation/case.trn:163:5-163:52) */
        { Site { function: 70, file: 45, line: 163, column: 5, end_line: 163, end_column: 52 } },
        /* terrane-site-row: site 452: /quoted-interpolation::test-renderer-bindings (tests/integration/quoted-interpolation/case.trn:165:5-165:53) */
        { Site { function: 70, file: 45, line: 165, column: 5, end_line: 165, end_column: 53 } },
        /* terrane-site-row: site 453: /quoted-interpolation::test-renderer-bindings (tests/integration/quoted-interpolation/case.trn:167:5-167:127) */
        { Site { function: 70, file: 45, line: 167, column: 5, end_line: 167, end_column: 127 } },
        /* terrane-site-row: site 454: /quoted-interpolation::test-renderer-bindings (tests/integration/quoted-interpolation/case.trn:169:9-169:39) */
        { Site { function: 70, file: 45, line: 169, column: 9, end_line: 169, end_column: 39 } },
        /* terrane-site-row: site 455: /quoted-interpolation::test-renderer-bindings (tests/integration/quoted-interpolation/case.trn:171:9-171:60) */
        { Site { function: 70, file: 45, line: 171, column: 9, end_line: 171, end_column: 60 } },
        /* terrane-site-row: site 456: /quoted-interpolation::test-renderer-bindings (tests/integration/quoted-interpolation/case.trn:172:5-172:61) */
        { Site { function: 70, file: 45, line: 172, column: 5, end_line: 172, end_column: 61 } },
        /* terrane-site-row: site 457: /required-throwing-callable-field::bad (tests/integration/required-throwing-callable-field/case.trn:12:5-12:28) */
        { Site { function: 71, file: 46, line: 12, column: 5, end_line: 12, end_column: 28 } },
        /* terrane-site-row: site 458: /required-throwing-callable-field::test-scenario (tests/integration/required-throwing-callable-field/case.trn:16:17-16:21) */
        { Site { function: 72, file: 46, line: 16, column: 17, end_line: 16, end_column: 21 } },
        /* terrane-site-row: site 459: /required-throwing-callable-field::test-scenario (tests/integration/required-throwing-callable-field/case.trn:21:17-21:23) */
        { Site { function: 72, file: 46, line: 21, column: 17, end_line: 21, end_column: 23 } },
        /* terrane-site-row: site 460: /scalar-reference-transparency::test-scenario (tests/integration/scalar-reference-transparency/case.trn:12:13-12:33) */
        { Site { function: 73, file: 47, line: 12, column: 13, end_line: 12, end_column: 33 } },
        /* terrane-site-row: site 461: /scalar-reference-transparency::test-scenario (tests/integration/scalar-reference-transparency/case.trn:17:13-17:28) */
        { Site { function: 73, file: 47, line: 17, column: 13, end_line: 17, end_column: 28 } },
        /* terrane-site-row: site 462: /scalar-reference-transparency::test-scenario (tests/integration/scalar-reference-transparency/case.trn:18:12-18:24) */
        { Site { function: 73, file: 47, line: 18, column: 12, end_line: 18, end_column: 24 } },
        /* terrane-site-row: site 463: /scalar-reference-transparency::test-scenario (tests/integration/scalar-reference-transparency/case.trn:22:12-22:21) */
        { Site { function: 73, file: 47, line: 22, column: 12, end_line: 22, end_column: 21 } },
        /* terrane-site-row: site 464: /sequential-pipeline::large-source (tests/integration/sequential-pipeline/case.trn:16:17-16:31) */
        { Site { function: 74, file: 48, line: 16, column: 17, end_line: 16, end_column: 31 } },
        /* terrane-site-row: site 465: /sequential-pipeline::failing-map (tests/integration/sequential-pipeline/case.trn:22:5-22:30) */
        { Site { function: 75, file: 48, line: 22, column: 5, end_line: 22, end_column: 30 } },
        /* terrane-site-row: site 466: /sequential-pipeline::test-scenario (tests/integration/sequential-pipeline/case.trn:59:19-59:20) */
        { Site { function: 76, file: 48, line: 59, column: 19, end_line: 59, end_column: 20 } },
        /* terrane-site-row: site 467: /sequential-pipeline::test-scenario (tests/integration/sequential-pipeline/case.trn:59:10-59:21) */
        { Site { function: 76, file: 48, line: 59, column: 10, end_line: 59, end_column: 21 } },
        /* terrane-site-row: site 468: /sequential-pipeline::test-scenario (tests/integration/sequential-pipeline/case.trn:60:19-60:20) */
        { Site { function: 76, file: 48, line: 60, column: 19, end_line: 60, end_column: 20 } },
        /* terrane-site-row: site 469: /sequential-pipeline::test-scenario (tests/integration/sequential-pipeline/case.trn:60:10-60:21) */
        { Site { function: 76, file: 48, line: 60, column: 10, end_line: 60, end_column: 21 } },
        /* terrane-site-row: site 470: /sequential-pipeline::test-scenario (tests/integration/sequential-pipeline/case.trn:61:19-61:20) */
        { Site { function: 76, file: 48, line: 61, column: 19, end_line: 61, end_column: 20 } },
        /* terrane-site-row: site 471: /sequential-pipeline::test-scenario (tests/integration/sequential-pipeline/case.trn:61:10-61:21) */
        { Site { function: 76, file: 48, line: 61, column: 10, end_line: 61, end_column: 21 } },
        /* terrane-site-row: site 472: /sequential-pipeline::test-scenario (tests/integration/sequential-pipeline/case.trn:91:17-91:18) */
        { Site { function: 76, file: 48, line: 91, column: 17, end_line: 91, end_column: 18 } },
        /* terrane-site-row: site 473: /sequential-pipeline::test-scenario (tests/integration/sequential-pipeline/case.trn:91:10-91:19) */
        { Site { function: 76, file: 48, line: 91, column: 10, end_line: 91, end_column: 19 } },
        /* terrane-site-row: site 474: /sequential-pipeline::test-scenario (tests/integration/sequential-pipeline/case.trn:100:23-100:24) */
        { Site { function: 76, file: 48, line: 100, column: 23, end_line: 100, end_column: 24 } },
        /* terrane-site-row: site 475: /sequential-pipeline::test-scenario (tests/integration/sequential-pipeline/case.trn:100:10-100:25) */
        { Site { function: 76, file: 48, line: 100, column: 10, end_line: 100, end_column: 25 } },
        /* terrane-site-row: site 476: /sequential-pipeline::test-scenario (tests/integration/sequential-pipeline/case.trn:118:25-118:26) */
        { Site { function: 76, file: 48, line: 118, column: 25, end_line: 118, end_column: 26 } },
        /* terrane-site-row: site 477: /sequential-pipeline::test-scenario (tests/integration/sequential-pipeline/case.trn:118:10-118:27) */
        { Site { function: 76, file: 48, line: 118, column: 10, end_line: 118, end_column: 27 } },
        /* terrane-site-row: site 478: /sequential-pipeline::test-scenario (tests/integration/sequential-pipeline/case.trn:143:33-145:1) */
        { Site { function: 76, file: 48, line: 143, column: 33, end_line: 145, end_column: 1 } },
        /* terrane-site-row: site 479: /sequential-pipeline::test-scenario (tests/integration/sequential-pipeline/case.trn:147:22-147:23) */
        { Site { function: 76, file: 48, line: 147, column: 22, end_line: 147, end_column: 23 } },
        /* terrane-site-row: site 480: /sequential-pipeline::test-scenario (tests/integration/sequential-pipeline/case.trn:147:10-147:24) */
        { Site { function: 76, file: 48, line: 147, column: 10, end_line: 147, end_column: 24 } },
        /* terrane-site-row: site 481: /sequential-pipeline::test-scenario (tests/integration/sequential-pipeline/case.trn:149:30-151:1) */
        { Site { function: 76, file: 48, line: 149, column: 30, end_line: 151, end_column: 1 } },
        /* terrane-site-row: site 482: /sequential-pipeline::test-scenario (tests/integration/sequential-pipeline/case.trn:156:30-158:1) */
        { Site { function: 76, file: 48, line: 156, column: 30, end_line: 158, end_column: 1 } },
        /* terrane-site-row: site 483: /sequential-pipeline::test-scenario (tests/integration/sequential-pipeline/case.trn:170:16-170:17) */
        { Site { function: 76, file: 48, line: 170, column: 16, end_line: 170, end_column: 17 } },
        /* terrane-site-row: site 484: /sequential-pipeline::test-scenario (tests/integration/sequential-pipeline/case.trn:170:10-170:18) */
        { Site { function: 76, file: 48, line: 170, column: 10, end_line: 170, end_column: 18 } },
        /* terrane-site-row: site 485: /sequential-pipeline::test-scenario (tests/integration/sequential-pipeline/case.trn:170:32-170:33) */
        { Site { function: 76, file: 48, line: 170, column: 32, end_line: 170, end_column: 33 } },
        /* terrane-site-row: site 486: /sequential-pipeline::test-scenario (tests/integration/sequential-pipeline/case.trn:170:26-170:34) */
        { Site { function: 76, file: 48, line: 170, column: 26, end_line: 170, end_column: 34 } },
        /* terrane-site-row: site 487: /sequential-pipeline::inspect-copy-contracts (tests/integration/sequential-pipeline/case.trn:187:17-187:18) */
        { Site { function: 77, file: 48, line: 187, column: 17, end_line: 187, end_column: 18 } },
        /* terrane-site-row: site 488: /sequential-pipeline::inspect-copy-contracts (tests/integration/sequential-pipeline/case.trn:187:10-187:19) */
        { Site { function: 77, file: 48, line: 187, column: 10, end_line: 187, end_column: 19 } },
        /* terrane-site-row: site 489: /sequential-pipeline::inspect-copy-contracts (tests/integration/sequential-pipeline/case.trn:187:34-187:35) */
        { Site { function: 77, file: 48, line: 187, column: 34, end_line: 187, end_column: 35 } },
        /* terrane-site-row: site 490: /sequential-pipeline::inspect-copy-contracts (tests/integration/sequential-pipeline/case.trn:187:27-187:36) */
        { Site { function: 77, file: 48, line: 187, column: 27, end_line: 187, end_column: 36 } },
        /* terrane-site-row: site 491: /sequential-pipeline::inspect-copy-contracts (tests/integration/sequential-pipeline/case.trn:187:63-187:72) */
        { Site { function: 77, file: 48, line: 187, column: 63, end_line: 187, end_column: 72 } },
        /* terrane-site-row: site 492: /sequential-pipeline::inspect-copy-contracts (tests/integration/sequential-pipeline/case.trn:193:21-193:32) */
        { Site { function: 77, file: 48, line: 193, column: 21, end_line: 193, end_column: 32 } },
        /* terrane-site-row: site 493: /sequential-pipeline::inspect-copy-contracts (tests/integration/sequential-pipeline/case.trn:198:21-198:22) */
        { Site { function: 77, file: 48, line: 198, column: 21, end_line: 198, end_column: 22 } },
        /* terrane-site-row: site 494: /sequential-pipeline::inspect-copy-contracts (tests/integration/sequential-pipeline/case.trn:198:12-198:23) */
        { Site { function: 77, file: 48, line: 198, column: 12, end_line: 198, end_column: 23 } },
        /* terrane-site-row: site 495: /sequential-pipeline::inspect-copy-contracts (tests/integration/sequential-pipeline/case.trn:198:40-198:41) */
        { Site { function: 77, file: 48, line: 198, column: 40, end_line: 198, end_column: 41 } },
        /* terrane-site-row: site 496: /sequential-pipeline::inspect-copy-contracts (tests/integration/sequential-pipeline/case.trn:198:31-198:42) */
        { Site { function: 77, file: 48, line: 198, column: 31, end_line: 198, end_column: 42 } },
        /* terrane-site-row: site 497: /sequential-pipeline::inspect-copy-contracts (tests/integration/sequential-pipeline/case.trn:205:21-205:22) */
        { Site { function: 77, file: 48, line: 205, column: 21, end_line: 205, end_column: 22 } },
        /* terrane-site-row: site 498: /sequential-pipeline::inspect-copy-contracts (tests/integration/sequential-pipeline/case.trn:205:12-205:23) */
        { Site { function: 77, file: 48, line: 205, column: 12, end_line: 205, end_column: 23 } },
        /* terrane-site-row: site 499: /sequential-pipeline::inspect-copy-contracts (tests/integration/sequential-pipeline/case.trn:214:17-214:18) */
        { Site { function: 77, file: 48, line: 214, column: 17, end_line: 214, end_column: 18 } },
        /* terrane-site-row: site 500: /sequential-pipeline::inspect-copy-contracts (tests/integration/sequential-pipeline/case.trn:214:10-214:19) */
        { Site { function: 77, file: 48, line: 214, column: 10, end_line: 214, end_column: 19 } },
        /* terrane-site-row: site 501: /sequential-pipeline::inspect-copy-contracts (tests/integration/sequential-pipeline/case.trn:214:46-214:55) */
        { Site { function: 77, file: 48, line: 214, column: 46, end_line: 214, end_column: 55 } },
        /* terrane-site-row: site 502: /sequential-pipeline::inspect-copy-contracts (tests/integration/sequential-pipeline/case.trn:239:38-239:39) */
        { Site { function: 77, file: 48, line: 239, column: 38, end_line: 239, end_column: 39 } },
        /* terrane-site-row: site 503: /sequential-pipeline::inspect-copy-contracts (tests/integration/sequential-pipeline/case.trn:239:31-239:40) */
        { Site { function: 77, file: 48, line: 239, column: 31, end_line: 239, end_column: 40 } },
        /* terrane-site-row: site 504: /sequential-pipeline::inspect-copy-contracts (tests/integration/sequential-pipeline/case.trn:239:55-239:56) */
        { Site { function: 77, file: 48, line: 239, column: 55, end_line: 239, end_column: 56 } },
        /* terrane-site-row: site 505: /sequential-pipeline::inspect-copy-contracts (tests/integration/sequential-pipeline/case.trn:239:48-239:57) */
        { Site { function: 77, file: 48, line: 239, column: 48, end_line: 239, end_column: 57 } },
        /* terrane-site-row: site 506: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:7:19-7:20) */
        { Site { function: 78, file: 49, line: 7, column: 19, end_line: 7, end_column: 20 } },
        /* terrane-site-row: site 507: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:7:10-7:21) */
        { Site { function: 78, file: 49, line: 7, column: 10, end_line: 7, end_column: 21 } },
        /* terrane-site-row: site 508: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:7:32-7:33) */
        { Site { function: 78, file: 49, line: 7, column: 32, end_line: 7, end_column: 33 } },
        /* terrane-site-row: site 509: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:7:23-7:34) */
        { Site { function: 78, file: 49, line: 7, column: 23, end_line: 7, end_column: 34 } },
        /* terrane-site-row: site 510: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:9:19-9:20) */
        { Site { function: 78, file: 49, line: 9, column: 19, end_line: 9, end_column: 20 } },
        /* terrane-site-row: site 511: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:9:10-9:21) */
        { Site { function: 78, file: 49, line: 9, column: 10, end_line: 9, end_column: 21 } },
        /* terrane-site-row: site 512: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:9:32-9:33) */
        { Site { function: 78, file: 49, line: 9, column: 32, end_line: 9, end_column: 33 } },
        /* terrane-site-row: site 513: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:9:23-9:34) */
        { Site { function: 78, file: 49, line: 9, column: 23, end_line: 9, end_column: 34 } },
        /* terrane-site-row: site 514: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:31:16-31:17) */
        { Site { function: 78, file: 49, line: 31, column: 16, end_line: 31, end_column: 17 } },
        /* terrane-site-row: site 515: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:31:10-31:18) */
        { Site { function: 78, file: 49, line: 31, column: 10, end_line: 31, end_column: 18 } },
        /* terrane-site-row: site 516: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:31:27-31:28) */
        { Site { function: 78, file: 49, line: 31, column: 27, end_line: 31, end_column: 28 } },
        /* terrane-site-row: site 517: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:31:20-31:29) */
        { Site { function: 78, file: 49, line: 31, column: 20, end_line: 31, end_column: 29 } },
        /* terrane-site-row: site 518: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:31:38-31:39) */
        { Site { function: 78, file: 49, line: 31, column: 38, end_line: 31, end_column: 39 } },
        /* terrane-site-row: site 519: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:31:31-31:40) */
        { Site { function: 78, file: 49, line: 31, column: 31, end_line: 31, end_column: 40 } },
        /* terrane-site-row: site 520: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:31:49-31:50) */
        { Site { function: 78, file: 49, line: 31, column: 49, end_line: 31, end_column: 50 } },
        /* terrane-site-row: site 521: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:31:42-31:51) */
        { Site { function: 78, file: 49, line: 31, column: 42, end_line: 31, end_column: 51 } },
        /* terrane-site-row: site 522: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:31:61-31:62) */
        { Site { function: 78, file: 49, line: 31, column: 61, end_line: 31, end_column: 62 } },
        /* terrane-site-row: site 523: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:31:53-31:63) */
        { Site { function: 78, file: 49, line: 31, column: 53, end_line: 31, end_column: 63 } },
        /* terrane-site-row: site 524: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:32:17-32:18) */
        { Site { function: 78, file: 49, line: 32, column: 17, end_line: 32, end_column: 18 } },
        /* terrane-site-row: site 525: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:32:10-32:19) */
        { Site { function: 78, file: 49, line: 32, column: 10, end_line: 32, end_column: 19 } },
        /* terrane-site-row: site 526: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:32:29-32:30) */
        { Site { function: 78, file: 49, line: 32, column: 29, end_line: 32, end_column: 30 } },
        /* terrane-site-row: site 527: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:32:21-32:31) */
        { Site { function: 78, file: 49, line: 32, column: 21, end_line: 32, end_column: 31 } },
        /* terrane-site-row: site 528: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:32:41-32:42) */
        { Site { function: 78, file: 49, line: 32, column: 41, end_line: 32, end_column: 42 } },
        /* terrane-site-row: site 529: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:32:33-32:43) */
        { Site { function: 78, file: 49, line: 32, column: 33, end_line: 32, end_column: 43 } },
        /* terrane-site-row: site 530: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:32:53-32:54) */
        { Site { function: 78, file: 49, line: 32, column: 53, end_line: 32, end_column: 54 } },
        /* terrane-site-row: site 531: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:32:45-32:55) */
        { Site { function: 78, file: 49, line: 32, column: 45, end_line: 32, end_column: 55 } },
        /* terrane-site-row: site 532: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:32:66-32:67) */
        { Site { function: 78, file: 49, line: 32, column: 66, end_line: 32, end_column: 67 } },
        /* terrane-site-row: site 533: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:32:57-32:68) */
        { Site { function: 78, file: 49, line: 32, column: 57, end_line: 32, end_column: 68 } },
        /* terrane-site-row: site 534: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:36:16-36:17) */
        { Site { function: 78, file: 49, line: 36, column: 16, end_line: 36, end_column: 17 } },
        /* terrane-site-row: site 535: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:36:10-36:18) */
        { Site { function: 78, file: 49, line: 36, column: 10, end_line: 36, end_column: 18 } },
        /* terrane-site-row: site 536: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:36:26-36:27) */
        { Site { function: 78, file: 49, line: 36, column: 26, end_line: 36, end_column: 27 } },
        /* terrane-site-row: site 537: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:36:20-36:28) */
        { Site { function: 78, file: 49, line: 36, column: 20, end_line: 36, end_column: 28 } },
        /* terrane-site-row: site 538: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:36:36-36:37) */
        { Site { function: 78, file: 49, line: 36, column: 36, end_line: 36, end_column: 37 } },
        /* terrane-site-row: site 539: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:36:30-36:38) */
        { Site { function: 78, file: 49, line: 36, column: 30, end_line: 36, end_column: 38 } },
        /* terrane-site-row: site 540: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:38:16-38:17) */
        { Site { function: 78, file: 49, line: 38, column: 16, end_line: 38, end_column: 17 } },
        /* terrane-site-row: site 541: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:38:10-38:18) */
        { Site { function: 78, file: 49, line: 38, column: 10, end_line: 38, end_column: 18 } },
        /* terrane-site-row: site 542: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:38:26-38:27) */
        { Site { function: 78, file: 49, line: 38, column: 26, end_line: 38, end_column: 27 } },
        /* terrane-site-row: site 543: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:38:20-38:28) */
        { Site { function: 78, file: 49, line: 38, column: 20, end_line: 38, end_column: 28 } },
        /* terrane-site-row: site 544: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:38:36-38:37) */
        { Site { function: 78, file: 49, line: 38, column: 36, end_line: 38, end_column: 37 } },
        /* terrane-site-row: site 545: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:38:30-38:38) */
        { Site { function: 78, file: 49, line: 38, column: 30, end_line: 38, end_column: 38 } },
        /* terrane-site-row: site 546: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:50:17-50:18) */
        { Site { function: 78, file: 49, line: 50, column: 17, end_line: 50, end_column: 18 } },
        /* terrane-site-row: site 547: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:50:10-50:19) */
        { Site { function: 78, file: 49, line: 50, column: 10, end_line: 50, end_column: 19 } },
        /* terrane-site-row: site 548: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:50:37-50:38) */
        { Site { function: 78, file: 49, line: 50, column: 37, end_line: 50, end_column: 38 } },
        /* terrane-site-row: site 549: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:50:30-50:39) */
        { Site { function: 78, file: 49, line: 50, column: 30, end_line: 50, end_column: 39 } },
        /* terrane-site-row: site 550: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:50:62-50:63) */
        { Site { function: 78, file: 49, line: 50, column: 62, end_line: 50, end_column: 63 } },
        /* terrane-site-row: site 551: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:50:55-50:64) */
        { Site { function: 78, file: 49, line: 50, column: 55, end_line: 50, end_column: 64 } },
        /* terrane-site-row: site 552: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:50:87-50:88) */
        { Site { function: 78, file: 49, line: 50, column: 87, end_line: 50, end_column: 88 } },
        /* terrane-site-row: site 553: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:50:80-50:89) */
        { Site { function: 78, file: 49, line: 50, column: 80, end_line: 50, end_column: 89 } },
        /* terrane-site-row: site 554: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:50:112-50:113) */
        { Site { function: 78, file: 49, line: 50, column: 112, end_line: 50, end_column: 113 } },
        /* terrane-site-row: site 555: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:50:105-50:114) */
        { Site { function: 78, file: 49, line: 50, column: 105, end_line: 50, end_column: 114 } },
        /* terrane-site-row: site 556: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:50:132-50:133) */
        { Site { function: 78, file: 49, line: 50, column: 132, end_line: 50, end_column: 133 } },
        /* terrane-site-row: site 557: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:50:125-50:134) */
        { Site { function: 78, file: 49, line: 50, column: 125, end_line: 50, end_column: 134 } },
        /* terrane-site-row: site 558: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:50:156-50:157) */
        { Site { function: 78, file: 49, line: 50, column: 156, end_line: 50, end_column: 157 } },
        /* terrane-site-row: site 559: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:50:149-50:158) */
        { Site { function: 78, file: 49, line: 50, column: 149, end_line: 50, end_column: 158 } },
        /* terrane-site-row: site 560: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:52:17-52:18) */
        { Site { function: 78, file: 49, line: 52, column: 17, end_line: 52, end_column: 18 } },
        /* terrane-site-row: site 561: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:52:10-52:19) */
        { Site { function: 78, file: 49, line: 52, column: 10, end_line: 52, end_column: 19 } },
        /* terrane-site-row: site 562: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:52:37-52:38) */
        { Site { function: 78, file: 49, line: 52, column: 37, end_line: 52, end_column: 38 } },
        /* terrane-site-row: site 563: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:52:30-52:39) */
        { Site { function: 78, file: 49, line: 52, column: 30, end_line: 52, end_column: 39 } },
        /* terrane-site-row: site 564: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:52:62-52:63) */
        { Site { function: 78, file: 49, line: 52, column: 62, end_line: 52, end_column: 63 } },
        /* terrane-site-row: site 565: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:52:55-52:64) */
        { Site { function: 78, file: 49, line: 52, column: 55, end_line: 52, end_column: 64 } },
        /* terrane-site-row: site 566: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:52:87-52:88) */
        { Site { function: 78, file: 49, line: 52, column: 87, end_line: 52, end_column: 88 } },
        /* terrane-site-row: site 567: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:52:80-52:89) */
        { Site { function: 78, file: 49, line: 52, column: 80, end_line: 52, end_column: 89 } },
        /* terrane-site-row: site 568: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:52:112-52:113) */
        { Site { function: 78, file: 49, line: 52, column: 112, end_line: 52, end_column: 113 } },
        /* terrane-site-row: site 569: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:52:105-52:114) */
        { Site { function: 78, file: 49, line: 52, column: 105, end_line: 52, end_column: 114 } },
        /* terrane-site-row: site 570: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:52:132-52:133) */
        { Site { function: 78, file: 49, line: 52, column: 132, end_line: 52, end_column: 133 } },
        /* terrane-site-row: site 571: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:52:125-52:134) */
        { Site { function: 78, file: 49, line: 52, column: 125, end_line: 52, end_column: 134 } },
        /* terrane-site-row: site 572: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:52:157-52:158) */
        { Site { function: 78, file: 49, line: 52, column: 157, end_line: 52, end_column: 158 } },
        /* terrane-site-row: site 573: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:52:150-52:159) */
        { Site { function: 78, file: 49, line: 52, column: 150, end_line: 52, end_column: 159 } },
        /* terrane-site-row: site 574: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:52:181-52:182) */
        { Site { function: 78, file: 49, line: 52, column: 181, end_line: 52, end_column: 182 } },
        /* terrane-site-row: site 575: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:52:174-52:183) */
        { Site { function: 78, file: 49, line: 52, column: 174, end_line: 52, end_column: 183 } },
        /* terrane-site-row: site 576: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:56:17-56:18) */
        { Site { function: 78, file: 49, line: 56, column: 17, end_line: 56, end_column: 18 } },
        /* terrane-site-row: site 577: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:56:10-56:19) */
        { Site { function: 78, file: 49, line: 56, column: 10, end_line: 56, end_column: 19 } },
        /* terrane-site-row: site 578: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:56:28-56:29) */
        { Site { function: 78, file: 49, line: 56, column: 28, end_line: 56, end_column: 29 } },
        /* terrane-site-row: site 579: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:56:21-56:30) */
        { Site { function: 78, file: 49, line: 56, column: 21, end_line: 56, end_column: 30 } },
        /* terrane-site-row: site 580: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:61:20-61:21) */
        { Site { function: 78, file: 49, line: 61, column: 20, end_line: 61, end_column: 21 } },
        /* terrane-site-row: site 581: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:61:10-61:22) */
        { Site { function: 78, file: 49, line: 61, column: 10, end_line: 61, end_column: 22 } },
        /* terrane-site-row: site 582: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:61:31-61:32) */
        { Site { function: 78, file: 49, line: 61, column: 31, end_line: 61, end_column: 32 } },
        /* terrane-site-row: site 583: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:61:24-61:33) */
        { Site { function: 78, file: 49, line: 61, column: 24, end_line: 61, end_column: 33 } },
        /* terrane-site-row: site 584: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:61:44-61:45) */
        { Site { function: 78, file: 49, line: 61, column: 44, end_line: 61, end_column: 45 } },
        /* terrane-site-row: site 585: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:61:35-61:46) */
        { Site { function: 78, file: 49, line: 61, column: 35, end_line: 61, end_column: 46 } },
        /* terrane-site-row: site 586: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:69:17-69:29) */
        { Site { function: 78, file: 49, line: 69, column: 17, end_line: 69, end_column: 29 } },
        /* terrane-site-row: site 587: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:72:17-72:29) */
        { Site { function: 78, file: 49, line: 72, column: 17, end_line: 72, end_column: 29 } },
        /* terrane-site-row: site 588: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:78:31-78:32) */
        { Site { function: 78, file: 49, line: 78, column: 31, end_line: 78, end_column: 32 } },
        /* terrane-site-row: site 589: /stable-list-sorting::test-scenario (tests/integration/stable-list-sorting/case.trn:78:24-78:33) */
        { Site { function: 78, file: 49, line: 78, column: 24, end_line: 78, end_column: 33 } },
        /* terrane-site-row: site 590: /string-display-composition::to-string (tests/integration/string-display-composition/case.trn:23:9-23:37) */
        { Site { function: 79, file: 50, line: 23, column: 9, end_line: 23, end_column: 37 } },
        /* terrane-site-row: site 591: /string-display-composition::render-generic (tests/integration/string-display-composition/case.trn:34:25-34:30) */
        { Site { function: 80, file: 50, line: 34, column: 25, end_line: 34, end_column: 30 } },
        /* terrane-site-row: site 592: /string-display-composition::test-composition (tests/integration/string-display-composition/case.trn:50:29-50:45) */
        { Site { function: 81, file: 50, line: 50, column: 29, end_line: 50, end_column: 45 } },
        /* terrane-site-row: site 593: /string-display-composition::test-composition (tests/integration/string-display-composition/case.trn:54:17-54:33) */
        { Site { function: 81, file: 50, line: 54, column: 17, end_line: 54, end_column: 33 } },
        /* terrane-site-row: site 594: /string-display-composition::test-composition (tests/integration/string-display-composition/case.trn:58:25-58:41) */
        { Site { function: 81, file: 50, line: 58, column: 25, end_line: 58, end_column: 41 } },
        /* terrane-site-row: site 595: /string-display-composition::test-composition (tests/integration/string-display-composition/case.trn:62:24-62:40) */
        { Site { function: 81, file: 50, line: 62, column: 24, end_line: 62, end_column: 40 } },
        /* terrane-site-row: site 596: /string-display-composition::test-composition (tests/integration/string-display-composition/case.trn:66:17-66:51) */
        { Site { function: 81, file: 50, line: 66, column: 17, end_line: 66, end_column: 51 } },
        /* terrane-site-row: site 597: /string-display-composition::test-composition (tests/integration/string-display-composition/case.trn:69:13-69:45) */
        { Site { function: 81, file: 50, line: 69, column: 13, end_line: 69, end_column: 45 } },
        /* terrane-site-row: site 598: /string-display-composition::test-composition (tests/integration/string-display-composition/case.trn:71:27-71:33) */
        { Site { function: 81, file: 50, line: 71, column: 27, end_line: 71, end_column: 33 } },
        /* terrane-site-row: site 599: /text-families::test-scenario (tests/integration/text-families/case.trn:29:11-29:52) */
        { Site { function: 82, file: 51, line: 29, column: 11, end_line: 29, end_column: 52 } },
        /* terrane-site-row: site 600: /text-families::test-scenario (tests/integration/text-families/case.trn:32:11-32:65) */
        { Site { function: 82, file: 51, line: 32, column: 11, end_line: 32, end_column: 65 } },
        /* terrane-site-row: site 601: /text-families::test-scenario (tests/integration/text-families/case.trn:37:11-37:65) */
        { Site { function: 82, file: 51, line: 37, column: 11, end_line: 37, end_column: 65 } },
        /* terrane-site-row: site 602: /text-families::test-scenario (tests/integration/text-families/case.trn:38:11-38:52) */
        { Site { function: 82, file: 51, line: 38, column: 11, end_line: 38, end_column: 52 } },
        /* terrane-site-row: site 603: /text-families::test-scenario (tests/integration/text-families/case.trn:41:11-41:55) */
        { Site { function: 82, file: 51, line: 41, column: 11, end_line: 41, end_column: 55 } },
        /* terrane-site-row: site 604: /text-families::test-scenario (tests/integration/text-families/case.trn:42:11-42:54) */
        { Site { function: 82, file: 51, line: 42, column: 11, end_line: 42, end_column: 54 } },
        /* terrane-site-row: site 605: /text-families::test-scenario (tests/integration/text-families/case.trn:45:13-45:60) */
        { Site { function: 82, file: 51, line: 45, column: 13, end_line: 45, end_column: 60 } },
        /* terrane-site-row: site 606: /tuple-type-boundaries::test-scenario (tests/integration/tuple-type-boundaries/case.trn:13:36-13:37) */
        { Site { function: 83, file: 52, line: 13, column: 36, end_line: 13, end_column: 37 } },
        /* terrane-site-row: site 607: /tuple-type-boundaries::test-scenario (tests/integration/tuple-type-boundaries/case.trn:13:27-13:38) */
        { Site { function: 83, file: 52, line: 13, column: 27, end_line: 13, end_column: 38 } },
        /* terrane-site-row: site 608: /tuple-type-boundaries::test-scenario (tests/integration/tuple-type-boundaries/case.trn:13:49-13:50) */
        { Site { function: 83, file: 52, line: 13, column: 49, end_line: 13, end_column: 50 } },
        /* terrane-site-row: site 609: /tuple-type-boundaries::test-scenario (tests/integration/tuple-type-boundaries/case.trn:13:40-13:51) */
        { Site { function: 83, file: 52, line: 13, column: 40, end_line: 13, end_column: 51 } },
        /* terrane-site-row: site 610: /tuple-type-boundaries::test-scenario (tests/integration/tuple-type-boundaries/case.trn:18:25-18:34) */
        { Site { function: 83, file: 52, line: 18, column: 25, end_line: 18, end_column: 34 } },
        /* terrane-site-row: site 611: /tuple-type-boundaries::test-scenario (tests/integration/tuple-type-boundaries/case.trn:18:35-18:36) */
        { Site { function: 83, file: 52, line: 18, column: 35, end_line: 18, end_column: 36 } },
        /* terrane-site-row: site 612: /tuple-type-boundaries::test-scenario (tests/integration/tuple-type-boundaries/case.trn:18:25-18:37) */
        { Site { function: 83, file: 52, line: 18, column: 25, end_line: 18, end_column: 37 } },
        /* terrane-site-row: site 613: /tuple-type-boundaries::test-scenario (tests/integration/tuple-type-boundaries/case.trn:18:39-18:48) */
        { Site { function: 83, file: 52, line: 18, column: 39, end_line: 18, end_column: 48 } },
        /* terrane-site-row: site 614: /tuple-type-boundaries::test-scenario (tests/integration/tuple-type-boundaries/case.trn:18:49-18:50) */
        { Site { function: 83, file: 52, line: 18, column: 49, end_line: 18, end_column: 50 } },
        /* terrane-site-row: site 615: /tuple-type-boundaries::test-scenario (tests/integration/tuple-type-boundaries/case.trn:18:39-18:51) */
        { Site { function: 83, file: 52, line: 18, column: 39, end_line: 18, end_column: 51 } },
        /* terrane-site-row: site 616: /typed-catch-bindings::test-scenario (tests/integration/typed-catch-bindings/case.trn:7:7-7:27) */
        { Site { function: 84, file: 53, line: 7, column: 7, end_line: 7, end_column: 27 } },
        /* terrane-site-row: site 617: /typed-catch-bindings::test-scenario (tests/integration/typed-catch-bindings/case.trn:11:7-11:32) */
        { Site { function: 84, file: 53, line: 11, column: 7, end_line: 11, end_column: 32 } },
        /* terrane-site-row: site 618: /typed-catch-bindings::test-scenario (tests/integration/typed-catch-bindings/case.trn:17:7-17:27) */
        { Site { function: 84, file: 53, line: 17, column: 7, end_line: 17, end_column: 27 } },
        /* terrane-site-row: site 619: /typed-catch-bindings::test-scenario (tests/integration/typed-catch-bindings/case.trn:19:7-19:19) */
        { Site { function: 84, file: 53, line: 19, column: 7, end_line: 19, end_column: 19 } },
        /* terrane-site-row: site 620: /typed-catch-bindings::test-scenario (tests/integration/typed-catch-bindings/case.trn:24:5-24:30) */
        { Site { function: 84, file: 53, line: 24, column: 5, end_line: 24, end_column: 30 } },
        /* terrane-site-row: site 621: /typed-document-decoding::test-scenario (tests/integration/typed-document-decoding/case.trn:38:32-38:33) */
        { Site { function: 85, file: 54, line: 38, column: 32, end_line: 38, end_column: 33 } },
        /* terrane-site-row: site 622: /typed-document-decoding::test-scenario (tests/integration/typed-document-decoding/case.trn:38:12-38:34) */
        { Site { function: 85, file: 54, line: 38, column: 12, end_line: 38, end_column: 34 } },
        /* terrane-site-row: site 623: /typed-document-decoding::test-scenario (tests/integration/typed-document-decoding/case.trn:38:36-38:64) */
        { Site { function: 85, file: 54, line: 38, column: 36, end_line: 38, end_column: 64 } },
        /* terrane-site-row: site 624: /typed-document-decoding::test-scenario (tests/integration/typed-document-decoding/case.trn:38:92-38:93) */
        { Site { function: 85, file: 54, line: 38, column: 92, end_line: 38, end_column: 93 } },
        /* terrane-site-row: site 625: /typed-document-decoding::test-scenario (tests/integration/typed-document-decoding/case.trn:38:66-38:94) */
        { Site { function: 85, file: 54, line: 38, column: 66, end_line: 38, end_column: 94 } },
        /* terrane-site-row: site 626: /typed-document-decoding::test-scenario (tests/integration/typed-document-decoding/case.trn:44:35-44:36) */
        { Site { function: 85, file: 54, line: 44, column: 35, end_line: 44, end_column: 36 } },
        /* terrane-site-row: site 627: /typed-document-decoding::test-scenario (tests/integration/typed-document-decoding/case.trn:44:13-44:37) */
        { Site { function: 85, file: 54, line: 44, column: 13, end_line: 44, end_column: 37 } },
        /* terrane-site-row: site 628: /typed-document-decoding::test-scenario (tests/integration/typed-document-decoding/case.trn:44:91-44:92) */
        { Site { function: 85, file: 54, line: 44, column: 91, end_line: 44, end_column: 92 } },
        /* terrane-site-row: site 629: /typed-document-decoding::test-scenario (tests/integration/typed-document-decoding/case.trn:44:69-44:93) */
        { Site { function: 85, file: 54, line: 44, column: 69, end_line: 44, end_column: 93 } },
        /* terrane-site-row: site 630: /typed-document-decoding::test-scenario (tests/integration/typed-document-decoding/case.trn:47:48-47:49) */
        { Site { function: 85, file: 54, line: 47, column: 48, end_line: 47, end_column: 49 } },
        /* terrane-site-row: site 631: /typed-document-decoding::test-scenario (tests/integration/typed-document-decoding/case.trn:47:28-47:50) */
        { Site { function: 85, file: 54, line: 47, column: 28, end_line: 47, end_column: 50 } },
        /* terrane-site-row: site 632: /typed-document-decoding::test-scenario (tests/integration/typed-document-decoding/case.trn:47:79-47:80) */
        { Site { function: 85, file: 54, line: 47, column: 79, end_line: 47, end_column: 80 } },
        /* terrane-site-row: site 633: /typed-document-decoding::test-scenario (tests/integration/typed-document-decoding/case.trn:47:59-47:81) */
        { Site { function: 85, file: 54, line: 47, column: 59, end_line: 47, end_column: 81 } },
        /* terrane-site-row: site 634: /typed-document-decoding::test-scenario (tests/integration/typed-document-decoding/case.trn:56:48-56:71) */
        { Site { function: 85, file: 54, line: 56, column: 48, end_line: 56, end_column: 71 } },
        /* terrane-site-row: site 635: /typed-json-boundaries::unknown-policy (tests/integration/typed-json-boundaries/case.trn:13:5-13:33) */
        { Site { function: 86, file: 55, line: 13, column: 5, end_line: 13, end_column: 33 } },
        /* terrane-site-row: site 636: /typed-json-boundaries::test-scenario (tests/integration/typed-json-boundaries/case.trn:52:55-52:56) */
        { Site { function: 87, file: 55, line: 52, column: 55, end_line: 52, end_column: 56 } },
        /* terrane-site-row: site 637: /typed-json-boundaries::test-scenario (tests/integration/typed-json-boundaries/case.trn:52:33-52:57) */
        { Site { function: 87, file: 55, line: 52, column: 33, end_line: 52, end_column: 57 } },
        /* terrane-site-row: site 638: /typed-json-boundaries::test-scenario (tests/integration/typed-json-boundaries/case.trn:52:121-52:122) */
        { Site { function: 87, file: 55, line: 52, column: 121, end_line: 52, end_column: 122 } },
        /* terrane-site-row: site 639: /typed-json-boundaries::test-scenario (tests/integration/typed-json-boundaries/case.trn:52:100-52:123) */
        { Site { function: 87, file: 55, line: 52, column: 100, end_line: 52, end_column: 123 } },
        /* terrane-site-row: site 640: /typed-json-boundaries::test-scenario (tests/integration/typed-json-boundaries/case.trn:52:187-52:188) */
        { Site { function: 87, file: 55, line: 52, column: 187, end_line: 52, end_column: 188 } },
        /* terrane-site-row: site 641: /typed-json-boundaries::test-scenario (tests/integration/typed-json-boundaries/case.trn:52:166-52:189) */
        { Site { function: 87, file: 55, line: 52, column: 166, end_line: 52, end_column: 189 } },
        /* terrane-site-row: site 642: /typed-json-boundaries::test-scenario (tests/integration/typed-json-boundaries/case.trn:52:255-52:256) */
        { Site { function: 87, file: 55, line: 52, column: 255, end_line: 52, end_column: 256 } },
        /* terrane-site-row: site 643: /typed-json-boundaries::test-scenario (tests/integration/typed-json-boundaries/case.trn:52:233-52:257) */
        { Site { function: 87, file: 55, line: 52, column: 233, end_line: 52, end_column: 257 } },
        /* terrane-site-row: site 644: /typed-json-boundaries::test-scenario (tests/integration/typed-json-boundaries/case.trn:59:69-59:84) */
        { Site { function: 87, file: 55, line: 59, column: 69, end_line: 59, end_column: 84 } },
        /* terrane-site-row: site 645: /typed-json-boundaries::test-scenario (tests/integration/typed-json-boundaries/case.trn:60:36-60:37) */
        { Site { function: 87, file: 55, line: 60, column: 36, end_line: 60, end_column: 37 } },
        /* terrane-site-row: site 646: /typed-json-boundaries::test-scenario (tests/integration/typed-json-boundaries/case.trn:60:16-60:38) */
        { Site { function: 87, file: 55, line: 60, column: 16, end_line: 60, end_column: 38 } },
        /* terrane-site-row: site 647: /typed-serialization-destinations::test-destinations (tests/integration/typed-serialization-destinations/case.trn:11:47-11:48) */
        { Site { function: 88, file: 56, line: 11, column: 47, end_line: 11, end_column: 48 } },
        /* terrane-site-row: site 648: /typed-serialization-destinations::test-destinations (tests/integration/typed-serialization-destinations/case.trn:11:33-11:49) */
        { Site { function: 88, file: 56, line: 11, column: 33, end_line: 11, end_column: 49 } },
        /* terrane-site-row: site 649: /typed-serialization-destinations::test-destinations (tests/integration/typed-serialization-destinations/case.trn:11:70-11:71) */
        { Site { function: 88, file: 56, line: 11, column: 70, end_line: 11, end_column: 71 } },
        /* terrane-site-row: site 650: /typed-serialization-destinations::test-destinations (tests/integration/typed-serialization-destinations/case.trn:11:56-11:72) */
        { Site { function: 88, file: 56, line: 11, column: 56, end_line: 11, end_column: 72 } },
        /* terrane-site-row: site 651: /typed-serialization-destinations::test-destinations (tests/integration/typed-serialization-destinations/case.trn:13:30-13:48) */
        { Site { function: 88, file: 56, line: 13, column: 30, end_line: 13, end_column: 48 } },
        /* terrane-site-row: site 652: /typed-serialization-destinations::test-destinations (tests/integration/typed-serialization-destinations/case.trn:17:41-17:42) */
        { Site { function: 88, file: 56, line: 17, column: 41, end_line: 17, end_column: 42 } },
        /* terrane-site-row: site 653: /typed-serialization-destinations::test-destinations (tests/integration/typed-serialization-destinations/case.trn:17:30-17:43) */
        { Site { function: 88, file: 56, line: 17, column: 30, end_line: 17, end_column: 43 } },
        /* terrane-site-row: site 654: /typed-serialization-destinations::test-destinations (tests/integration/typed-serialization-destinations/case.trn:17:61-17:62) */
        { Site { function: 88, file: 56, line: 17, column: 61, end_line: 17, end_column: 62 } },
        /* terrane-site-row: site 655: /typed-serialization-destinations::test-destinations (tests/integration/typed-serialization-destinations/case.trn:17:50-17:63) */
        { Site { function: 88, file: 56, line: 17, column: 50, end_line: 17, end_column: 63 } },
        /* terrane-site-row: site 656: /typed-serialization-destinations::test-destinations (tests/integration/typed-serialization-destinations/case.trn:19:43-19:44) */
        { Site { function: 88, file: 56, line: 19, column: 43, end_line: 19, end_column: 44 } },
        /* terrane-site-row: site 657: /typed-serialization-destinations::test-destinations (tests/integration/typed-serialization-destinations/case.trn:19:31-19:45) */
        { Site { function: 88, file: 56, line: 19, column: 31, end_line: 19, end_column: 45 } },
        /* terrane-site-row: site 658: /typed-serialization-destinations::test-destinations (tests/integration/typed-serialization-destinations/case.trn:19:64-19:65) */
        { Site { function: 88, file: 56, line: 19, column: 64, end_line: 19, end_column: 65 } },
        /* terrane-site-row: site 659: /typed-serialization-destinations::test-destinations (tests/integration/typed-serialization-destinations/case.trn:19:52-19:66) */
        { Site { function: 88, file: 56, line: 19, column: 52, end_line: 19, end_column: 66 } },
        /* terrane-site-row: site 660: /typed-serialization-matrix::test-matrix (tests/integration/typed-serialization-matrix/case.trn:39:113-39:114) */
        { Site { function: 89, file: 57, line: 39, column: 113, end_line: 39, end_column: 114 } },
        /* terrane-site-row: site 661: /typed-serialization-matrix::test-matrix (tests/integration/typed-serialization-matrix/case.trn:39:91-39:115) */
        { Site { function: 89, file: 57, line: 39, column: 91, end_line: 39, end_column: 115 } },
        /* terrane-site-row: site 662: /typed-serialization-matrix::test-matrix (tests/integration/typed-serialization-matrix/case.trn:39:122-39:149) */
        { Site { function: 89, file: 57, line: 39, column: 122, end_line: 39, end_column: 149 } },
        /* terrane-site-row: site 663: /typed-serialization-matrix::test-matrix (tests/integration/typed-serialization-matrix/case.trn:39:175-39:176) */
        { Site { function: 89, file: 57, line: 39, column: 175, end_line: 39, end_column: 176 } },
        /* terrane-site-row: site 664: /typed-serialization-matrix::test-matrix (tests/integration/typed-serialization-matrix/case.trn:39:156-39:177) */
        { Site { function: 89, file: 57, line: 39, column: 156, end_line: 39, end_column: 177 } },
        /* terrane-site-row: site 665: /typed-serialization-matrix::test-matrix (tests/integration/typed-serialization-matrix/case.trn:43:110-43:111) */
        { Site { function: 89, file: 57, line: 43, column: 110, end_line: 43, end_column: 111 } },
        /* terrane-site-row: site 666: /typed-serialization-matrix::test-matrix (tests/integration/typed-serialization-matrix/case.trn:43:90-43:112) */
        { Site { function: 89, file: 57, line: 43, column: 90, end_line: 43, end_column: 112 } },
        /* terrane-site-row: site 667: /typed-tuple-decode-shapes::test-scenario (tests/integration/typed-tuple-decode-shapes/case.trn:11:52-11:53) */
        { Site { function: 90, file: 58, line: 11, column: 52, end_line: 11, end_column: 53 } },
        /* terrane-site-row: site 668: /typed-tuple-decode-shapes::test-scenario (tests/integration/typed-tuple-decode-shapes/case.trn:11:33-11:54) */
        { Site { function: 90, file: 58, line: 11, column: 33, end_line: 11, end_column: 54 } },
        /* terrane-site-row: site 669: /typed-tuple-decode-shapes::test-scenario (tests/integration/typed-tuple-decode-shapes/case.trn:11:61-11:82) */
        { Site { function: 90, file: 58, line: 11, column: 61, end_line: 11, end_column: 82 } },
        /* terrane-site-row: site 670: /typed-tuple-decode-shapes::test-scenario (tests/integration/typed-tuple-decode-shapes/case.trn:11:83-11:84) */
        { Site { function: 90, file: 58, line: 11, column: 83, end_line: 11, end_column: 84 } },
        /* terrane-site-row: site 671: /typed-tuple-decode-shapes::test-scenario (tests/integration/typed-tuple-decode-shapes/case.trn:11:61-11:85) */
        { Site { function: 90, file: 58, line: 11, column: 61, end_line: 11, end_column: 85 } },
        /* terrane-site-row: site 672: /typed-tuple-decode-shapes::test-scenario (tests/integration/typed-tuple-decode-shapes/case.trn:14:61-14:80) */
        { Site { function: 90, file: 58, line: 14, column: 61, end_line: 14, end_column: 80 } },
        /* terrane-site-row: site 673: /typed-tuple-decode-shapes::test-scenario (tests/integration/typed-tuple-decode-shapes/case.trn:17:32-17:47) */
        { Site { function: 90, file: 58, line: 17, column: 32, end_line: 17, end_column: 47 } },
        /* terrane-site-row: site 674: /typed-tuple-decode-shapes::test-scenario (tests/integration/typed-tuple-decode-shapes/case.trn:19:49-19:50) */
        { Site { function: 90, file: 58, line: 19, column: 49, end_line: 19, end_column: 50 } },
        /* terrane-site-row: site 675: /typed-tuple-decode-shapes::test-scenario (tests/integration/typed-tuple-decode-shapes/case.trn:19:31-19:51) */
        { Site { function: 90, file: 58, line: 19, column: 31, end_line: 19, end_column: 51 } },
        /* terrane-site-row: site 676: /typed-tuple-decode-shapes::test-scenario (tests/integration/typed-tuple-decode-shapes/case.trn:19:81-19:82) */
        { Site { function: 90, file: 58, line: 19, column: 81, end_line: 19, end_column: 82 } },
        /* terrane-site-row: site 677: /typed-tuple-decode-shapes::test-scenario (tests/integration/typed-tuple-decode-shapes/case.trn:19:63-19:83) */
        { Site { function: 90, file: 58, line: 19, column: 63, end_line: 19, end_column: 83 } },
        /* terrane-site-row: site 678: /typed-tuple-decode-shapes::test-scenario (tests/integration/typed-tuple-decode-shapes/case.trn:21:34-21:51) */
        { Site { function: 90, file: 58, line: 21, column: 34, end_line: 21, end_column: 51 } },
        /* terrane-site-row: site 679: /typed-tuple-decode-shapes::test-scenario (tests/integration/typed-tuple-decode-shapes/case.trn:21:52-21:53) */
        { Site { function: 90, file: 58, line: 21, column: 52, end_line: 21, end_column: 53 } },
        /* terrane-site-row: site 680: /typed-tuple-decode-shapes::test-scenario (tests/integration/typed-tuple-decode-shapes/case.trn:21:34-21:54) */
        { Site { function: 90, file: 58, line: 21, column: 34, end_line: 21, end_column: 54 } },
        /* terrane-site-row: site 681: /core/regex::matches (core/regex.trn:43:9-43:55) */
        { Site { function: 91, file: 59, line: 43, column: 9, end_line: 43, end_column: 55 } },
        /* terrane-site-row: site 682: /core/regex::match (core/regex.trn:48:9-48:55) */
        { Site { function: 92, file: 59, line: 48, column: 9, end_line: 48, end_column: 55 } },
        /* terrane-site-row: site 683: /core/regex::captures (core/regex.trn:53:9-53:55) */
        { Site { function: 93, file: 59, line: 53, column: 9, end_line: 53, end_column: 55 } },
        /* terrane-site-row: site 684: /core/regex::check-match-error (core/regex.trn:61:9-61:49) */
        { Site { function: 94, file: 59, line: 61, column: 9, end_line: 61, end_column: 49 } },
        /* terrane-site-row: site 685: /core/regex::compile (core/regex.trn:67:9-67:48) */
        { Site { function: 95, file: 59, line: 67, column: 9, end_line: 67, end_column: 48 } },
        /* terrane-site-row: site 686: /core/testing::fail (core/testing.trn:43:5-43:41) */
        { Site { function: 96, file: 60, line: 43, column: 5, end_line: 43, end_column: 41 } },
        /* terrane-site-row: site 687: /core/testing::skip (core/testing.trn:46:5-46:37) */
        { Site { function: 97, file: 60, line: 46, column: 5, end_line: 46, end_column: 37 } },
        /* terrane-site-row: site 688: /core/testing::assert (core/testing.trn:50:9-50:36) */
        { Site { function: 98, file: 60, line: 50, column: 9, end_line: 50, end_column: 36 } },
        /* terrane-site-row: site 689: /core/testing::deny (core/testing.trn:55:9-55:42) */
        { Site { function: 99, file: 60, line: 55, column: 9, end_line: 55, end_column: 42 } },
        /* terrane-site-row: site 690: /core/testing::fail-comparison (core/testing.trn:64:5-64:18) */
        { Site { function: 100, file: 60, line: 64, column: 5, end_line: 64, end_column: 18 } },
        /* terrane-site-row: site 691: /core/testing::fail-values (core/testing.trn:67:5-67:75) */
        { Site { function: 101, file: 60, line: 67, column: 5, end_line: 67, end_column: 75 } },
        /* terrane-site-row: site 692: /core/testing::fail-near (core/testing.trn:77:5-77:18) */
        { Site { function: 102, file: 60, line: 77, column: 5, end_line: 77, end_column: 18 } },
        /* terrane-site-row: site 693: /core/testing::assert-equal-int (core/testing.trn:81:9-81:115) */
        { Site { function: 103, file: 60, line: 81, column: 9, end_line: 81, end_column: 115 } },
        /* terrane-site-row: site 694: /core/testing::assert-not-equal-int (core/testing.trn:86:9-86:127) */
        { Site { function: 104, file: 60, line: 86, column: 9, end_line: 86, end_column: 127 } },
        /* terrane-site-row: site 695: /core/testing::assert-equal-string (core/testing.trn:91:9-91:66) */
        { Site { function: 105, file: 60, line: 91, column: 9, end_line: 91, end_column: 66 } },
        /* terrane-site-row: site 696: /core/testing::assert-not-equal-string (core/testing.trn:96:9-96:78) */
        { Site { function: 106, file: 60, line: 96, column: 9, end_line: 96, end_column: 78 } },
        /* terrane-site-row: site 697: /core/testing::assert-equal-bool (core/testing.trn:101:9-101:117) */
        { Site { function: 107, file: 60, line: 101, column: 9, end_line: 101, end_column: 117 } },
        /* terrane-site-row: site 698: /core/testing::assert-not-equal-bool (core/testing.trn:106:9-106:129) */
        { Site { function: 108, file: 60, line: 106, column: 9, end_line: 106, end_column: 129 } },
        /* terrane-site-row: site 699: /core/testing::assert-equal-float64 (core/testing.trn:111:9-111:124) */
        { Site { function: 109, file: 60, line: 111, column: 9, end_line: 111, end_column: 124 } },
        /* terrane-site-row: site 700: /core/testing::assert-not-equal-float64 (core/testing.trn:116:9-116:136) */
        { Site { function: 110, file: 60, line: 116, column: 9, end_line: 116, end_column: 136 } },
        /* terrane-site-row: site 701: /core/testing::assert-equal-bytes (core/testing.trn:121:9-121:116) */
        { Site { function: 111, file: 60, line: 121, column: 9, end_line: 121, end_column: 116 } },
        /* terrane-site-row: site 702: /core/testing::assert-not-equal-bytes (core/testing.trn:126:9-126:128) */
        { Site { function: 112, file: 60, line: 126, column: 9, end_line: 126, end_column: 128 } },
        /* terrane-site-row: site 703: /core/testing::assert-present-int (core/testing.trn:131:9-131:43) */
        { Site { function: 113, file: 60, line: 131, column: 9, end_line: 131, end_column: 43 } },
        /* terrane-site-row: site 704: /core/testing::assert-none-int (core/testing.trn:136:9-136:36) */
        { Site { function: 114, file: 60, line: 136, column: 9, end_line: 136, end_column: 36 } },
        /* terrane-site-row: site 705: /core/testing::assert-present-string (core/testing.trn:141:9-141:42) */
        { Site { function: 115, file: 60, line: 141, column: 9, end_line: 141, end_column: 42 } },
        /* terrane-site-row: site 706: /core/testing::assert-none-string (core/testing.trn:146:9-146:35) */
        { Site { function: 116, file: 60, line: 146, column: 9, end_line: 146, end_column: 35 } },
        /* terrane-site-row: site 707: /core/testing::assert-present-bool (core/testing.trn:151:9-151:43) */
        { Site { function: 117, file: 60, line: 151, column: 9, end_line: 151, end_column: 43 } },
        /* terrane-site-row: site 708: /core/testing::assert-none-bool (core/testing.trn:156:9-156:36) */
        { Site { function: 118, file: 60, line: 156, column: 9, end_line: 156, end_column: 36 } },
        /* terrane-site-row: site 709: /core/testing::assert-present-float64 (core/testing.trn:161:9-161:50) */
        { Site { function: 119, file: 60, line: 161, column: 9, end_line: 161, end_column: 50 } },
        /* terrane-site-row: site 710: /core/testing::assert-none-float64 (core/testing.trn:166:9-166:43) */
        { Site { function: 120, file: 60, line: 166, column: 9, end_line: 166, end_column: 43 } },
        /* terrane-site-row: site 711: /core/testing::assert-present-bytes (core/testing.trn:171:9-171:39) */
        { Site { function: 121, file: 60, line: 171, column: 9, end_line: 171, end_column: 39 } },
        /* terrane-site-row: site 712: /core/testing::assert-none-bytes (core/testing.trn:176:9-176:34) */
        { Site { function: 122, file: 60, line: 176, column: 9, end_line: 176, end_column: 34 } },
        /* terrane-site-row: site 713: /core/testing::assert-near (core/testing.trn:181:9-181:111) */
        { Site { function: 123, file: 60, line: 181, column: 9, end_line: 181, end_column: 111 } },
        /* terrane-site-row: site 714: /core/testing::assert-near (core/testing.trn:186:9-186:47) */
        { Site { function: 123, file: 60, line: 186, column: 9, end_line: 186, end_column: 47 } },
        /* terrane-site-row: site 715: /core/testing::assert-throws (core/testing.trn:191:9-191:19) */
        { Site { function: 124, file: 60, line: 191, column: 9, end_line: 191, end_column: 19 } },
        /* terrane-site-row: site 716: /core/testing::assert-throws (core/testing.trn:195:9-195:113) */
        { Site { function: 124, file: 60, line: 195, column: 9, end_line: 195, end_column: 113 } },
        /* terrane-site-row: site 717: /core/testing::assert-throws (core/testing.trn:196:5-196:70) */
        { Site { function: 124, file: 60, line: 196, column: 5, end_line: 196, end_column: 70 } },
        /* terrane-site-row: site 718: /core/testing::test-arguments (core/testing.trn:210:37-210:42) */
        { Site { function: 125, file: 60, line: 210, column: 37, end_line: 210, end_column: 42 } },
        /* terrane-site-row: site 719: /core/testing::test-arguments (core/testing.trn:210:28-210:43) */
        { Site { function: 125, file: 60, line: 210, column: 28, end_line: 210, end_column: 43 } },
        /* terrane-site-row: site 720: /core/testing::test-deadline (core/testing.trn:215:12-215:68) */
        { Site { function: 126, file: 60, line: 215, column: 12, end_line: 215, end_column: 68 } },
        /* terrane-site-row: site 721: /core/testing::advance-time (core/testing.trn:241:9-241:49) */
        { Site { function: 127, file: 60, line: 241, column: 9, end_line: 241, end_column: 49 } },
        /* terrane-site-row: site 722: /core/testing::advance-time (core/testing.trn:243:9-243:69) */
        { Site { function: 127, file: 60, line: 243, column: 9, end_line: 243, end_column: 69 } },
        /* terrane-site-row: site 723: /core/documents::mapping-required-fields (core/documents.trn:147:24-147:29) */
        { Site { function: 128, file: 61, line: 147, column: 24, end_line: 147, end_column: 29 } },
        /* terrane-site-row: site 724: /core/documents::mapping-required-fields (core/documents.trn:147:17-147:30) */
        { Site { function: 128, file: 61, line: 147, column: 17, end_line: 147, end_column: 30 } },
        /* terrane-site-row: site 725: /core/documents::mapping-required-fields (core/documents.trn:151:32-151:46) */
        { Site { function: 128, file: 61, line: 151, column: 32, end_line: 151, end_column: 46 } },
        /* terrane-site-row: site 726: /core/documents::mapping-required-fields (core/documents.trn:151:16-151:47) */
        { Site { function: 128, file: 61, line: 151, column: 16, end_line: 151, end_column: 47 } },
        /* terrane-site-row: site 727: /core/documents::mapping-required-fields (core/documents.trn:157:31-157:44) */
        { Site { function: 128, file: 61, line: 157, column: 31, end_line: 157, end_column: 44 } },
        /* terrane-site-row: site 728: /core/documents::mapping-required-fields (core/documents.trn:157:16-157:45) */
        { Site { function: 128, file: 61, line: 157, column: 16, end_line: 157, end_column: 45 } },
        /* terrane-site-row: site 729: /core/documents::decode-document (core/documents.trn:170:32-170:43) */
        { Site { function: 129, file: 61, line: 170, column: 32, end_line: 170, end_column: 43 } },
        /* terrane-site-row: site 730: /core/documents::decode-document (core/documents.trn:170:12-170:44) */
        { Site { function: 129, file: 61, line: 170, column: 12, end_line: 170, end_column: 44 } },
        /* terrane-site-row: site 731: /core/documents::decode-document (core/documents.trn:171:57-171:68) */
        { Site { function: 129, file: 61, line: 171, column: 57, end_line: 171, end_column: 68 } },
        /* terrane-site-row: site 732: /core/documents::decode-document (core/documents.trn:171:37-171:69) */
        { Site { function: 129, file: 61, line: 171, column: 37, end_line: 171, end_column: 69 } },
        /* terrane-site-row: site 733: /core/documents::decode-document (core/documents.trn:177:35-177:48) */
        { Site { function: 129, file: 61, line: 177, column: 35, end_line: 177, end_column: 48 } },
        /* terrane-site-row: site 734: /core/documents::decode-document (core/documents.trn:177:12-177:49) */
        { Site { function: 129, file: 61, line: 177, column: 12, end_line: 177, end_column: 49 } },
        /* terrane-site-row: site 735: /core/documents::decode-document (core/documents.trn:178:59-178:72) */
        { Site { function: 129, file: 61, line: 178, column: 59, end_line: 178, end_column: 72 } },
        /* terrane-site-row: site 736: /core/documents::decode-document (core/documents.trn:178:36-178:73) */
        { Site { function: 129, file: 61, line: 178, column: 36, end_line: 178, end_column: 73 } },
        /* terrane-site-row: site 737: /core/documents::decode-document (core/documents.trn:179:59-179:72) */
        { Site { function: 129, file: 61, line: 179, column: 59, end_line: 179, end_column: 72 } },
        /* terrane-site-row: site 738: /core/documents::decode-document (core/documents.trn:179:36-179:73) */
        { Site { function: 129, file: 61, line: 179, column: 36, end_line: 179, end_column: 73 } },
        /* terrane-site-row: site 739: /core/urls::get (core/urls.trn:23:26-23:31) */
        { Site { function: 130, file: 62, line: 23, column: 26, end_line: 23, end_column: 31 } },
        /* terrane-site-row: site 740: /core/urls::get (core/urls.trn:23:16-23:32) */
        { Site { function: 130, file: 62, line: 23, column: 16, end_line: 23, end_column: 32 } },
        /* terrane-site-row: site 741: /core/urls::get (core/urls.trn:24:36-24:41) */
        { Site { function: 130, file: 62, line: 24, column: 36, end_line: 24, end_column: 41 } },
        /* terrane-site-row: site 742: /core/urls::get (core/urls.trn:24:24-24:42) */
        { Site { function: 130, file: 62, line: 24, column: 24, end_line: 24, end_column: 42 } },
        /* terrane-site-row: site 743: /core/urls::get-all (core/urls.trn:32:26-32:31) */
        { Site { function: 131, file: 62, line: 32, column: 26, end_line: 32, end_column: 31 } },
        /* terrane-site-row: site 744: /core/urls::get-all (core/urls.trn:32:16-32:32) */
        { Site { function: 131, file: 62, line: 32, column: 16, end_line: 32, end_column: 32 } },
        /* terrane-site-row: site 745: /core/urls::get-all (core/urls.trn:33:44-33:49) */
        { Site { function: 131, file: 62, line: 33, column: 44, end_line: 33, end_column: 49 } },
        /* terrane-site-row: site 746: /core/urls::get-all (core/urls.trn:33:32-33:50) */
        { Site { function: 131, file: 62, line: 33, column: 32, end_line: 33, end_column: 50 } },
        /* terrane-site-row: site 747: /core/process::current-executable (core/process.trn:42:9-42:74) */
        { Site { function: 132, file: 63, line: 42, column: 9, end_line: 42, end_column: 74 } },
        /* terrane-site-row: site 748: /core/process::arguments (core/process.trn:67:57-67:62) */
        { Site { function: 133, file: 63, line: 67, column: 57, end_line: 67, end_column: 62 } },
        /* terrane-site-row: site 749: /core/process::arguments (core/process.trn:67:49-67:63) */
        { Site { function: 133, file: 63, line: 67, column: 49, end_line: 67, end_column: 63 } },
        /* terrane-site-row: site 750: /core/process::environment (core/process.trn:76:48-76:53) */
        { Site { function: 134, file: 63, line: 76, column: 48, end_line: 76, end_column: 53 } },
        /* terrane-site-row: site 751: /core/process::environment (core/process.trn:76:40-76:54) */
        { Site { function: 134, file: 63, line: 76, column: 40, end_line: 76, end_column: 54 } },
        /* terrane-site-row: site 752: /core/process::environment (core/process.trn:77:49-77:58) */
        { Site { function: 134, file: 63, line: 77, column: 49, end_line: 77, end_column: 58 } },
        /* terrane-site-row: site 753: /core/process::environment (core/process.trn:77:41-77:59) */
        { Site { function: 134, file: 63, line: 77, column: 41, end_line: 77, end_column: 59 } },
        /* terrane-site-row: site 754: /core/process::parse-command-line (core/process.trn:112:29-112:34) */
        { Site { function: 135, file: 63, line: 112, column: 29, end_line: 112, end_column: 34 } },
        /* terrane-site-row: site 755: /core/process::parse-command-line (core/process.trn:112:20-112:35) */
        { Site { function: 135, file: 63, line: 112, column: 20, end_line: 112, end_column: 35 } },
        /* terrane-site-row: site 756: /core/process::parse-command-line (core/process.trn:127:52-127:61) */
        { Site { function: 135, file: 63, line: 127, column: 52, end_line: 127, end_column: 61 } },
        /* terrane-site-row: site 757: /core/process::parse-command-line (core/process.trn:127:43-127:62) */
        { Site { function: 135, file: 63, line: 127, column: 43, end_line: 127, end_column: 62 } },
        /* terrane-site-row: site 758: /core/time::multiply (core/time.trn:62:13-62:45) */
        { Site { function: 136, file: 64, line: 62, column: 13, end_line: 62, end_column: 45 } },
        /* terrane-site-row: site 759: /core/time::seconds (core/time.trn:38:13-38:45) */
        { Site { function: 137, file: 64, line: 38, column: 13, end_line: 38, end_column: 45 } },
        /* terrane-site-row: site 760: /core/time::milliseconds (core/time.trn:43:13-43:45) */
        { Site { function: 138, file: 64, line: 43, column: 13, end_line: 43, end_column: 45 } },
        /* terrane-site-row: site 761: /core/time::microseconds (core/time.trn:48:13-48:45) */
        { Site { function: 139, file: 64, line: 48, column: 13, end_line: 48, end_column: 45 } },
        /* terrane-site-row: site 762: /core/time::nanoseconds (core/time.trn:53:13-53:45) */
        { Site { function: 140, file: 64, line: 53, column: 13, end_line: 53, end_column: 45 } },
        /* terrane-site-row: site 763: /core/time::duration-until (core/time.trn:76:13-76:45) */
        { Site { function: 141, file: 64, line: 76, column: 13, end_line: 76, end_column: 45 } },
        /* terrane-site-row: site 764: /core/time::at (core/time.trn:105:13-105:45) */
        { Site { function: 142, file: 64, line: 105, column: 13, end_line: 105, end_column: 45 } },
        /* terrane-site-row: site 765: /core/time::sleep-until (core/time.trn:161:13-161:45) */
        { Site { function: 143, file: 64, line: 161, column: 13, end_line: 161, end_column: 45 } },
        /* terrane-site-row: site 766: /core/time::interval (core/time.trn:172:13-172:45) */
        { Site { function: 144, file: 64, line: 172, column: 13, end_line: 172, end_column: 45 } },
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
pub(crate) static TERRANE_TEST_TIME_NANOS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(
    0,
);
#[allow(dead_code, reason = "time support is shared by task scopes and clock packages")]
fn terrane_time_domain() -> terrane_int_support::Int {
    terrane_int_support::Int::from(2_i128)
}
#[allow(dead_code, reason = "time support is shared by task scopes and clock packages")]
fn terrane_time_monotonic() -> terrane_int_support::Int {
    terrane_int_support::Int::from_u128(
        u128::from(TERRANE_TEST_TIME_NANOS.load(std::sync::atomic::Ordering::Acquire)),
    )
}
#[allow(dead_code, reason = "time support is shared by task scopes and clock packages")]
fn terrane_time_deadline_expired(target: &terrane_int_support::Int) -> bool {
    terrane_time_monotonic() >= target.clone()
}
#[allow(dead_code, reason = "time support is shared by task scopes and clock packages")]
async fn terrane_time_sleep_until(target: terrane_int_support::Int) {
    let target = terrane_int_support::checked_coerce::<u64>(&target)
        .expect("controlled test clock target exceeds the host clock range");
    TERRANE_TEST_TIME_NANOS.fetch_max(target, std::sync::atomic::Ordering::AcqRel);
}
#[allow(dead_code, reason = "time support is shared by task scopes and clock packages")]
fn terrane_time_sleep_after(
    elapsed: terrane_int_support::Int,
) -> impl Future<Output = ()> {
    let target = terrane_time_monotonic() + elapsed;
    async move {
        terrane_time_sleep_until(target).await;
    }
}
pub fn terrane_unhex(text: &str) -> Vec<u8> {
    fn digit(byte: u8) -> Option<u8> {
        match byte {
            b'0'..=b'9' => Some(byte - b'0'),
            b'a'..=b'f' => Some(byte - b'a' + 10),
            b'A'..=b'F' => Some(byte - b'A' + 10),
            _ => None,
        }
    }
    text.as_bytes()
        .chunks_exact(2)
        .filter_map(|pair| Some(digit(pair[0])? << 4 | digit(pair[1])?))
        .collect()
}
fn terrane_hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut encoded = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(encoded, "{byte:02x}").expect("writing to a string cannot fail");
    }
    encoded
}
pub fn terrane_platform_value(value: std::ffi::OsString) -> String {
    terrane_platform_support::platform_value(value)
}
fn terrane_platform_value_from_text(value: &str) -> String {
    format!("text:{value}")
}
fn terrane_platform_value_from_bytes(value: &[u8]) -> String {
    format!("raw:{}", terrane_hex(value))
}
pub fn terrane_platform_value_is_text(value: &str) -> bool {
    value.starts_with("text:")
}
pub fn terrane_platform_value_text(value: &str) -> String {
    value.strip_prefix("text:").unwrap_or("").to_owned()
}
pub fn terrane_platform_value_bytes(value: &str) -> Vec<u8> {
    value.strip_prefix("raw:").map(terrane_unhex).unwrap_or_default()
}
pub fn terrane_process_arguments() -> Vec<String> {
    std::env::args_os().skip(1).map(terrane_platform_value).collect()
}
pub fn terrane_process_id() -> terrane_int_support::Int {
    terrane_int_support::Int::from(i64::from(std::process::id()))
}
pub fn terrane_process_group_id() -> terrane_int_support::Int {
    terrane_int_support::Int::from(
        i64::from(terrane_platform_support::process_group_id()),
    )
}
pub fn terrane_environment_entries() -> Vec<String> {
    std::env::vars_os()
        .flat_map(|(name, value)| [
            terrane_platform_value(name),
            terrane_platform_value(value),
        ])
        .collect()
}
pub fn terrane_process_exit(code: terrane_int_support::Int) {
    let code = terrane_int_support::checked_coerce::<i32>(&code).unwrap_or(255);
    std::process::exit(code)
}
fn terrane_decode_platform_value(value: String) -> std::ffi::OsString {
    if let Some(text) = value.strip_prefix("text:") {
        return std::ffi::OsString::from(text);
    }
    let bytes = value.strip_prefix("raw:").map(terrane_unhex).unwrap_or_default();
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt as _;
        std::ffi::OsString::from_vec(bytes)
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt as _;
        let wide = bytes
            .chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]));
        std::ffi::OsString::from_wide(&wide.collect::<Vec<_>>())
    }
}
const TERRANE_TEST_PROCESS_CAPTURE_LIMIT: usize = 1024 * 1024;
const TERRANE_TEST_PROCESS_POLL_INTERVAL: std::time::Duration = std::time::Duration::from_millis(
    5,
);
const TERRANE_TEST_PROCESS_OUTPUT_CLOSE_TIMEOUT: std::time::Duration = std::time::Duration::from_millis(
    250,
);
struct TerraneTestCapturedOutput {
    bytes: Vec<u8>,
    truncated: bool,
}
fn terrane_read_process_output(
    mut stream: impl std::io::Read,
) -> TerraneTestCapturedOutput {
    let mut output = TerraneTestCapturedOutput {
        bytes: Vec::new(),
        truncated: false,
    };
    let mut buffer = [0_u8; 8192];
    while let Ok(read) = stream.read(&mut buffer) {
        if read == 0 {
            break;
        }
        let available = TERRANE_TEST_PROCESS_CAPTURE_LIMIT
            .saturating_sub(output.bytes.len());
        output.bytes.extend_from_slice(&buffer[..read.min(available)]);
        output.truncated |= read > available;
    }
    output
}
fn terrane_spawn_process_reader(
    stream: impl std::io::Read + Send + 'static,
) -> std::sync::mpsc::Receiver<TerraneTestCapturedOutput> {
    let (sender, receiver) = std::sync::mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let _ = sender.send(terrane_read_process_output(stream));
    });
    receiver
}
fn terrane_wait_fixture_child(
    child: &mut std::process::Child,
    timeout: std::time::Duration,
) -> Result<(std::process::ExitStatus, bool), String> {
    let started = std::time::Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok((status, false)),
            Ok(None) if started.elapsed() < timeout => {
                std::thread::sleep(TERRANE_TEST_PROCESS_POLL_INTERVAL);
            }
            Ok(None) => {
                child
                    .kill()
                    .map_err(|error| {
                        format!("cannot terminate timed-out fixture: {error}")
                    })?;
                return child
                    .wait()
                    .map(|status| (status, true))
                    .map_err(|error| format!("cannot reap timed-out fixture: {error}"));
            }
            Err(error) => return Err(format!("cannot observe process fixture: {error}")),
        }
    }
}
pub fn terrane_test_spawn(
    artifact: String,
    arguments: terrane_collection_support::List<String>,
    environment: terrane_collection_support::List<String>,
    input: Vec<u8>,
    deadline_milliseconds: terrane_int_support::Int,
) -> TerranePlatformResult {
    use std::io::Write as _;
    use std::process::Stdio;
    use std::time::Duration;
    let Some(timeout) = terrane_int_support::checked_coerce::<
        u64,
    >(&deadline_milliseconds) else {
        return TerranePlatformResult::error(
            "process deadline does not fit milliseconds",
        );
    };
    let environment = environment.into_iter().collect::<Vec<_>>();
    if !environment.len().is_multiple_of(2) {
        return TerranePlatformResult::error("process fixture environment is not paired");
    }
    let mut command = std::process::Command::new(artifact);
    command
        .args(arguments.into_iter().map(terrane_decode_platform_value))
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for pair in environment.chunks_exact(2) {
        command
            .env(
                terrane_decode_platform_value(pair[0].clone()),
                terrane_decode_platform_value(pair[1].clone()),
            );
    }
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            return TerranePlatformResult::error(
                format!("cannot spawn fixture: {error}"),
            );
        }
    };
    let stdout = terrane_spawn_process_reader(
        child.stdout.take().expect("captured child stdout"),
    );
    let stderr = terrane_spawn_process_reader(
        child.stderr.take().expect("captured child stderr"),
    );
    if let Some(mut stdin) = child.stdin.take() {
        std::thread::spawn(move || {
            let _ = stdin.write_all(&input);
        });
    }
    let (status, deadline_exceeded) = match terrane_wait_fixture_child(
        &mut child,
        Duration::from_millis(timeout),
    ) {
        Ok(result) => result,
        Err(error) => return TerranePlatformResult::error(error),
    };
    let output = match stdout.recv_timeout(TERRANE_TEST_PROCESS_OUTPUT_CLOSE_TIMEOUT) {
        Ok(output) => output,
        Err(_) => {
            return TerranePlatformResult::error(
                "fixture stdout did not close after exit",
            );
        }
    };
    let error = match stderr.recv_timeout(TERRANE_TEST_PROCESS_OUTPUT_CLOSE_TIMEOUT) {
        Ok(error) => error,
        Err(_) => {
            return TerranePlatformResult::error(
                "fixture stderr did not close after exit",
            );
        }
    };
    TerranePlatformResult {
        failed: false,
        deadline_exceeded,
        data: output.bytes,
        entries: vec![
            format!("raw:{}", terrane_hex(&error.bytes)), output.truncated.to_string(),
            error.truncated.to_string(),
        ],
        number: status.code().map_or(-1, i128::from),
        flag: status.code().is_none(),
        ..TerranePlatformResult::default()
    }
}
pub fn terrane_test_result_failed(result: &TerranePlatformResult) -> bool {
    result.failed
}
pub fn terrane_test_result_deadline_exceeded(result: &TerranePlatformResult) -> bool {
    result.deadline_exceeded
}
pub fn terrane_test_result_message(result: &TerranePlatformResult) -> String {
    result.message.clone()
}
pub fn terrane_test_result_exit_code(
    result: &TerranePlatformResult,
) -> terrane_int_support::Int {
    terrane_int_support::Int::from(result.number)
}
pub fn terrane_test_result_crashed(result: &TerranePlatformResult) -> bool {
    result.flag
}
pub fn terrane_test_result_stdout(result: &TerranePlatformResult) -> Vec<u8> {
    result.data.clone()
}
pub fn terrane_test_result_stderr(result: &TerranePlatformResult) -> Vec<u8> {
    result
        .entries
        .first()
        .and_then(|value| value.strip_prefix("raw:"))
        .map(terrane_unhex)
        .unwrap_or_default()
}
pub fn terrane_test_result_stdout_truncated(result: &TerranePlatformResult) -> bool {
    result.entries.get(1).is_some_and(|value| value == "true")
}
pub fn terrane_test_result_stderr_truncated(result: &TerranePlatformResult) -> bool {
    result.entries.get(2).is_some_and(|value| value == "true")
}
fn terrane_test_render_int(value: terrane_int_support::Int) -> String {
    value.to_string()
}
fn terrane_test_render_float64(value: f64) -> String {
    value.to_string()
}
fn terrane_test_render_bytes(value: Vec<u8>) -> String {
    format!("0x{}", terrane_hex(&value))
}
fn terrane_test_render_bool(value: bool) -> String {
    value.to_string()
}
fn terrane_test_deadline_nanoseconds() -> terrane_int_support::Int {
    let value = std::env::var("TERRANE_TEST_DEADLINE_NANOSECONDS")
        .ok()
        .and_then(|value| value.parse::<u128>().ok())
        .unwrap_or_default();
    terrane_int_support::Int::from_u128(value)
}
fn terrane_test_time_advance(nanoseconds: terrane_int_support::Int) -> bool {
    let Some(nanoseconds) = terrane_int_support::checked_coerce::<u64>(&nanoseconds)
    else {
        return false;
    };
    if TERRANE_TEST_TIME_NANOS
        .try_update(
            std::sync::atomic::Ordering::AcqRel,
            std::sync::atomic::Ordering::Acquire,
            |current| current.checked_add(nanoseconds),
        )
        .is_err()
    {
        return false;
    }
    true
}
pub fn terrane_limit(value: &terrane_int_support::Int) -> usize {
    value.as_usize().unwrap_or(0)
}
pub fn terrane_index(value: &terrane_int_support::Int) -> Option<usize> {
    value.as_usize()
}
pub fn terrane_empty_document() -> terrane_document_support::DataResult {
    terrane_document_support::parse_json("null", 0, 4)
}
pub fn terrane_make_document_none() -> terrane_document_support::DataResult {
    terrane_document_support::document_none()
}
pub fn terrane_make_document_bool(value: bool) -> terrane_document_support::DataResult {
    terrane_document_support::document_bool(value)
}
pub fn terrane_make_document_string(
    value: String,
) -> terrane_document_support::DataResult {
    terrane_document_support::document_string(value)
}
pub fn terrane_make_document_integer(
    value: String,
) -> terrane_document_support::DataResult {
    terrane_document_support::document_integer(&value)
}
pub fn terrane_make_document_decimal(
    value: String,
) -> terrane_document_support::DataResult {
    terrane_document_support::document_decimal(&value)
}
pub fn terrane_make_document_list<'a>(
    items: impl IntoIterator<Item = &'a terrane_document_support::DataResult>,
) -> terrane_document_support::DataResult {
    terrane_document_support::document_list(items)
}
pub fn terrane_make_document_map<'a>(
    entries: impl IntoIterator<
        Item = (&'a str, &'a terrane_document_support::DataResult),
    >,
) -> terrane_document_support::DataResult {
    terrane_document_support::document_map(entries)
}
pub fn terrane_data_failed(result: &terrane_document_support::DataResult) -> bool {
    result.failed
}
pub fn terrane_data_message(result: &terrane_document_support::DataResult) -> String {
    result.message.clone()
}
pub fn terrane_data_path(result: &terrane_document_support::DataResult) -> String {
    result.path.clone()
}
pub fn terrane_data_expected(result: &terrane_document_support::DataResult) -> String {
    result.expected.clone()
}
pub fn terrane_data_encoded(result: &terrane_document_support::DataResult) -> String {
    result.encoded.clone()
}
pub fn terrane_document_kind(result: &terrane_document_support::DataResult) -> String {
    terrane_document_support::document_kind(result)
}
pub fn terrane_document_text(result: &terrane_document_support::DataResult) -> String {
    terrane_document_support::document_text(result)
}
pub fn terrane_document_coefficient(
    result: &terrane_document_support::DataResult,
) -> String {
    terrane_document_support::document_coefficient(result)
}
pub fn terrane_document_exponent(
    result: &terrane_document_support::DataResult,
) -> terrane_int_support::Int {
    terrane_int_support::Int::from(terrane_document_support::document_exponent(result))
}
pub fn terrane_document_length(
    result: &terrane_document_support::DataResult,
) -> terrane_int_support::Int {
    terrane_int_support::Int::from(
        i128::try_from(terrane_document_support::document_length(result))
            .expect("document length fits in i128"),
    )
}
pub fn terrane_document_item(
    result: &terrane_document_support::DataResult,
    index: terrane_int_support::Int,
) -> terrane_document_support::DataResult {
    terrane_index(&index)
        .map_or_else(
            || terrane_document_support::invalid_document_index(),
            |index| terrane_document_support::document_item(result, index),
        )
}
pub fn terrane_document_key(
    result: &terrane_document_support::DataResult,
    index: terrane_int_support::Int,
) -> String {
    terrane_index(&index)
        .map_or_else(
            String::new,
            |index| terrane_document_support::document_key(result, index),
        )
}
pub fn terrane_document_field(
    result: &terrane_document_support::DataResult,
    key: String,
) -> terrane_document_support::DataResult {
    terrane_document_support::document_field(result, &key)
}
pub fn terrane_string_list(
    value: terrane_collection_support::List<String>,
) -> Vec<String> {
    value.into_iter().collect()
}
pub fn terrane_validate_mapping(
    result: &terrane_document_support::DataResult,
    expected_kind: String,
    required_fields: terrane_collection_support::List<String>,
    declared_fields: terrane_collection_support::List<String>,
    default_fields: terrane_collection_support::List<String>,
    default_values: terrane_collection_support::List<String>,
    allow_unknown: bool,
) -> terrane_document_support::DataResult {
    let required_fields = terrane_string_list(required_fields);
    let declared_fields = terrane_string_list(declared_fields);
    let default_fields = terrane_string_list(default_fields);
    let default_values = terrane_string_list(default_values);
    terrane_document_support::validate_mapping(
        result,
        &expected_kind,
        &required_fields,
        &declared_fields,
        &default_fields,
        &default_values,
        allow_unknown,
    )
}
pub fn terrane_json_parse(
    input: String,
    max_depth: terrane_int_support::Int,
    max_bytes: terrane_int_support::Int,
) -> terrane_document_support::DataResult {
    terrane_document_support::parse_json(
        &input,
        terrane_limit(&max_depth),
        terrane_limit(&max_bytes),
    )
}
pub fn terrane_json_canonical(
    value: &terrane_document_support::DataResult,
) -> terrane_document_support::DataResult {
    terrane_document_support::canonical_json(value)
}
pub fn terrane_json_stringify(
    value: &terrane_document_support::DataResult,
    max_depth: terrane_int_support::Int,
    max_bytes: terrane_int_support::Int,
) -> terrane_document_support::DataResult {
    terrane_document_support::stringify_json_bounded(
        value,
        terrane_limit(&max_depth),
        terrane_limit(&max_bytes),
    )
}
pub fn terrane_yaml_parse(
    input: String,
    max_depth: terrane_int_support::Int,
    max_bytes: terrane_int_support::Int,
    max_aliases: terrane_int_support::Int,
) -> terrane_document_support::DataResult {
    terrane_document_support::parse_yaml(
        &input,
        terrane_limit(&max_depth),
        terrane_limit(&max_bytes),
        terrane_limit(&max_aliases),
    )
}
pub fn terrane_url_limit(value: &terrane_int_support::Int) -> usize {
    value.as_usize().unwrap_or(usize::MAX)
}
pub fn terrane_url_parse(
    input: String,
    base: String,
) -> terrane_document_support::UrlResult {
    terrane_document_support::parse_url(&input, &base)
}
pub fn terrane_url_failed(result: &terrane_document_support::UrlResult) -> bool {
    result.failed
}
pub fn terrane_url_message(result: &terrane_document_support::UrlResult) -> String {
    result.message.clone()
}
pub fn terrane_url_serialized(result: &terrane_document_support::UrlResult) -> String {
    result.serialized.clone()
}
pub fn terrane_url_display(result: &terrane_document_support::UrlResult) -> String {
    result.display.clone()
}
pub fn terrane_url_scheme(result: &terrane_document_support::UrlResult) -> String {
    result.scheme.clone()
}
pub fn terrane_url_username(result: &terrane_document_support::UrlResult) -> String {
    result.username.clone()
}
pub fn terrane_url_password(result: &terrane_document_support::UrlResult) -> String {
    result.password.clone()
}
pub fn terrane_url_host(result: &terrane_document_support::UrlResult) -> String {
    result.host.clone()
}
pub fn terrane_url_port(result: &terrane_document_support::UrlResult) -> String {
    result.port.clone()
}
pub fn terrane_url_path(result: &terrane_document_support::UrlResult) -> String {
    result.path.clone()
}
pub fn terrane_url_query_length(
    result: &terrane_document_support::UrlResult,
) -> terrane_int_support::Int {
    terrane_int_support::Int::from(
        i128::try_from(terrane_document_support::url_query_length(result))
            .expect("query length fits in i128"),
    )
}
pub fn terrane_url_query_key(
    result: &terrane_document_support::UrlResult,
    index: terrane_int_support::Int,
) -> String {
    terrane_document_support::url_query_key(result, terrane_url_limit(&index))
}
pub fn terrane_url_query_value(
    result: &terrane_document_support::UrlResult,
    index: terrane_int_support::Int,
) -> String {
    terrane_document_support::url_query_value(result, terrane_url_limit(&index))
}
pub fn terrane_url_fragment(result: &terrane_document_support::UrlResult) -> String {
    result.fragment.clone()
}
pub fn terrane_url_origin(result: &terrane_document_support::UrlResult) -> String {
    result.origin.clone()
}
#[derive(Clone)]
pub struct TerraneDocumentDiagnostic {
    pub path: String,
    pub expected: String,
    pub actual_kind: String,
    pub reason: &'static str,
    pub message: String,
    pub source: String,
    pub field_source: String,
}
#[derive(Clone)]
pub struct TerraneDocumentDecodeOutcome<T: Clone> {
    pub value: T,
    pub diagnostics: terrane_collection_support::List<TerraneDocumentDiagnostic>,
}
fn __terrane_document_diagnostic(
    path: &impl std::fmt::Display,
    expected: impl Into<String>,
    actual_kind: impl Into<String>,
    reason: &'static str,
    message: impl Into<String>,
    source: &str,
    field_source: &str,
) -> TerraneDocumentDiagnostic {
    TerraneDocumentDiagnostic {
        path: path.to_string(),
        expected: expected.into(),
        actual_kind: actual_kind.into(),
        reason,
        message: message.into(),
        source: source.to_owned(),
        field_source: field_source.to_owned(),
    }
}
enum TerraneDocumentPath<'a> {
    Root(&'a str),
    Field(&'a TerraneDocumentPath<'a>, &'a str),
    MapKey(&'a TerraneDocumentPath<'a>, &'a str),
    Index(&'a TerraneDocumentPath<'a>, usize),
}
impl std::fmt::Display for TerraneDocumentPath<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Root(path) => formatter.write_str(path),
            Self::Field(parent, key) => {
                if !key.is_empty()
                    && key
                        .chars()
                        .all(|character| {
                            character.is_ascii_alphanumeric() || character == '_'
                                || character == '-'
                        })
                {
                    write!(formatter, "{parent}.{key}")
                } else {
                    write!(formatter, "{parent}[{key:?}]")
                }
            }
            Self::MapKey(parent, key) => write!(formatter, "{parent}.{key}"),
            Self::Index(parent, index) => write!(formatter, "{parent}[{index}]"),
        }
    }
}
struct TerraneDocumentShape {
    tuple_length: Option<usize>,
    inner: Option<&'static TerraneDocumentShape>,
}
impl TerraneDocumentShape {
    fn inner(&self) -> &Self {
        self.inner.unwrap_or(self)
    }
}
trait TerraneDocumentDecode: Sized {
    fn terrane_decode_document(
        input: &mut terrane_document_support::Document,
        path: &TerraneDocumentPath<'_>,
        allow_unknown: bool,
        source: &str,
        field_source: &str,
        shape: &TerraneDocumentShape,
    ) -> Result<Self, Vec<TerraneDocumentDiagnostic>>;
}
fn __terrane_decode_document<T: Clone + TerraneDocumentDecode>(
    parsed: Result<
        terrane_document_support::Document,
        terrane_document_support::DataResult,
    >,
    fallback: impl FnOnce() -> T,
    allow_unknown: bool,
    source: &str,
    expected: &str,
    shape: &TerraneDocumentShape,
) -> TerraneDocumentDecodeOutcome<T> {
    let path = TerraneDocumentPath::Root("$");
    let decoded = match parsed {
        Ok(mut input) => {
            T::terrane_decode_document(
                &mut input,
                &path,
                allow_unknown,
                source,
                source,
                shape,
            )
        }
        Err(error) => {
            Err(
                vec![
                    __terrane_document_diagnostic(&path, expected, "invalid", "parse",
                    error.message, source, source)
                ],
            )
        }
    };
    match decoded {
        Ok(value) => {
            TerraneDocumentDecodeOutcome {
                value,
                diagnostics: terrane_collection_support::List::new(Vec::new()),
            }
        }
        Err(diagnostics) => {
            TerraneDocumentDecodeOutcome {
                value: fallback(),
                diagnostics: terrane_collection_support::List::new(diagnostics),
            }
        }
    }
}
fn __terrane_document_kind(input: &terrane_document_support::Document) -> &'static str {
    use terrane_document_support::Document;
    match input {
        Document::None => "none",
        Document::Bool(_) => "bool",
        Document::Integer(_) => "integer",
        Document::Decimal(_) => "decimal",
        Document::String(_) => "string",
        Document::List(_) => "list",
        Document::Map(_) => "map",
    }
}
fn __terrane_document_child_path<'a>(
    path: &'a TerraneDocumentPath<'a>,
    key: &'a str,
) -> TerraneDocumentPath<'a> {
    __terrane_document_entry_path(path, key, true)
}
fn __terrane_document_entry_path<'a>(
    path: &'a TerraneDocumentPath<'a>,
    key: &'a str,
    class_field: bool,
) -> TerraneDocumentPath<'a> {
    if class_field {
        TerraneDocumentPath::Field(path, key)
    } else {
        TerraneDocumentPath::MapKey(path, key)
    }
}
fn __terrane_document_type_error<T>(
    input: &terrane_document_support::Document,
    path: &TerraneDocumentPath<'_>,
    expected: &str,
    source: &str,
    field_source: &str,
) -> Result<T, Vec<TerraneDocumentDiagnostic>> {
    Err(
        vec![
            __terrane_document_diagnostic(path, expected, __terrane_document_kind(input),
            "type-mismatch", format!("expected {expected}"), source, field_source,)
        ],
    )
}
impl TerraneDocumentDecode for String {
    fn terrane_decode_document(
        input: &mut terrane_document_support::Document,
        path: &TerraneDocumentPath<'_>,
        _: bool,
        source: &str,
        field_source: &str,
        _shape: &TerraneDocumentShape,
    ) -> Result<Self, Vec<TerraneDocumentDiagnostic>> {
        if let terrane_document_support::Document::String(value) = input {
            Ok(std::mem::take(value))
        } else {
            __terrane_document_type_error(input, path, "string", source, field_source)
        }
    }
}
impl TerraneDocumentDecode for () {
    fn terrane_decode_document(
        input: &mut terrane_document_support::Document,
        path: &TerraneDocumentPath<'_>,
        _: bool,
        source: &str,
        field_source: &str,
        _shape: &TerraneDocumentShape,
    ) -> Result<Self, Vec<TerraneDocumentDiagnostic>> {
        if matches!(input, terrane_document_support::Document::None) {
            Ok(())
        } else {
            __terrane_document_type_error(input, path, "none", source, field_source)
        }
    }
}
impl TerraneDocumentDecode for bool {
    fn terrane_decode_document(
        input: &mut terrane_document_support::Document,
        path: &TerraneDocumentPath<'_>,
        _: bool,
        source: &str,
        field_source: &str,
        _shape: &TerraneDocumentShape,
    ) -> Result<Self, Vec<TerraneDocumentDiagnostic>> {
        if let terrane_document_support::Document::Bool(value) = input {
            Ok(*value)
        } else {
            __terrane_document_type_error(input, path, "bool", source, field_source)
        }
    }
}
macro_rules! __terrane_document_float {
    ($type:ty) => {
        impl TerraneDocumentDecode for $type { fn terrane_decode_document(input : & mut
        terrane_document_support::Document, path : & TerraneDocumentPath <'_ >, _ : bool,
        source : & str, field_source : & str, _shape : & TerraneDocumentShape,) -> Result
        < Self, Vec < TerraneDocumentDiagnostic >> { use
        terrane_document_support::Document; let text = match input {
        Document::Integer(text) | Document::Decimal(text) => text, _ => { return
        __terrane_document_type_error(input, path, stringify!($type), source,
        field_source,); } }; text.parse::<$type > ().ok().filter(| value | value
        .is_finite()).ok_or_else(|| { vec![__terrane_document_diagnostic(path,
        stringify!($type), __terrane_document_kind(input), "numeric-conversion",
        "document number is outside the finite range of the destination float", source,
        field_source,)] }) } }
    };
}
__terrane_document_float!(f32);
__terrane_document_float!(f64);
fn __terrane_document_integer_parts(
    text: &str,
) -> Option<(std::borrow::Cow<'_, str>, u32)> {
    let (coefficient, exponent) = text.split_once('e')?;
    let fraction_length = coefficient
        .split_once('.')
        .map_or(0, |(_, fraction)| fraction.len());
    let zeros = exponent
        .parse::<i64>()
        .ok()?
        .checked_sub(i64::try_from(fraction_length).ok()?)?;
    let coefficient = if fraction_length == 0 {
        std::borrow::Cow::Borrowed(coefficient)
    } else {
        std::borrow::Cow::Owned(coefficient.replace('.', ""))
    };
    let zeros = u32::try_from(zeros).ok()?;
    if coefficient
        .trim_start_matches('-')
        .len()
        .checked_add(usize::try_from(zeros).ok()?)?
        > terrane_document_support::MAXIMUM_NUMBER_DIGITS
    {
        return None;
    }
    Some((coefficient, zeros))
}
impl TerraneDocumentDecode for terrane_int_support::Int {
    fn terrane_decode_document(
        input: &mut terrane_document_support::Document,
        path: &TerraneDocumentPath<'_>,
        _: bool,
        source: &str,
        field_source: &str,
        _shape: &TerraneDocumentShape,
    ) -> Result<Self, Vec<TerraneDocumentDiagnostic>> {
        let terrane_document_support::Document::Integer(text) = input else {
            return __terrane_document_type_error(
                input,
                path,
                "integer",
                source,
                field_source,
            );
        };
        let decoded = text
            .parse::<i128>()
            .ok()
            .map(terrane_int_support::Int::from)
            .or_else(|| {
                let radix = terrane_int_support::Int::from(10_i128);
                if let Some((coefficient, mut zeros)) = __terrane_document_integer_parts(
                    text,
                ) {
                    let mut value = terrane_int_support::parse_radix(
                            &coefficient,
                            &radix,
                        )
                        .ok()?;
                    let mut factor = radix;
                    while zeros != 0 {
                        if zeros & 1 != 0 {
                            value = value * factor.clone();
                        }
                        zeros >>= 1;
                        if zeros != 0 {
                            factor = factor.clone() * factor;
                        }
                    }
                    Some(value)
                } else {
                    terrane_int_support::parse_radix(text, &radix).ok()
                }
            });
        decoded
            .ok_or_else(|| {
                vec![
                    __terrane_document_diagnostic(path, "int", "integer",
                    "numeric-conversion", "integer is outside the supported exact range",
                    source, field_source,)
                ]
            })
    }
}
macro_rules! __terrane_fixed_document_integer {
    ($($type:ty),+ $(,)?) => {
        $(impl TerraneDocumentDecode for $type { fn terrane_decode_document(input : & mut
        terrane_document_support::Document, path : & TerraneDocumentPath <'_ >, _ : bool,
        source : & str, field_source : & str, _shape : & TerraneDocumentShape,) -> Result
        < Self, Vec < TerraneDocumentDiagnostic >> { let
        terrane_document_support::Document::Integer(text) = input else { return
        __terrane_document_type_error(input, path, stringify!($type), source,
        field_source); }; let decoded = text.parse::<$type > ().ok().or_else(|| { let
        (coefficient, zeros) = __terrane_document_integer_parts(text) ?; let value =
        coefficient.parse::<$type > ().ok() ?; let ten : $type = 10; value
        .checked_mul(ten.checked_pow(zeros) ?) }); decoded.ok_or_else(||
        vec![__terrane_document_diagnostic(path, stringify!($type), "integer",
        "numeric-conversion", "integer is outside the destination range", source,
        field_source,)]) } })+
    };
}
__terrane_fixed_document_integer!(i8, i16, i32, i64, i128, u8, u16, u32, u64, u128);
impl<T: TerraneDocumentDecode> TerraneDocumentDecode for Option<T> {
    fn terrane_decode_document(
        input: &mut terrane_document_support::Document,
        path: &TerraneDocumentPath<'_>,
        allow_unknown: bool,
        source: &str,
        field_source: &str,
        shape: &TerraneDocumentShape,
    ) -> Result<Self, Vec<TerraneDocumentDiagnostic>> {
        if matches!(input, terrane_document_support::Document::None) {
            Ok(None)
        } else {
            T::terrane_decode_document(
                    input,
                    path,
                    allow_unknown,
                    source,
                    field_source,
                    shape.inner(),
                )
                .map(Some)
        }
    }
}
impl<T: TerraneDocumentDecode> TerraneDocumentDecode
for terrane_collection_support::List<T> {
    fn terrane_decode_document(
        input: &mut terrane_document_support::Document,
        path: &TerraneDocumentPath<'_>,
        allow_unknown: bool,
        source: &str,
        field_source: &str,
        shape: &TerraneDocumentShape,
    ) -> Result<Self, Vec<TerraneDocumentDiagnostic>> {
        let terrane_document_support::Document::List(items) = input else {
            return __terrane_document_type_error(
                input,
                path,
                "list",
                source,
                field_source,
            );
        };
        let mut values = Vec::with_capacity(items.len());
        let mut diagnostics = Vec::new();
        for (index, item) in items.iter_mut().enumerate() {
            let item_path = TerraneDocumentPath::Index(path, index);
            match T::terrane_decode_document(
                item,
                &item_path,
                allow_unknown,
                source,
                field_source,
                shape.inner(),
            ) {
                Ok(value) => values.push(value),
                Err(mut errors) => diagnostics.append(&mut errors),
            }
        }
        if diagnostics.is_empty() {
            Ok(terrane_collection_support::List::new(values))
        } else {
            Err(diagnostics)
        }
    }
}
impl<T: Clone + TerraneDocumentDecode> TerraneDocumentDecode
for terrane_collection_support::Tuple<T> {
    fn terrane_decode_document(
        input: &mut terrane_document_support::Document,
        path: &TerraneDocumentPath<'_>,
        allow_unknown: bool,
        source: &str,
        field_source: &str,
        shape: &TerraneDocumentShape,
    ) -> Result<Self, Vec<TerraneDocumentDiagnostic>> {
        if let Some(length) = shape.tuple_length
            && matches!(
                & input, terrane_document_support::Document::List(items) if items.len()
                != length
            )
        {
            return Err(
                vec![
                    __terrane_document_diagnostic(path, "tuple", "list", "tuple-length",
                    format!("expected exactly {length} tuple items"), source,
                    field_source,)
                ],
            );
        }
        let values = terrane_collection_support::List::<
            T,
        >::terrane_decode_document(
            input,
            path,
            allow_unknown,
            source,
            field_source,
            shape,
        )?;
        Ok(terrane_collection_support::Tuple::new(values.into_vec()))
    }
}
macro_rules! __terrane_document_decode_map {
    ($map:ident) => {
        impl < T : Clone + TerraneDocumentDecode > TerraneDocumentDecode for
        terrane_collection_support::$map < String, T > { fn terrane_decode_document(input
        : & mut terrane_document_support::Document, path : & TerraneDocumentPath <'_ >,
        allow_unknown : bool, source : & str, field_source : & str, shape : &
        TerraneDocumentShape,) -> Result < Self, Vec < TerraneDocumentDiagnostic >> { let
        terrane_document_support::Document::Map(items) = input else { return
        __terrane_document_type_error(input, path, "map", source, field_source); }; let
        mut entries = Vec::with_capacity(items.len()); let mut diagnostics = Vec::new();
        for (key, mut item) in std::mem::take(items) { let item_path =
        __terrane_document_entry_path(path, & key, false); match
        T::terrane_decode_document(& mut item, & item_path, allow_unknown, source,
        field_source, shape.inner(),) { Ok(value) => entries
        .push(terrane_collection_support::Entry::new(key, value)), Err(mut errors) =>
        diagnostics.append(& mut errors), } } if diagnostics.is_empty() {
        Ok(terrane_collection_support::$map ::new(entries)) } else { Err(diagnostics) } }
        }
    };
}
__terrane_document_decode_map!(Map);
__terrane_document_decode_map!(UnorderedMap);
fn __terrane_encode_document<T: TerraneDocumentEncode>(
    value: &T,
    max_depth: usize,
    max_bytes: usize,
    source: &str,
    expected: &str,
) -> TerraneDocumentDecodeOutcome<String> {
    let encoded = (|| {
        let mut writer = terrane_document_support::JsonWriter::new(
            max_depth,
            max_bytes,
        )?;
        value.terrane_encode_document(&mut writer)?;
        writer.finish()
    })();
    match encoded {
        Ok(value) => {
            TerraneDocumentDecodeOutcome {
                value,
                diagnostics: terrane_collection_support::List::new(Vec::new()),
            }
        }
        Err(error) => {
            TerraneDocumentDecodeOutcome {
                value: String::new(),
                diagnostics: terrane_collection_support::List::new(
                    vec![
                        __terrane_document_diagnostic(&"$", expected, "encoding",
                        "writer", error.to_string(), source, source),
                    ],
                ),
            }
        }
    }
}
trait TerraneDocumentEncode {
    fn terrane_encode_document(
        &self,
        writer: &mut terrane_document_support::JsonWriter,
    ) -> Result<(), terrane_document_support::DocumentError>;
}
impl<T: TerraneDocumentEncode + ?Sized> TerraneDocumentEncode for &T {
    fn terrane_encode_document(
        &self,
        writer: &mut terrane_document_support::JsonWriter,
    ) -> Result<(), terrane_document_support::DocumentError> {
        T::terrane_encode_document(*self, writer)
    }
}
impl TerraneDocumentEncode for String {
    fn terrane_encode_document(
        &self,
        writer: &mut terrane_document_support::JsonWriter,
    ) -> Result<(), terrane_document_support::DocumentError> {
        writer.string(self)
    }
}
impl TerraneDocumentEncode for () {
    fn terrane_encode_document(
        &self,
        writer: &mut terrane_document_support::JsonWriter,
    ) -> Result<(), terrane_document_support::DocumentError> {
        writer.null()
    }
}
impl TerraneDocumentEncode for bool {
    fn terrane_encode_document(
        &self,
        writer: &mut terrane_document_support::JsonWriter,
    ) -> Result<(), terrane_document_support::DocumentError> {
        writer.bool(*self)
    }
}
macro_rules! __terrane_document_encode_integer {
    ($($type:ty),+ $(,)?) => {
        $(impl TerraneDocumentEncode for $type { fn terrane_encode_document(& self,
        writer : & mut terrane_document_support::JsonWriter,) -> Result < (),
        terrane_document_support::DocumentError > { writer.integer(& self.to_string()) }
        })+
    };
}
__terrane_document_encode_integer!(
    i8, i16, i32, i64, i128, u8, u16, u32, u64, u128, terrane_int_support::Int
);
macro_rules! __terrane_document_encode_float {
    ($($type:ty),+ $(,)?) => {
        $(impl TerraneDocumentEncode for $type { fn terrane_encode_document(& self,
        writer : & mut terrane_document_support::JsonWriter,) -> Result < (),
        terrane_document_support::DocumentError > { if ! self.is_finite() { return
        Err(terrane_document_support::DocumentError("non-finite floating-point value cannot be encoded as JSON"
        .into(),)); } let text = if self.abs() >= 1.0e16 || (* self != 0.0 && self.abs()
        < 1.0e-6) { format!("{self:e}") } else { self.to_string() }; writer.decimal(&
        text) } })+
    };
}
__terrane_document_encode_float!(f32, f64);
impl<T: TerraneDocumentEncode> TerraneDocumentEncode for Option<T> {
    fn terrane_encode_document(
        &self,
        writer: &mut terrane_document_support::JsonWriter,
    ) -> Result<(), terrane_document_support::DocumentError> {
        match self {
            Some(value) => value.terrane_encode_document(writer),
            None => writer.null(),
        }
    }
}
impl<T: TerraneDocumentEncode> TerraneDocumentEncode
for terrane_collection_support::List<T> {
    fn terrane_encode_document(
        &self,
        writer: &mut terrane_document_support::JsonWriter,
    ) -> Result<(), terrane_document_support::DocumentError> {
        writer.begin_array()?;
        for value in self.as_slice() {
            value.terrane_encode_document(writer)?;
        }
        writer.end_array()
    }
}
impl<T: TerraneDocumentEncode> TerraneDocumentEncode
for terrane_collection_support::Tuple<T> {
    fn terrane_encode_document(
        &self,
        writer: &mut terrane_document_support::JsonWriter,
    ) -> Result<(), terrane_document_support::DocumentError> {
        writer.begin_array()?;
        let mut index = 0;
        while let Some(value) = self.get(index) {
            value.terrane_encode_document(writer)?;
            index += 1;
        }
        writer.end_array()
    }
}
macro_rules! __terrane_document_encode_map {
    ($map:ident) => {
        impl < T : TerraneDocumentEncode > TerraneDocumentEncode for
        terrane_collection_support::$map < String, T > { fn terrane_encode_document(&
        self, writer : & mut terrane_document_support::JsonWriter) -> Result < (),
        terrane_document_support::DocumentError > { writer.begin_object() ?; for (key,
        value) in self.as_entries() { writer.key(key) ?; value
        .terrane_encode_document(writer) ?; } writer.end_object() } }
    };
}
__terrane_document_encode_map!(Map);
__terrane_document_encode_map!(UnorderedMap);
pub type TerranePlatformCapability = terrane_platform_support::Capability;
pub type TerranePlatformResult = terrane_platform_support::ResultValue;
pub fn terrane_platform_i128(
    value: &terrane_int_support::Int,
    label: &str,
) -> Result<i128, TerranePlatformResult> {
    terrane_int_support::coerce::<i128>(value)
        .map_err(|_| {
            TerranePlatformResult::error(
                format!("{label} is outside the signed 128-bit platform range"),
            )
        })
}
pub fn terrane_platform_timeout_nanos(value: terrane_int_support::Int) -> i128 {
    if value < terrane_int_support::Int::from(0_i128) {
        return -1;
    }
    i128::from(terrane_int_support::coerce::<u64>(&value).unwrap_or(u64::MAX))
}
macro_rules! terrane_platform_i128 {
    ($value:expr, $label:literal) => {
        match terrane_platform_i128(&$value, $label) { Ok(value) => value, Err(error) =>
        return error, }
    };
}
#[allow(dead_code)]
fn terrane_platform_cancellation_token() -> TerranePlatformCapability {
    terrane_platform_support::cancellation_token()
}
#[allow(dead_code)]
fn terrane_platform_no_resource() -> TerranePlatformCapability {
    TerranePlatformCapability::default()
}
#[allow(dead_code)]
fn terrane_platform_failed_result() -> TerranePlatformResult {
    TerranePlatformResult::error("uninitialized platform value")
}
#[allow(dead_code)]
fn terrane_platform_cancel(token: &TerranePlatformCapability) -> TerranePlatformResult {
    terrane_platform_support::cancel(token)
}
#[allow(dead_code)]
fn terrane_platform_result_failed(result: &TerranePlatformResult) -> bool {
    result.failed
}
#[allow(dead_code)]
fn terrane_platform_result_resource_limit(result: &TerranePlatformResult) -> bool {
    result.resource_limit
}
#[allow(dead_code)]
fn terrane_platform_result_truncated(result: &TerranePlatformResult) -> bool {
    result.truncated
}
#[allow(dead_code)]
fn terrane_platform_result_deadline_exceeded(result: &TerranePlatformResult) -> bool {
    result.deadline_exceeded
}
#[allow(dead_code)]
fn terrane_platform_result_message(result: &TerranePlatformResult) -> String {
    result.message.clone()
}
#[allow(dead_code)]
fn terrane_platform_result_text(result: &TerranePlatformResult) -> String {
    result.text.clone()
}
#[allow(dead_code)]
fn terrane_platform_result_detail(result: &TerranePlatformResult) -> String {
    result.detail.clone()
}
#[allow(dead_code)]
fn terrane_platform_result_bytes(result: &TerranePlatformResult) -> Vec<u8> {
    result.data.clone()
}
#[allow(dead_code)]
fn terrane_platform_result_int(
    result: &TerranePlatformResult,
) -> terrane_int_support::Int {
    terrane_int_support::Int::from(result.number)
}
#[allow(dead_code)]
fn terrane_platform_result_bool(result: &TerranePlatformResult) -> bool {
    result.flag
}
#[allow(dead_code)]
fn terrane_platform_result_entries(result: &TerranePlatformResult) -> Vec<String> {
    result.entries.clone()
}
#[allow(dead_code)]
fn terrane_platform_result_capability(
    result: &TerranePlatformResult,
) -> TerranePlatformCapability {
    result.capability.clone().unwrap_or_default()
}
pub fn terrane_platform_secure_random() -> TerranePlatformCapability {
    terrane_platform_support::secure_random()
}
pub fn terrane_platform_pseudo_random(
    algorithm: String,
    seed: Vec<u8>,
) -> TerranePlatformCapability {
    terrane_platform_support::pseudo_random(&algorithm, &seed)
}
pub fn terrane_platform_secret_buffer(data: Vec<u8>) -> TerranePlatformCapability {
    terrane_platform_support::secret_buffer(data)
}
pub fn terrane_platform_destroy_secret(
    secret: &TerranePlatformCapability,
) -> TerranePlatformResult {
    terrane_platform_support::destroy_secret(secret)
}
pub fn terrane_platform_random_bytes(
    source: &TerranePlatformCapability,
    count: terrane_int_support::Int,
) -> TerranePlatformResult {
    terrane_platform_support::random_bytes(
        source,
        terrane_platform_i128!(count, "random byte count"),
    )
}
pub fn terrane_platform_random_bounded(
    source: &TerranePlatformCapability,
    upper: terrane_int_support::Int,
) -> TerranePlatformResult {
    terrane_platform_support::random_bounded(
        source,
        terrane_platform_i128!(upper, "random upper bound"),
    )
}
pub fn terrane_platform_random_split(
    source: &TerranePlatformCapability,
) -> TerranePlatformResult {
    terrane_platform_support::random_split(source)
}
pub fn terrane_platform_digest(
    algorithm: &String,
    data: Vec<u8>,
) -> TerranePlatformResult {
    terrane_platform_support::digest(algorithm, &data)
}
pub fn terrane_platform_hmac(
    algorithm: &String,
    key: &TerranePlatformCapability,
    data: Vec<u8>,
) -> TerranePlatformResult {
    terrane_platform_support::hmac(algorithm, key, &data)
}
pub fn terrane_platform_constant_time_equal(left: Vec<u8>, right: Vec<u8>) -> bool {
    terrane_platform_support::constant_time_equal(&left, &right)
}
pub fn terrane_platform_hex_encode(data: Vec<u8>) -> String {
    terrane_platform_support::hex_encode(&data)
}
pub fn terrane_platform_hex_decode(text: String) -> TerranePlatformResult {
    terrane_platform_support::hex_decode(&text)
}
pub fn terrane_platform_base64_encode(
    data: Vec<u8>,
    url_safe: bool,
    padded: bool,
) -> String {
    terrane_platform_support::base64_encode(&data, url_safe, padded)
}
pub fn terrane_platform_base64_decode(
    text: String,
    url_safe: bool,
    padded: bool,
) -> TerranePlatformResult {
    terrane_platform_support::base64_decode(&text, url_safe, padded)
}
fn terrane_platform_time_wall() -> TerranePlatformResult {
    terrane_platform_support::wall_time()
}
fn terrane_platform_time_wall_seconds(
    result: &TerranePlatformResult,
) -> terrane_int_support::Int {
    terrane_int_support::Int::from(result.number)
}
fn terrane_platform_time_wall_nanoseconds(
    result: &TerranePlatformResult,
) -> terrane_int_support::Int {
    terrane_int_support::Int::from(result.secondary_number)
}
fn terrane_platform_time_domain() -> terrane_int_support::Int {
    terrane_time_domain()
}
fn terrane_platform_time_monotonic() -> terrane_int_support::Int {
    terrane_time_monotonic()
}
async fn terrane_platform_time_sleep_until(target: terrane_int_support::Int) {
    terrane_time_sleep_until(target).await;
}
trait TerraneTimeDivisor {
    fn into_time_int(self) -> terrane_int_support::Int;
}
impl TerraneTimeDivisor for i32 {
    fn into_time_int(self) -> terrane_int_support::Int {
        terrane_int_support::Int::from(i64::from(self))
    }
}
impl TerraneTimeDivisor for terrane_int_support::Int {
    fn into_time_int(self) -> terrane_int_support::Int {
        self
    }
}
fn terrane_platform_time_div(
    value: &terrane_int_support::Int,
    divisor: impl TerraneTimeDivisor,
) -> terrane_int_support::Int {
    value
        .euclidean_div(&divisor.into_time_int())
        .expect("bundled time arithmetic divisors must be nonzero")
}
fn terrane_platform_time_mod(
    value: &terrane_int_support::Int,
    divisor: impl TerraneTimeDivisor,
) -> terrane_int_support::Int {
    value
        .modulo(&divisor.into_time_int())
        .expect("bundled time arithmetic divisors must be nonzero")
}
#[allow(dead_code)]
#[derive(Clone, Copy)]
struct TerraneFieldMetadata {
    name: &'static str,
    external_name: &'static str,
    defaulted: bool,
    optional: bool,
    secret: bool,
}
#[allow(dead_code)]
#[derive(Clone, Copy)]
struct TerraneDescriptor {
    identity: &'static str,
    name: &'static str,
    kind: &'static str,
    inherently_identity_bearing: bool,
    fields: &'static [TerraneFieldMetadata],
}
trait TerraneOwnedMutableInputsRBody<A0, Output>: Send {
    fn call(&mut self, arguments: (&A0,)) -> Output;
    fn clone_box(
        &self,
    ) -> std::boxed::Box<dyn TerraneOwnedMutableInputsRBody<A0, Output>>;
}
impl<A0, Output, Function> TerraneOwnedMutableInputsRBody<A0, Output> for Function
where
    Function: FnMut((&A0,)) -> Output + Clone + Send + 'static,
{
    fn call(&mut self, arguments: (&A0,)) -> Output {
        self(arguments)
    }
    fn clone_box(
        &self,
    ) -> std::boxed::Box<dyn TerraneOwnedMutableInputsRBody<A0, Output>> {
        std::boxed::Box::new(self.clone())
    }
}
pub struct TerraneOwnedMutableInputsR<A0, Output> {
    body: std::sync::Mutex<
        std::boxed::Box<dyn TerraneOwnedMutableInputsRBody<A0, Output>>,
    >,
}
impl<A0, Output> TerraneOwnedMutableInputsR<A0, Output> {
    pub fn new<Function>(function: Function) -> Self
    where
        Function: FnMut((&A0,)) -> Output + Clone + Send + 'static,
    {
        Self {
            body: std::sync::Mutex::new(std::boxed::Box::new(function)),
        }
    }
    pub fn call(&self, arguments: (&A0,)) -> Output {
        self.body.lock().expect("mutable callable lock poisoned").call(arguments)
    }
}
impl<A0, Output> Clone for TerraneOwnedMutableInputsR<A0, Output> {
    fn clone(&self) -> Self {
        let body = self.body.lock().expect("mutable callable lock poisoned").clone_box();
        Self {
            body: std::sync::Mutex::new(body),
        }
    }
}
pub struct TerraneBorrowedMutableInputsR<'env, A0, Output> {
    body: Box<dyn FnMut((&A0,)) -> Output + 'env>,
}
impl<'env, A0, Output> TerraneBorrowedMutableInputsR<'env, A0, Output> {
    fn new<Function>(function: Function) -> Self
    where
        Function: FnMut((&A0,)) -> Output + 'env,
    {
        Self { body: Box::new(function) }
    }
    fn call(&mut self, arguments: (&A0,)) -> Output {
        (self.body)(arguments)
    }
}
struct TerraneAsyncInvocationGate {
    invocation: std::sync::Arc<tokio::sync::Mutex<()>>,
}
impl TerraneAsyncInvocationGate {
    fn new() -> Self {
        Self {
            invocation: std::sync::Arc::new(tokio::sync::Mutex::new(())),
        }
    }
    fn share(&self) -> Self {
        Self {
            invocation: self.invocation.clone(),
        }
    }
    async fn enter(&self) -> tokio::sync::OwnedMutexGuard<()> {
        self.invocation.clone().lock_owned().await
    }
}
impl Clone for TerraneAsyncInvocationGate {
    fn clone(&self) -> Self {
        Self::new()
    }
}
pub struct TerraneAsyncMutableState<Value> {
    value: std::sync::Arc<std::sync::Mutex<Value>>,
}
impl<Value> TerraneAsyncMutableState<Value> {
    fn new(value: Value) -> Self {
        Self {
            value: std::sync::Arc::new(std::sync::Mutex::new(value)),
        }
    }
    fn share(&self) -> Self {
        Self { value: self.value.clone() }
    }
    fn lock(&self) -> std::sync::MutexGuard<'_, Value> {
        self.value.lock().expect("mutable async callable state lock poisoned")
    }
}
impl<Value: Clone> TerraneAsyncMutableState<Value> {
    fn snapshot(&self) -> Value {
        self.lock().clone()
    }
}
impl<Value: Clone> Clone for TerraneAsyncMutableState<Value> {
    fn clone(&self) -> Self {
        Self::new(self.snapshot())
    }
}
trait TerraneMutableCallableBody<Arguments, Output>: Send {
    fn call(&mut self, arguments: Arguments) -> Output;
    fn clone_box(
        &self,
    ) -> std::boxed::Box<dyn TerraneMutableCallableBody<Arguments, Output>>;
}
impl<Arguments, Output, Function> TerraneMutableCallableBody<Arguments, Output>
for Function
where
    Function: FnMut(Arguments) -> Output + Clone + Send + 'static,
{
    fn call(&mut self, arguments: Arguments) -> Output {
        self(arguments)
    }
    fn clone_box(
        &self,
    ) -> std::boxed::Box<dyn TerraneMutableCallableBody<Arguments, Output>> {
        std::boxed::Box::new(self.clone())
    }
}
pub struct TerraneMutableCallable<Arguments, Output> {
    body: std::sync::Mutex<
        std::boxed::Box<dyn TerraneMutableCallableBody<Arguments, Output>>,
    >,
}
impl<Arguments, Output> TerraneMutableCallable<Arguments, Output> {
    pub fn new<Function>(function: Function) -> Self
    where
        Function: FnMut(Arguments) -> Output + Clone + Send + 'static,
    {
        Self {
            body: std::sync::Mutex::new(std::boxed::Box::new(function)),
        }
    }
    pub fn call(&self, arguments: Arguments) -> Output {
        self.body.lock().expect("mutable callable lock poisoned").call(arguments)
    }
}
impl<Arguments, Output> Clone for TerraneMutableCallable<Arguments, Output> {
    fn clone(&self) -> Self {
        let body = self.body.lock().expect("mutable callable lock poisoned").clone_box();
        Self {
            body: std::sync::Mutex::new(body),
        }
    }
}
trait TerraneConsumingCallableBody<Arguments, Output>: Send {
    fn call(self: std::boxed::Box<Self>, arguments: Arguments) -> Output;
}
impl<Arguments, Output, Function> TerraneConsumingCallableBody<Arguments, Output>
for Function
where
    Function: FnOnce(Arguments) -> Output + Send + 'static,
{
    fn call(self: std::boxed::Box<Self>, arguments: Arguments) -> Output {
        self(arguments)
    }
}
pub struct TerraneConsumingCallable<Arguments, Output> {
    body: std::boxed::Box<dyn TerraneConsumingCallableBody<Arguments, Output>>,
}
impl<Arguments, Output> TerraneConsumingCallable<Arguments, Output> {
    pub fn new<Function>(function: Function) -> Self
    where
        Function: FnOnce(Arguments) -> Output + Send + 'static,
    {
        Self {
            body: std::boxed::Box::new(function),
        }
    }
    pub fn call(self, arguments: Arguments) -> Output {
        self.body.call(arguments)
    }
}
pub struct TerraneBorrowedMutableCallable<'a, Arguments, Output> {
    body: std::boxed::Box<dyn FnMut(Arguments) -> Output + 'a>,
}
impl<'a, Arguments, Output> TerraneBorrowedMutableCallable<'a, Arguments, Output> {
    fn new<Function>(function: Function) -> Self
    where
        Function: FnMut(Arguments) -> Output + 'a,
    {
        Self {
            body: std::boxed::Box::new(function),
        }
    }
    fn call(&mut self, arguments: Arguments) -> Output {
        (self.body)(arguments)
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
// Source: core/codecs.trn
// Namespace: core/codecs
#[derive(Clone)]
pub struct DecodeResult {
    pub failed: bool,
    pub message: String,
    pub value: Vec<u8>,
}
impl DecodeResult {
    pub fn terrane_construct(failed: bool, message: String, data: Vec<u8>) -> Self {
        let mut __terrane_constructed_value = Self {
            failed: false,
            message: String::from(""),
            value: Vec::<u8>::from([]),
        };
        __terrane_constructed_value.construct(failed, message, data);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, failed: bool, message: String, data: Vec<u8>) {
        {
            let __terrane_value: bool = failed;
            self.failed = __terrane_value;
        }
        {
            let __terrane_value: String = message;
            self.message = __terrane_value;
        }
        {
            let __terrane_value: Vec<u8> = data;
            self.value = __terrane_value;
        }
    }
}
#[derive(Clone)]
pub struct HexCodec {}
impl HexCodec {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn encode(&self, data: Vec<u8>) -> String {
        return terrane_platform_hex_encode(data);
    }
    pub fn decode(&self, text: String) -> DecodeResult {
        let raw: TerranePlatformResult;
        raw = terrane_platform_hex_decode(text);
        return DecodeResult::terrane_construct(
            terrane_platform_result_failed(&raw),
            terrane_platform_result_message(&raw),
            terrane_platform_result_bytes(&raw),
        );
    }
}
#[derive(Clone)]
pub struct Base64Codec {
    pub url_safe: bool,
}
impl Base64Codec {
    pub fn terrane_construct(url_safe: bool) -> Self {
        let mut __terrane_constructed_value = Self { url_safe: false };
        __terrane_constructed_value.construct(url_safe);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, url_safe: bool) {
        {
            let __terrane_value: bool = url_safe;
            self.url_safe = __terrane_value;
        }
    }
    pub fn encode(&self, data: Vec<u8>, padded: bool) -> String {
        return terrane_platform_base64_encode(data, self.url_safe, padded);
    }
    pub fn decode(&self, text: String, padded: bool) -> DecodeResult {
        let raw: TerranePlatformResult;
        raw = terrane_platform_base64_decode(text, self.url_safe, padded);
        return DecodeResult::terrane_construct(
            terrane_platform_result_failed(&raw),
            terrane_platform_result_message(&raw),
            terrane_platform_result_bytes(&raw),
        );
    }
}
pub fn hex() -> HexCodec {
    return HexCodec::terrane_construct();
}
pub fn base64() -> Base64Codec {
    return Base64Codec::terrane_construct(false);
}
pub fn base64_url() -> Base64Codec {
    return Base64Codec::terrane_construct(true);
}
pub fn bytes_from_octets(octets: terrane_collection_support::List<u8>) -> Vec<u8> {
    return octets.into_vec();
}
pub fn encode_hex(data: Vec<u8>) -> String {
    return terrane_platform_hex_encode(data);
}
pub fn decode_hex(text: String) -> DecodeResult {
    let raw: TerranePlatformResult;
    raw = terrane_platform_hex_decode(text);
    return DecodeResult::terrane_construct(
        terrane_platform_result_failed(&raw),
        terrane_platform_result_message(&raw),
        terrane_platform_result_bytes(&raw),
    );
}
pub fn encode_base64(data: Vec<u8>, url_safe: bool, padded: bool) -> String {
    return terrane_platform_base64_encode(data, url_safe, padded);
}
pub fn decode_base64(text: String, url_safe: bool, padded: bool) -> DecodeResult {
    let raw: TerranePlatformResult;
    raw = terrane_platform_base64_decode(text, url_safe, padded);
    return DecodeResult::terrane_construct(
        terrane_platform_result_failed(&raw),
        terrane_platform_result_message(&raw),
        terrane_platform_result_bytes(&raw),
    );
}
// Source: core/random.trn
// Namespace: core/random
#[derive(Clone)]
pub struct ByteResult {
    pub failed: bool,
    pub message: String,
    pub value: Vec<u8>,
}
impl ByteResult {
    pub fn terrane_construct(failed: bool, message: String, data: Vec<u8>) -> Self {
        let mut __terrane_constructed_value = Self {
            failed: false,
            message: String::from(""),
            value: Vec::<u8>::from([]),
        };
        __terrane_constructed_value.construct(failed, message, data);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, failed: bool, message: String, data: Vec<u8>) {
        {
            let __terrane_value: bool = failed;
            self.failed = __terrane_value;
        }
        {
            let __terrane_value: String = message;
            self.message = __terrane_value;
        }
        {
            let __terrane_value: Vec<u8> = data;
            self.value = __terrane_value;
        }
    }
}
#[derive(Clone)]
pub struct RandomIntResult {
    pub failed: bool,
    pub message: String,
    pub value: terrane_int_support::Int,
}
impl RandomIntResult {
    pub fn terrane_construct(
        failed: bool,
        message: String,
        number: terrane_int_support::Int,
    ) -> Self {
        let mut __terrane_constructed_value = Self {
            failed: false,
            message: String::from(""),
            value: terrane_int_support::Int::from(0_i128),
        };
        __terrane_constructed_value.construct(failed, message, number);
        __terrane_constructed_value
    }
    pub fn construct(
        &mut self,
        failed: bool,
        message: String,
        number: terrane_int_support::Int,
    ) {
        {
            let __terrane_value: bool = failed;
            self.failed = __terrane_value;
        }
        {
            let __terrane_value: String = message;
            self.message = __terrane_value;
        }
        {
            let __terrane_value: terrane_int_support::Int = number.clone();
            self.value = __terrane_value;
        }
    }
}
#[derive(Clone)]
pub struct SecretOperationResult {
    pub failed: bool,
    pub message: String,
}
impl SecretOperationResult {
    pub fn terrane_construct(failed: bool, message: String) -> Self {
        let mut __terrane_constructed_value = Self {
            failed: false,
            message: String::from(""),
        };
        __terrane_constructed_value.construct(failed, message);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, failed: bool, message: String) {
        {
            let __terrane_value: bool = failed;
            self.failed = __terrane_value;
        }
        {
            let __terrane_value: String = message;
            self.message = __terrane_value;
        }
    }
}
#[derive(Clone)]
pub struct SecretBuffer {
    pub handle: TerranePlatformCapability,
}
impl SecretBuffer {
    pub fn terrane_construct(data: Vec<u8>) -> Self {
        let mut __terrane_constructed_value = Self {
            handle: terrane_platform_secret_buffer(Vec::<u8>::from([])),
        };
        __terrane_constructed_value.construct(data);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, data: Vec<u8>) {
        {
            let __terrane_value: TerranePlatformCapability = terrane_platform_secret_buffer(
                data,
            );
            self.handle = __terrane_value;
        }
    }
}
pub fn destroy_secret(secret: SecretBuffer) -> SecretOperationResult {
    let raw: TerranePlatformResult;
    raw = terrane_platform_destroy_secret(&secret.handle);
    return SecretOperationResult::terrane_construct(
        terrane_platform_result_failed(&raw),
        terrane_platform_result_message(&raw),
    );
}
#[derive(Clone)]
pub struct DigestValue {
    pub algorithm: String,
    pub value: Vec<u8>,
}
impl DigestValue {
    pub fn terrane_construct(algorithm: String, data: Vec<u8>) -> Self {
        let mut __terrane_constructed_value = Self {
            algorithm: String::from(""),
            value: Vec::<u8>::from([]),
        };
        __terrane_constructed_value.construct(algorithm, data);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, algorithm: String, data: Vec<u8>) {
        {
            let __terrane_value: String = algorithm;
            self.algorithm = __terrane_value;
        }
        {
            let __terrane_value: Vec<u8> = data;
            self.value = __terrane_value;
        }
    }
    pub fn constant_time_equals(&self, other: DigestValue) -> bool {
        let left: Vec<u8>;
        if self.algorithm.as_str() != other.algorithm.as_str() {
            return false;
        }
        left = self.value.clone();
        return terrane_platform_constant_time_equal(left, other.value);
    }
}
#[derive(Clone)]
pub struct DigestResult {
    pub failed: bool,
    pub message: String,
    pub value: DigestValue,
}
impl DigestResult {
    pub fn terrane_construct(
        failed: bool,
        message: String,
        digest: DigestValue,
    ) -> Self {
        let mut __terrane_constructed_value = Self {
            failed: false,
            message: String::from(""),
            value: DigestValue::terrane_construct(String::from(""), Vec::<u8>::from([])),
        };
        __terrane_constructed_value.construct(failed, message, digest);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, failed: bool, message: String, digest: DigestValue) {
        {
            let __terrane_value: bool = failed;
            self.failed = __terrane_value;
        }
        {
            let __terrane_value: String = message;
            self.message = __terrane_value;
        }
        {
            let __terrane_value: DigestValue = digest;
            self.value = __terrane_value;
        }
    }
}
#[derive(Clone)]
pub struct SignatureValue {
    pub algorithm: String,
    pub value: Vec<u8>,
}
impl SignatureValue {
    pub fn terrane_construct(algorithm: String, data: Vec<u8>) -> Self {
        let mut __terrane_constructed_value = Self {
            algorithm: String::from(""),
            value: Vec::<u8>::from([]),
        };
        __terrane_constructed_value.construct(algorithm, data);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, algorithm: String, data: Vec<u8>) {
        {
            let __terrane_value: String = algorithm;
            self.algorithm = __terrane_value;
        }
        {
            let __terrane_value: Vec<u8> = data;
            self.value = __terrane_value;
        }
    }
    pub fn constant_time_equals(&self, other: SignatureValue) -> bool {
        let left: Vec<u8>;
        if self.algorithm.as_str() != other.algorithm.as_str() {
            return false;
        }
        left = self.value.clone();
        return terrane_platform_constant_time_equal(left, other.value);
    }
}
#[derive(Clone)]
pub struct SignatureResult {
    pub failed: bool,
    pub message: String,
    pub value: SignatureValue,
}
impl SignatureResult {
    pub fn terrane_construct(
        failed: bool,
        message: String,
        signature: SignatureValue,
    ) -> Self {
        let mut __terrane_constructed_value = Self {
            failed: false,
            message: String::from(""),
            value: SignatureValue::terrane_construct(
                String::from(""),
                Vec::<u8>::from([]),
            ),
        };
        __terrane_constructed_value.construct(failed, message, signature);
        __terrane_constructed_value
    }
    pub fn construct(
        &mut self,
        failed: bool,
        message: String,
        signature: SignatureValue,
    ) {
        {
            let __terrane_value: bool = failed;
            self.failed = __terrane_value;
        }
        {
            let __terrane_value: String = message;
            self.message = __terrane_value;
        }
        {
            let __terrane_value: SignatureValue = signature;
            self.value = __terrane_value;
        }
    }
}
#[derive(Clone)]
pub struct SecureRandom {
    pub handle: TerranePlatformCapability,
}
impl SecureRandom {
    pub fn terrane_construct() -> Self {
        let mut __terrane_constructed_value = Self {
            handle: terrane_platform_secure_random(),
        };
        __terrane_constructed_value.construct();
        __terrane_constructed_value
    }
    pub fn construct(&mut self) {
        {
            let __terrane_value: TerranePlatformCapability = terrane_platform_secure_random();
            self.handle = __terrane_value;
        }
    }
    pub fn generate_bytes(&self, count: terrane_int_support::Int) -> ByteResult {
        let raw: TerranePlatformResult;
        raw = terrane_platform_random_bytes(&self.handle, count);
        return ByteResult::terrane_construct(
            terrane_platform_result_failed(&raw),
            terrane_platform_result_message(&raw),
            terrane_platform_result_bytes(&raw),
        );
    }
    pub fn bounded_int(
        &self,
        upper_exclusive: terrane_int_support::Int,
    ) -> RandomIntResult {
        let raw: TerranePlatformResult;
        raw = terrane_platform_random_bounded(&self.handle, upper_exclusive);
        return RandomIntResult::terrane_construct(
            terrane_platform_result_failed(&raw),
            terrane_platform_result_message(&raw),
            terrane_platform_result_int(&raw),
        );
    }
}
#[derive(Clone)]
pub struct PseudoRandomAlgorithm {
    pub name: String,
}
impl PseudoRandomAlgorithm {
    pub fn terrane_construct(name: String) -> Self {
        let mut __terrane_constructed_value = Self { name: String::from("") };
        __terrane_constructed_value.construct(name);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, name: String) {
        {
            let __terrane_value: String = name;
            self.name = __terrane_value;
        }
    }
}
pub fn chacha20() -> PseudoRandomAlgorithm {
    return PseudoRandomAlgorithm::terrane_construct(String::from("chacha20"));
}
#[derive(Clone)]
pub struct PseudoRandom {
    pub handle: TerranePlatformCapability,
}
impl PseudoRandom {
    pub fn terrane_construct(algorithm: PseudoRandomAlgorithm, seed: Vec<u8>) -> Self {
        let mut __terrane_constructed_value = Self {
            handle: terrane_platform_pseudo_random(
                String::from("chacha20"),
                Vec::<u8>::from([]),
            ),
        };
        __terrane_constructed_value.construct(algorithm, seed);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, algorithm: PseudoRandomAlgorithm, seed: Vec<u8>) {
        {
            let __terrane_value: TerranePlatformCapability = terrane_platform_pseudo_random(
                algorithm.name,
                seed,
            );
            self.handle = __terrane_value;
        }
    }
    pub fn generate_bytes(&self, count: terrane_int_support::Int) -> ByteResult {
        let raw: TerranePlatformResult;
        raw = terrane_platform_random_bytes(&self.handle, count);
        return ByteResult::terrane_construct(
            terrane_platform_result_failed(&raw),
            terrane_platform_result_message(&raw),
            terrane_platform_result_bytes(&raw),
        );
    }
    pub fn bounded_int(
        &self,
        upper_exclusive: terrane_int_support::Int,
    ) -> RandomIntResult {
        let raw: TerranePlatformResult;
        raw = terrane_platform_random_bounded(&self.handle, upper_exclusive);
        return RandomIntResult::terrane_construct(
            terrane_platform_result_failed(&raw),
            terrane_platform_result_message(&raw),
            terrane_platform_result_int(&raw),
        );
    }
    pub fn split(self) -> PseudoRandom {
        let raw: TerranePlatformResult;
        let mut child: PseudoRandom;
        raw = terrane_platform_random_split(&self.handle);
        child = PseudoRandom::terrane_construct(chacha20(), Vec::<u8>::from([]));
        {
            let __terrane_value: TerranePlatformCapability = terrane_platform_result_capability(
                &raw,
            );
            child.handle = __terrane_value;
        }
        return child;
    }
}
pub fn split_pseudo(source: PseudoRandom) -> PseudoRandom {
    let raw: TerranePlatformResult;
    let mut child: PseudoRandom;
    raw = terrane_platform_random_split(&source.handle);
    child = PseudoRandom::terrane_construct(chacha20(), Vec::<u8>::from([]));
    {
        let __terrane_value: TerranePlatformCapability = terrane_platform_result_capability(
            &raw,
        );
        child.handle = __terrane_value;
    }
    return child;
}
pub fn secure_bytes(
    source: SecureRandom,
    count: terrane_int_support::Int,
) -> ByteResult {
    let raw: TerranePlatformResult;
    raw = terrane_platform_random_bytes(&source.handle, count);
    return ByteResult::terrane_construct(
        terrane_platform_result_failed(&raw),
        terrane_platform_result_message(&raw),
        terrane_platform_result_bytes(&raw),
    );
}
pub fn pseudo_bytes(
    source: PseudoRandom,
    count: terrane_int_support::Int,
) -> ByteResult {
    let raw: TerranePlatformResult;
    raw = terrane_platform_random_bytes(&source.handle, count);
    return ByteResult::terrane_construct(
        terrane_platform_result_failed(&raw),
        terrane_platform_result_message(&raw),
        terrane_platform_result_bytes(&raw),
    );
}
pub fn secure_bounded_int(
    source: SecureRandom,
    upper_exclusive: terrane_int_support::Int,
) -> RandomIntResult {
    let raw: TerranePlatformResult;
    raw = terrane_platform_random_bounded(&source.handle, upper_exclusive);
    return RandomIntResult::terrane_construct(
        terrane_platform_result_failed(&raw),
        terrane_platform_result_message(&raw),
        terrane_platform_result_int(&raw),
    );
}
pub fn pseudo_bounded_int(
    source: PseudoRandom,
    upper_exclusive: terrane_int_support::Int,
) -> RandomIntResult {
    let raw: TerranePlatformResult;
    raw = terrane_platform_random_bounded(&source.handle, upper_exclusive);
    return RandomIntResult::terrane_construct(
        terrane_platform_result_failed(&raw),
        terrane_platform_result_message(&raw),
        terrane_platform_result_int(&raw),
    );
}
#[derive(Clone)]
pub struct HashAlgorithm {
    pub name: String,
}
impl HashAlgorithm {
    pub fn terrane_construct(name: String) -> Self {
        let mut __terrane_constructed_value = Self { name: String::from("") };
        __terrane_constructed_value.construct(name);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, name: String) {
        {
            let __terrane_value: String = name;
            self.name = __terrane_value;
        }
    }
}
pub fn sha256() -> HashAlgorithm {
    return HashAlgorithm::terrane_construct(String::from("sha-256"));
}
pub fn sha512() -> HashAlgorithm {
    return HashAlgorithm::terrane_construct(String::from("sha-512"));
}
pub fn digest_bytes_terrane_core_random(
    algorithm: HashAlgorithm,
    data: Vec<u8>,
) -> DigestResult {
    let raw: TerranePlatformResult;
    let value: DigestValue;
    raw = terrane_platform_digest(&algorithm.name, data);
    value = DigestValue::terrane_construct(
        algorithm.name.clone(),
        terrane_platform_result_bytes(&raw),
    );
    return DigestResult::terrane_construct(
        terrane_platform_result_failed(&raw),
        terrane_platform_result_message(&raw),
        value,
    );
}
pub fn sign_hmac(
    algorithm: HashAlgorithm,
    key: SecretBuffer,
    data: Vec<u8>,
) -> SignatureResult {
    let raw: TerranePlatformResult;
    let value: SignatureValue;
    raw = terrane_platform_hmac(&algorithm.name, &key.handle, data);
    value = SignatureValue::terrane_construct(
        algorithm.name.clone(),
        terrane_platform_result_bytes(&raw),
    );
    return SignatureResult::terrane_construct(
        terrane_platform_result_failed(&raw),
        terrane_platform_result_message(&raw),
        value,
    );
}
pub fn digest_equals(left: DigestValue, right: DigestValue) -> bool {
    return {
        let __terrane_shared_argument_0 = right;
        left.constant_time_equals(__terrane_shared_argument_0)
    };
}
pub fn signature_equals(left: SignatureValue, right: SignatureValue) -> bool {
    return {
        let __terrane_shared_argument_0 = right;
        left.constant_time_equals(__terrane_shared_argument_0)
    };
}
// Source: core/legacy_digests.trn
// Namespace: core/random/legacy-digests
pub fn sha1() -> HashAlgorithm {
    return HashAlgorithm::terrane_construct(String::from("sha-1"));
}
pub fn md5() -> HashAlgorithm {
    return HashAlgorithm::terrane_construct(String::from("md5"));
}
pub fn digest_bytes_terrane_core_random_legacy_digests(
    algorithm: HashAlgorithm,
    data: Vec<u8>,
) -> DigestResult {
    return digest_bytes_terrane_core_random(algorithm, data);
}
// Source: core/regex.trn
// Namespace: core/regex
#[derive(Clone)]
pub struct RegexError {
    pub message: String,
}
impl RegexError {
    pub fn terrane_construct(detail: String) -> Self {
        let mut __terrane_constructed_value = Self { message: String::from("") };
        __terrane_constructed_value.construct(detail);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, detail: String) {
        {
            let __terrane_value: String = detail;
            self.message = __terrane_value;
        }
    }
    pub fn render(&self) -> String {
        return self.message.clone();
    }
}
#[derive(Clone)]
pub struct RegexMatchError {
    pub message: String,
}
impl RegexMatchError {
    pub fn terrane_construct(detail: String) -> Self {
        let mut __terrane_constructed_value = Self { message: String::from("") };
        __terrane_constructed_value.construct(detail);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, detail: String) {
        {
            let __terrane_value: String = detail;
            self.message = __terrane_value;
        }
    }
    pub fn render(&self) -> String {
        return self.message.clone();
    }
}
#[derive(Clone)]
pub struct RegexCaptures {
    pub value: Option<terrane_regex_support::Captures>,
}
impl RegexCaptures {
    pub fn terrane_construct(value: terrane_regex_support::Captures) -> Self {
        let mut __terrane_constructed_value = Self { value: None };
        __terrane_constructed_value.construct(value);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, value: terrane_regex_support::Captures) {
        {
            let __terrane_value: terrane_regex_support::Captures = value;
            self.value = Some(__terrane_value);
        }
    }
    pub fn group(
        &self,
        index: terrane_int_support::Int,
    ) -> Option<terrane_string_support::TextRange> {
        return terrane_regex_support::capture(
            &*self.value.as_ref().expect("required field initialized"),
            terrane_int_support::coerce::<usize>(&index).ok(),
        );
    }
    pub fn named_group(&self, name: &str) -> Option<terrane_string_support::TextRange> {
        return terrane_regex_support::named_capture(
            &*self.value.as_ref().expect("required field initialized"),
            name,
        );
    }
}
#[derive(Clone)]
pub struct RegexPattern {
    pub value: Option<terrane_regex_support::Pattern>,
}
impl RegexPattern {
    pub fn terrane_construct(value: terrane_regex_support::Pattern) -> Self {
        let mut __terrane_constructed_value = Self { value: None };
        __terrane_constructed_value.construct(value);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, value: terrane_regex_support::Pattern) {
        {
            let __terrane_value: terrane_regex_support::Pattern = value;
            self.value = Some(__terrane_value);
        }
    }
    pub fn matches(&self, text: &str) -> Result<bool, TerraneError> {
        let result: terrane_regex_support::Outcome<bool>;
        result = terrane_regex_support::matches(
            &*self.value.as_ref().expect("required field initialized"),
            text,
        );
        __terrane_traced_err(
            check_match_error(terrane_regex_support::result_error(&result)),
            681 /* terrane-site: core/regex.trn:43:9-43:55 */,
        )?;
        return Ok(terrane_regex_support::result_value(result));
    }
    pub fn __trn_6d61746368(
        &self,
        text: &str,
    ) -> Result<Option<terrane_string_support::TextRange>, TerraneError> {
        let result: terrane_regex_support::Outcome<
            Option<terrane_string_support::TextRange>,
        >;
        result = terrane_regex_support::first_match(
            &*self.value.as_ref().expect("required field initialized"),
            text,
        );
        __terrane_traced_err(
            check_match_error(terrane_regex_support::result_error(&result)),
            682 /* terrane-site: core/regex.trn:48:9-48:55 */,
        )?;
        return Ok(terrane_regex_support::result_value(result));
    }
    pub fn captures(&self, text: &str) -> Result<Option<RegexCaptures>, TerraneError> {
        let result: terrane_regex_support::Outcome<
            Option<terrane_regex_support::Captures>,
        >;
        let found: Option<terrane_regex_support::Captures>;
        result = terrane_regex_support::captures(
            &*self.value.as_ref().expect("required field initialized"),
            text,
        );
        __terrane_traced_err(
            check_match_error(terrane_regex_support::result_error(&result)),
            683 /* terrane-site: core/regex.trn:53:9-53:55 */,
        )?;
        found = terrane_regex_support::result_value(result);
        if (&found).is_some() {
            return Ok(
                Some(
                    RegexCaptures::terrane_construct(
                        match found {
                            Some(value) => value,
                            _ => unreachable!("flow-proven storage refinement"),
                        },
                    ),
                ),
            );
        }
        return Ok(None);
    }
}
pub fn check_match_error(detail: Option<String>) -> Result<(), TerraneError> {
    if (&detail).is_some() {
        return Err({
            let value = RegexMatchError::terrane_construct(
                match detail {
                    Some(value) => value,
                    _ => unreachable!("flow-proven storage refinement"),
                },
            );
            let rendered = value.render();
            let original = &value.message;
            let (message, rendered) = if &rendered == original {
                (rendered, None)
            } else {
                (original.clone(), Some(rendered))
            };
            TerraneError::raised_with_rendered_message(
                TerraneErrorKind::Custom(DescriptorId(1)),
                message,
                rendered,
                684 /* terrane-site: core/regex.trn:61:9-61:49 */,
            )
        });
    }
    Ok(())
}
pub fn compile(
    pattern: &str,
    case_insensitive: bool,
) -> Result<RegexPattern, TerraneError> {
    let result: terrane_regex_support::Outcome<terrane_regex_support::Pattern>;
    let detail: Option<String>;
    result = terrane_regex_support::compile(pattern, case_insensitive);
    detail = terrane_regex_support::result_error(&result);
    if (&detail).is_some() {
        return Err({
            let value = RegexError::terrane_construct(
                detail.expect("semantic optional narrowing"),
            );
            let rendered = value.render();
            let original = &value.message;
            let (message, rendered) = if &rendered == original {
                (rendered, None)
            } else {
                (original.clone(), Some(rendered))
            };
            TerraneError::raised_with_rendered_message(
                TerraneErrorKind::Custom(DescriptorId(0)),
                message,
                rendered,
                685 /* terrane-site: core/regex.trn:67:9-67:48 */,
            )
        });
    }
    return Ok(
        RegexPattern::terrane_construct(terrane_regex_support::result_value(result)),
    );
}
// Source: core/testing.trn
// Namespace: core/testing
pub trait TestValueProtocol: Send + Sync {
    fn clone_box(&self) -> Box<dyn TestValueProtocol>;
    fn separate_box(&self) -> Box<dyn TestValueProtocol>;
    fn render(&self) -> String;
}
impl Clone for Box<dyn TestValueProtocol> {
    fn clone(&self) -> Self {
        TestValueProtocol::clone_box(&**self)
    }
}
pub struct TestValue(Box<dyn TestValueProtocol>);
impl Clone for TestValue {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl TestValue {
    pub fn render(&self) -> String {
        self.0.render()
    }
}
#[derive(Clone)]
pub struct TestFailure {
    pub message: String,
    pub assertion_source: String,
    pub details: terrane_collection_support::List<String>,
}
impl TestFailure {
    pub fn terrane_construct(failure_message: String) -> Self {
        let mut __terrane_constructed_value = Self {
            message: String::from(""),
            assertion_source: String::from(""),
            details: terrane_collection_support::List::<String>::new(Vec::new()),
        };
        __terrane_constructed_value.construct(failure_message);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, failure_message: String) {
        {
            let __terrane_value: String = failure_message;
            self.message = __terrane_value;
        }
    }
    pub fn render(&self) -> String {
        return self.message.clone();
    }
}
#[derive(Clone)]
pub struct TestSkip {
    pub message: String,
    pub assertion_source: String,
    pub details: terrane_collection_support::List<String>,
}
impl TestSkip {
    pub fn terrane_construct(reason: String) -> Self {
        let mut __terrane_constructed_value = Self {
            message: String::from(""),
            assertion_source: String::from(""),
            details: terrane_collection_support::List::<String>::new(Vec::new()),
        };
        __terrane_constructed_value.construct(reason);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, reason: String) {
        {
            let __terrane_value: String = reason;
            self.message = __terrane_value;
        }
    }
    pub fn render(&self) -> String {
        return self.message.clone();
    }
}
#[derive(Clone)]
pub struct TestInfrastructureFailure {
    pub message: String,
}
impl TestInfrastructureFailure {
    pub fn terrane_construct(failure_message: String) -> Self {
        let mut __terrane_constructed_value = Self { message: String::from("") };
        __terrane_constructed_value.construct(failure_message);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, failure_message: String) {
        {
            let __terrane_value: String = failure_message;
            self.message = __terrane_value;
        }
    }
    pub fn render(&self) -> String {
        return self.message.clone();
    }
}
pub fn fail_terrane_core_testing(message: String) -> Result<(), TerraneError> {
    return Err({
        let value = TestFailure::terrane_construct(message);
        let rendered = value.render();
        let original = &value.message;
        let (message, rendered) = if &rendered == original {
            (rendered, None)
        } else {
            (original.clone(), Some(rendered))
        };
        let details = value.details.clone().into_iter().collect();
        TerraneError::raised_with_rendered_message(
                TerraneErrorKind::Custom(DescriptorId(8)),
                message,
                rendered,
                686 /* terrane-site: core/testing.trn:43:5-43:41 */,
            )
            .with_structured_details(details)
    });
}
pub fn skip(reason: String) -> Result<(), TerraneError> {
    return Err({
        let value = TestSkip::terrane_construct(reason);
        let rendered = value.render();
        let original = &value.message;
        let (message, rendered) = if &rendered == original {
            (rendered, None)
        } else {
            (original.clone(), Some(rendered))
        };
        TerraneError::raised_with_rendered_message(
            TerraneErrorKind::Custom(DescriptorId(9)),
            message,
            rendered,
            687 /* terrane-site: core/testing.trn:46:5-46:37 */,
        )
    });
}
pub fn assert(condition: bool) -> Result<(), TerraneError> {
    if !condition {
        __terrane_traced_err(
            fail_terrane_core_testing(String::from("assertion was false")),
            688 /* terrane-site: core/testing.trn:50:9-50:36 */,
        )?;
    }
    return Ok(());
}
pub fn deny(condition: bool) -> Result<(), TerraneError> {
    if condition {
        __terrane_traced_err(
            fail_terrane_core_testing(String::from("denied condition was true")),
            689 /* terrane-site: core/testing.trn:55:9-55:42 */,
        )?;
    }
    return Ok(());
}
pub fn fail_comparison(
    failure_message: String,
    actual: String,
    expected: String,
) -> Result<(), TerraneError> {
    let mut details: terrane_collection_support::List<String>;
    let mut failure: TestFailure;
    details = terrane_collection_support::List::<String>::new(Vec::new());
    {
        let __terrane_collection_argument_0 = {
            let mut __terrane_text = String::with_capacity(8);
            __terrane_text.push_str("actual: ");
            terrane_scalar_support::ScalarDisplay::write_scalar(
                &actual,
                &mut __terrane_text,
            );
            __terrane_text
        };
        details.append(__terrane_collection_argument_0);
    };
    {
        let __terrane_collection_argument_0 = {
            let mut __terrane_text = String::with_capacity(10);
            __terrane_text.push_str("expected: ");
            terrane_scalar_support::ScalarDisplay::write_scalar(
                &expected,
                &mut __terrane_text,
            );
            __terrane_text
        };
        details.append(__terrane_collection_argument_0);
    };
    failure = TestFailure::terrane_construct(failure_message);
    {
        let __terrane_value: terrane_collection_support::List<String> = details;
        failure.details = __terrane_value;
    }
    return Err({
        let value = failure;
        let rendered = value.render();
        let original = &value.message;
        let (message, rendered) = if &rendered == original {
            (rendered, None)
        } else {
            (original.clone(), Some(rendered))
        };
        let details = value.details.clone().into_iter().collect();
        TerraneError::raised_with_rendered_message(
                TerraneErrorKind::Custom(DescriptorId(8)),
                message,
                rendered,
                690 /* terrane-site: core/testing.trn:64:5-64:18 */,
            )
            .with_structured_details(details)
    });
}
pub fn fail_values(
    failure_message: String,
    actual: TestValue,
    expected: TestValue,
) -> Result<(), TerraneError> {
    __terrane_traced_err(
        fail_comparison(failure_message, actual.render(), expected.render()),
        691 /* terrane-site: core/testing.trn:67:5-67:75 */,
    )?;
    return Ok(());
}
pub fn fail_near(
    actual: f64,
    expected: f64,
    tolerance: f64,
) -> Result<(), TerraneError> {
    let mut details: terrane_collection_support::List<String>;
    let mut failure: TestFailure;
    details = terrane_collection_support::List::<String>::new(Vec::new());
    {
        let __terrane_collection_argument_0 = {
            let mut __terrane_text = String::with_capacity(8);
            __terrane_text.push_str("actual: ");
            terrane_scalar_support::ScalarDisplay::write_scalar(
                &terrane_test_render_float64(actual),
                &mut __terrane_text,
            );
            __terrane_text
        };
        details.append(__terrane_collection_argument_0);
    };
    {
        let __terrane_collection_argument_0 = {
            let mut __terrane_text = String::with_capacity(10);
            __terrane_text.push_str("expected: ");
            terrane_scalar_support::ScalarDisplay::write_scalar(
                &terrane_test_render_float64(expected),
                &mut __terrane_text,
            );
            __terrane_text
        };
        details.append(__terrane_collection_argument_0);
    };
    {
        let __terrane_collection_argument_0 = {
            let mut __terrane_text = String::with_capacity(11);
            __terrane_text.push_str("tolerance: ");
            terrane_scalar_support::ScalarDisplay::write_scalar(
                &terrane_test_render_float64(tolerance),
                &mut __terrane_text,
            );
            __terrane_text
        };
        details.append(__terrane_collection_argument_0);
    };
    failure = TestFailure::terrane_construct(
        String::from("floating values differ beyond tolerance"),
    );
    {
        let __terrane_value: terrane_collection_support::List<String> = details;
        failure.details = __terrane_value;
    }
    return Err({
        let value = failure;
        let rendered = value.render();
        let original = &value.message;
        let (message, rendered) = if &rendered == original {
            (rendered, None)
        } else {
            (original.clone(), Some(rendered))
        };
        let details = value.details.clone().into_iter().collect();
        TerraneError::raised_with_rendered_message(
                TerraneErrorKind::Custom(DescriptorId(8)),
                message,
                rendered,
                692 /* terrane-site: core/testing.trn:77:5-77:18 */,
            )
            .with_structured_details(details)
    });
}
pub fn assert_equal_int(
    actual: terrane_int_support::Int,
    expected: terrane_int_support::Int,
) -> Result<(), TerraneError> {
    if actual != expected {
        __terrane_traced_err(
            fail_comparison(
                String::from("integer values differ"),
                terrane_test_render_int(actual.clone()),
                terrane_test_render_int(expected.clone()),
            ),
            693 /* terrane-site: core/testing.trn:81:9-81:115 */,
        )?;
    }
    return Ok(());
}
pub fn assert_not_equal_int(
    actual: terrane_int_support::Int,
    expected: terrane_int_support::Int,
) -> Result<(), TerraneError> {
    if actual == expected {
        __terrane_traced_err(
            fail_comparison(
                String::from("integer values unexpectedly match"),
                terrane_test_render_int(actual.clone()),
                terrane_test_render_int(expected.clone()),
            ),
            694 /* terrane-site: core/testing.trn:86:9-86:127 */,
        )?;
    }
    return Ok(());
}
pub fn assert_equal_string(
    actual: String,
    expected: String,
) -> Result<(), TerraneError> {
    if actual.as_str() != expected.as_str() {
        __terrane_traced_err(
            fail_comparison(String::from("string values differ"), actual, expected),
            695 /* terrane-site: core/testing.trn:91:9-91:66 */,
        )?;
    }
    return Ok(());
}
pub fn assert_not_equal_string(
    actual: String,
    expected: String,
) -> Result<(), TerraneError> {
    if actual.as_str() == expected.as_str() {
        __terrane_traced_err(
            fail_comparison(
                String::from("string values unexpectedly match"),
                actual,
                expected,
            ),
            696 /* terrane-site: core/testing.trn:96:9-96:78 */,
        )?;
    }
    return Ok(());
}
pub fn assert_equal_bool(actual: bool, expected: bool) -> Result<(), TerraneError> {
    if actual != expected {
        __terrane_traced_err(
            fail_comparison(
                String::from("boolean values differ"),
                terrane_test_render_bool(actual),
                terrane_test_render_bool(expected),
            ),
            697 /* terrane-site: core/testing.trn:101:9-101:117 */,
        )?;
    }
    return Ok(());
}
pub fn assert_not_equal_bool(actual: bool, expected: bool) -> Result<(), TerraneError> {
    if actual == expected {
        __terrane_traced_err(
            fail_comparison(
                String::from("boolean values unexpectedly match"),
                terrane_test_render_bool(actual),
                terrane_test_render_bool(expected),
            ),
            698 /* terrane-site: core/testing.trn:106:9-106:129 */,
        )?;
    }
    return Ok(());
}
pub fn assert_equal_float64(actual: f64, expected: f64) -> Result<(), TerraneError> {
    if actual != expected {
        __terrane_traced_err(
            fail_comparison(
                String::from("floating values differ"),
                terrane_test_render_float64(actual),
                terrane_test_render_float64(expected),
            ),
            699 /* terrane-site: core/testing.trn:111:9-111:124 */,
        )?;
    }
    return Ok(());
}
pub fn assert_not_equal_float64(actual: f64, expected: f64) -> Result<(), TerraneError> {
    if actual == expected {
        __terrane_traced_err(
            fail_comparison(
                String::from("floating values unexpectedly match"),
                terrane_test_render_float64(actual),
                terrane_test_render_float64(expected),
            ),
            700 /* terrane-site: core/testing.trn:116:9-116:136 */,
        )?;
    }
    return Ok(());
}
pub fn assert_equal_bytes(
    actual: Vec<u8>,
    expected: Vec<u8>,
) -> Result<(), TerraneError> {
    if actual != expected {
        __terrane_traced_err(
            fail_comparison(
                String::from("byte values differ"),
                terrane_test_render_bytes(actual),
                terrane_test_render_bytes(expected),
            ),
            701 /* terrane-site: core/testing.trn:121:9-121:116 */,
        )?;
    }
    return Ok(());
}
pub fn assert_not_equal_bytes(
    actual: Vec<u8>,
    expected: Vec<u8>,
) -> Result<(), TerraneError> {
    if actual == expected {
        __terrane_traced_err(
            fail_comparison(
                String::from("byte values unexpectedly match"),
                terrane_test_render_bytes(actual),
                terrane_test_render_bytes(expected),
            ),
            702 /* terrane-site: core/testing.trn:126:9-126:128 */,
        )?;
    }
    return Ok(());
}
pub fn assert_present_int(
    actual: Option<terrane_int_support::Int>,
) -> Result<(), TerraneError> {
    if (&actual).is_none() {
        __terrane_traced_err(
            fail_terrane_core_testing(String::from("expected a present integer")),
            703 /* terrane-site: core/testing.trn:131:9-131:43 */,
        )?;
    }
    return Ok(());
}
pub fn assert_none_int(
    actual: Option<terrane_int_support::Int>,
) -> Result<(), TerraneError> {
    if (&actual).is_some() {
        __terrane_traced_err(
            fail_terrane_core_testing(String::from("expected no integer")),
            704 /* terrane-site: core/testing.trn:136:9-136:36 */,
        )?;
    }
    return Ok(());
}
pub fn assert_present_string(actual: Option<String>) -> Result<(), TerraneError> {
    if (&actual).is_none() {
        __terrane_traced_err(
            fail_terrane_core_testing(String::from("expected a present string")),
            705 /* terrane-site: core/testing.trn:141:9-141:42 */,
        )?;
    }
    return Ok(());
}
pub fn assert_none_string(actual: Option<String>) -> Result<(), TerraneError> {
    if (&actual).is_some() {
        __terrane_traced_err(
            fail_terrane_core_testing(String::from("expected no string")),
            706 /* terrane-site: core/testing.trn:146:9-146:35 */,
        )?;
    }
    return Ok(());
}
pub fn assert_present_bool(actual: Option<bool>) -> Result<(), TerraneError> {
    if (&actual).is_none() {
        __terrane_traced_err(
            fail_terrane_core_testing(String::from("expected a present boolean")),
            707 /* terrane-site: core/testing.trn:151:9-151:43 */,
        )?;
    }
    return Ok(());
}
pub fn assert_none_bool(actual: Option<bool>) -> Result<(), TerraneError> {
    if (&actual).is_some() {
        __terrane_traced_err(
            fail_terrane_core_testing(String::from("expected no boolean")),
            708 /* terrane-site: core/testing.trn:156:9-156:36 */,
        )?;
    }
    return Ok(());
}
pub fn assert_present_float64(actual: Option<f64>) -> Result<(), TerraneError> {
    if (&actual).is_none() {
        __terrane_traced_err(
            fail_terrane_core_testing(String::from("expected a present floating value")),
            709 /* terrane-site: core/testing.trn:161:9-161:50 */,
        )?;
    }
    return Ok(());
}
pub fn assert_none_float64(actual: Option<f64>) -> Result<(), TerraneError> {
    if (&actual).is_some() {
        __terrane_traced_err(
            fail_terrane_core_testing(String::from("expected no floating value")),
            710 /* terrane-site: core/testing.trn:166:9-166:43 */,
        )?;
    }
    return Ok(());
}
pub fn assert_present_bytes(actual: Option<Vec<u8>>) -> Result<(), TerraneError> {
    if (&actual).is_none() {
        __terrane_traced_err(
            fail_terrane_core_testing(String::from("expected present bytes")),
            711 /* terrane-site: core/testing.trn:171:9-171:39 */,
        )?;
    }
    return Ok(());
}
pub fn assert_none_bytes(actual: Option<Vec<u8>>) -> Result<(), TerraneError> {
    if (&actual).is_some() {
        __terrane_traced_err(
            fail_terrane_core_testing(String::from("expected no bytes")),
            712 /* terrane-site: core/testing.trn:176:9-176:34 */,
        )?;
    }
    return Ok(());
}
pub fn assert_near(
    actual: f64,
    expected: f64,
    tolerance: f64,
) -> Result<(), TerraneError> {
    let mut difference: f64;
    if tolerance < 0.0 {
        __terrane_traced_err(
            fail_terrane_core_testing({
                let mut __terrane_text = String::with_capacity(46);
                __terrane_text
                    .push_str("near-equality tolerance must not be negative: ");
                terrane_scalar_support::ScalarDisplay::write_scalar(
                    &terrane_test_render_float64(tolerance),
                    &mut __terrane_text,
                );
                __terrane_text
            }),
            713 /* terrane-site: core/testing.trn:181:9-181:111 */,
        )?;
    }
    difference = actual - expected;
    if difference < 0.0 {
        difference = 0.0 - difference;
    }
    if difference > tolerance {
        __terrane_traced_err(
            fail_near(actual, expected, tolerance),
            714 /* terrane-site: core/testing.trn:186:9-186:47 */,
        )?;
    }
    return Ok(());
}
pub fn assert_throws(
    operation: std::sync::Arc<dyn Fn() -> Result<(), TerraneError> + Send + Sync>,
    expected_descriptor: String,
) -> Result<(), TerraneError> {
    let mut error: Option<TerraneError> = None;
    let __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            __terrane_traced_completion!(
                operation(), 715 /* terrane-site: core/testing.trn:191:9-191:19 */
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0 {
                    __terrane_handled_0 = true;
                    let _ = error.insert(__terrane_error_0.clone());
                    if {
                        let __terrane_error_text_0 = error
                            .as_ref()
                            .expect("flow-proven available binding")
                            .descriptor_name();
                        let __terrane_comparison_text_1 = &expected_descriptor;
                        __terrane_error_text_0 == __terrane_comparison_text_1.as_str()
                    } {
                        return TerraneCompletion::Return(());
                    }
                    __terrane_traced_completion!(
                        fail_terrane_core_testing({ let mut __terrane_text =
                        String::with_capacity(44); __terrane_text
                        .push_str("expected throwable descriptor ");
                        terrane_scalar_support::ScalarDisplay::write_scalar(&expected_descriptor,
                        &mut __terrane_text); __terrane_text.push_str(" but received ");
                        { let __terrane_error_text_2 = error.as_ref()
                        .expect("flow-proven available binding").descriptor_name();
                        __terrane_text.push_str(__terrane_error_text_2); } __terrane_text
                        }), 716 /* terrane-site: core/testing.trn:195:9-195:113 */
                    );
                }
                if !__terrane_handled_0 {
                    return TerraneCompletion::Error(__terrane_error_0);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_0 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    __terrane_traced_err(
        fail_terrane_core_testing({
            let mut __terrane_text = String::with_capacity(27);
            __terrane_text.push_str("expected callback to throw ");
            terrane_scalar_support::ScalarDisplay::write_scalar(
                &expected_descriptor,
                &mut __terrane_text,
            );
            __terrane_text
        }),
        717 /* terrane-site: core/testing.trn:196:5-196:70 */,
    )?;
    return Ok(());
}
pub fn context_value(name: String) -> Option<String> {
    let mut entry: EnvironmentEntry;
    let __terrane_iterable_0 = environment();
    let mut __terrane_iterator_0 = terrane_collection_support::slice_iterator(
        __terrane_iterable_0.as_slice(),
    );
    loop {
        entry = match __terrane_iterator_0.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        if entry.name.is_text && entry.value.is_text
            && entry.name.text.as_str() == name.as_str()
        {
            return Some(entry.value.text.clone());
        }
    }
    return None;
}
pub fn test_arguments() -> terrane_collection_support::List<NativeString> {
    let supplied: terrane_collection_support::List<NativeString>;
    let mut controlled: terrane_collection_support::List<NativeString>;
    let mut index: terrane_int_support::Int;
    supplied = arguments();
    controlled = terrane_collection_support::List::<NativeString>::new(Vec::new());
    index = terrane_int_support::Int::from(1_i128);
    {
        let __terrane_list_append_0 = controlled.make_unique();
        while index < terrane_int_support::Int::from(supplied.length()) {
            {
                let __terrane_collection_argument_0 = {
                    let __terrane_index = __terrane_raised(
                        terrane_collection_support::index_from_int(&index.clone()),
                        718 /* terrane-site: core/testing.trn:210:37-210:42 */,
                    );
                    __terrane_raised(
                        supplied.get_or_error(__terrane_index),
                        719 /* terrane-site: core/testing.trn:210:28-210:43 */,
                    )
                };
                __terrane_list_append_0.push(__terrane_collection_argument_0);
            };
            index = &index + &terrane_int_support::Int::from(1_i128);
        }
    }
    return controlled;
}
pub fn test_deadline() -> Result<Duration, TerraneError> {
    return Ok(
        __terrane_traced_err(
            Duration::terrane_static_nanoseconds(terrane_test_deadline_nanoseconds()),
            720 /* terrane-site: core/testing.trn:215:12-215:68 */,
        )?,
    );
}
pub fn temporary_directory() -> Option<String> {
    return context_value(String::from("TMPDIR"));
}
pub fn deterministic_seed() -> Option<String> {
    return context_value(String::from("TERRANE_TEST_SEED"));
}
pub fn test_identity() -> Option<String> {
    return context_value(String::from("TERRANE_TEST_ID"));
}
pub fn application_artifact() -> Option<String> {
    return context_value(String::from("TERRANE_TEST_ARTIFACT"));
}
pub fn test_tier() -> Option<String> {
    return context_value(String::from("TERRANE_TEST_TIER"));
}
pub fn test_package_root() -> Option<String> {
    return context_value(String::from("TERRANE_TEST_PACKAGE_ROOT"));
}
pub fn test_compiler() -> Option<String> {
    return context_value(String::from("TERRANE_TEST_COMPILER"));
}
pub fn advance_time(nanoseconds: terrane_int_support::Int) -> Result<(), TerraneError> {
    if nanoseconds < terrane_int_support::Int::from(0_i128) {
        __terrane_traced_err(
            fail_terrane_core_testing(String::from("controlled time may only advance")),
            721 /* terrane-site: core/testing.trn:241:9-241:49 */,
        )?;
    }
    if !terrane_test_time_advance(nanoseconds.clone()) {
        __terrane_traced_err(
            fail_terrane_core_testing(
                String::from("controlled time advance exceeds the host clock range"),
            ),
            722 /* terrane-site: core/testing.trn:243:9-243:69 */,
        )?;
    }
    return Ok(());
}
// Source: core/display.trn
// Namespace: core/display
pub trait InterpolatableProtocol: Send + Sync {
    fn clone_box(&self) -> Box<dyn InterpolatableProtocol>;
    fn separate_box(&self) -> Box<dyn InterpolatableProtocol>;
    fn interpolate(&self, key: &str) -> Result<String, TerraneError>;
    fn __terrane_write_interpolation(
        &self,
        key: &str,
        output: &mut String,
    ) -> Result<(), TerraneError> {
        let text = self.interpolate(key)?;
        if output.capacity() == 0 {
            *output = text;
        } else {
            output.push_str(&text);
        }
        Ok(())
    }
}
impl Clone for Box<dyn InterpolatableProtocol> {
    fn clone(&self) -> Self {
        InterpolatableProtocol::clone_box(&**self)
    }
}
impl InterpolatableProtocol for bool {
    fn clone_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn interpolate(&self, _key: &str) -> Result<String, TerraneError> {
        Ok(terrane_scalar_support::scalar_text(self))
    }
    fn __terrane_write_interpolation(
        &self,
        _key: &str,
        output: &mut String,
    ) -> Result<(), TerraneError> {
        terrane_scalar_support::ScalarDisplay::write_scalar(self, output);
        Ok(())
    }
}
impl From<bool> for Interpolatable {
    fn from(value: bool) -> Self {
        Self(Box::new(value))
    }
}
impl InterpolatableProtocol for terrane_int_support::Int {
    fn clone_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn interpolate(&self, _key: &str) -> Result<String, TerraneError> {
        Ok(terrane_scalar_support::scalar_text(self))
    }
    fn __terrane_write_interpolation(
        &self,
        _key: &str,
        output: &mut String,
    ) -> Result<(), TerraneError> {
        terrane_scalar_support::ScalarDisplay::write_scalar(self, output);
        Ok(())
    }
}
impl From<terrane_int_support::Int> for Interpolatable {
    fn from(value: terrane_int_support::Int) -> Self {
        Self(Box::new(value))
    }
}
impl InterpolatableProtocol for i8 {
    fn clone_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn interpolate(&self, _key: &str) -> Result<String, TerraneError> {
        Ok(terrane_scalar_support::scalar_text(self))
    }
    fn __terrane_write_interpolation(
        &self,
        _key: &str,
        output: &mut String,
    ) -> Result<(), TerraneError> {
        terrane_scalar_support::ScalarDisplay::write_scalar(self, output);
        Ok(())
    }
}
impl From<i8> for Interpolatable {
    fn from(value: i8) -> Self {
        Self(Box::new(value))
    }
}
impl InterpolatableProtocol for i16 {
    fn clone_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn interpolate(&self, _key: &str) -> Result<String, TerraneError> {
        Ok(terrane_scalar_support::scalar_text(self))
    }
    fn __terrane_write_interpolation(
        &self,
        _key: &str,
        output: &mut String,
    ) -> Result<(), TerraneError> {
        terrane_scalar_support::ScalarDisplay::write_scalar(self, output);
        Ok(())
    }
}
impl From<i16> for Interpolatable {
    fn from(value: i16) -> Self {
        Self(Box::new(value))
    }
}
impl InterpolatableProtocol for i32 {
    fn clone_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn interpolate(&self, _key: &str) -> Result<String, TerraneError> {
        Ok(terrane_scalar_support::scalar_text(self))
    }
    fn __terrane_write_interpolation(
        &self,
        _key: &str,
        output: &mut String,
    ) -> Result<(), TerraneError> {
        terrane_scalar_support::ScalarDisplay::write_scalar(self, output);
        Ok(())
    }
}
impl From<i32> for Interpolatable {
    fn from(value: i32) -> Self {
        Self(Box::new(value))
    }
}
impl InterpolatableProtocol for i64 {
    fn clone_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn interpolate(&self, _key: &str) -> Result<String, TerraneError> {
        Ok(terrane_scalar_support::scalar_text(self))
    }
    fn __terrane_write_interpolation(
        &self,
        _key: &str,
        output: &mut String,
    ) -> Result<(), TerraneError> {
        terrane_scalar_support::ScalarDisplay::write_scalar(self, output);
        Ok(())
    }
}
impl From<i64> for Interpolatable {
    fn from(value: i64) -> Self {
        Self(Box::new(value))
    }
}
impl InterpolatableProtocol for i128 {
    fn clone_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn interpolate(&self, _key: &str) -> Result<String, TerraneError> {
        Ok(terrane_scalar_support::scalar_text(self))
    }
    fn __terrane_write_interpolation(
        &self,
        _key: &str,
        output: &mut String,
    ) -> Result<(), TerraneError> {
        terrane_scalar_support::ScalarDisplay::write_scalar(self, output);
        Ok(())
    }
}
impl From<i128> for Interpolatable {
    fn from(value: i128) -> Self {
        Self(Box::new(value))
    }
}
impl InterpolatableProtocol for u8 {
    fn clone_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn interpolate(&self, _key: &str) -> Result<String, TerraneError> {
        Ok(terrane_scalar_support::scalar_text(self))
    }
    fn __terrane_write_interpolation(
        &self,
        _key: &str,
        output: &mut String,
    ) -> Result<(), TerraneError> {
        terrane_scalar_support::ScalarDisplay::write_scalar(self, output);
        Ok(())
    }
}
impl From<u8> for Interpolatable {
    fn from(value: u8) -> Self {
        Self(Box::new(value))
    }
}
impl InterpolatableProtocol for u16 {
    fn clone_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn interpolate(&self, _key: &str) -> Result<String, TerraneError> {
        Ok(terrane_scalar_support::scalar_text(self))
    }
    fn __terrane_write_interpolation(
        &self,
        _key: &str,
        output: &mut String,
    ) -> Result<(), TerraneError> {
        terrane_scalar_support::ScalarDisplay::write_scalar(self, output);
        Ok(())
    }
}
impl From<u16> for Interpolatable {
    fn from(value: u16) -> Self {
        Self(Box::new(value))
    }
}
impl InterpolatableProtocol for u32 {
    fn clone_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn interpolate(&self, _key: &str) -> Result<String, TerraneError> {
        Ok(terrane_scalar_support::scalar_text(self))
    }
    fn __terrane_write_interpolation(
        &self,
        _key: &str,
        output: &mut String,
    ) -> Result<(), TerraneError> {
        terrane_scalar_support::ScalarDisplay::write_scalar(self, output);
        Ok(())
    }
}
impl From<u32> for Interpolatable {
    fn from(value: u32) -> Self {
        Self(Box::new(value))
    }
}
impl InterpolatableProtocol for u64 {
    fn clone_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn interpolate(&self, _key: &str) -> Result<String, TerraneError> {
        Ok(terrane_scalar_support::scalar_text(self))
    }
    fn __terrane_write_interpolation(
        &self,
        _key: &str,
        output: &mut String,
    ) -> Result<(), TerraneError> {
        terrane_scalar_support::ScalarDisplay::write_scalar(self, output);
        Ok(())
    }
}
impl From<u64> for Interpolatable {
    fn from(value: u64) -> Self {
        Self(Box::new(value))
    }
}
impl InterpolatableProtocol for u128 {
    fn clone_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn interpolate(&self, _key: &str) -> Result<String, TerraneError> {
        Ok(terrane_scalar_support::scalar_text(self))
    }
    fn __terrane_write_interpolation(
        &self,
        _key: &str,
        output: &mut String,
    ) -> Result<(), TerraneError> {
        terrane_scalar_support::ScalarDisplay::write_scalar(self, output);
        Ok(())
    }
}
impl From<u128> for Interpolatable {
    fn from(value: u128) -> Self {
        Self(Box::new(value))
    }
}
impl InterpolatableProtocol for f32 {
    fn clone_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn interpolate(&self, _key: &str) -> Result<String, TerraneError> {
        Ok(terrane_scalar_support::scalar_text(self))
    }
    fn __terrane_write_interpolation(
        &self,
        _key: &str,
        output: &mut String,
    ) -> Result<(), TerraneError> {
        terrane_scalar_support::ScalarDisplay::write_scalar(self, output);
        Ok(())
    }
}
impl From<f32> for Interpolatable {
    fn from(value: f32) -> Self {
        Self(Box::new(value))
    }
}
impl InterpolatableProtocol for f64 {
    fn clone_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn interpolate(&self, _key: &str) -> Result<String, TerraneError> {
        Ok(terrane_scalar_support::scalar_text(self))
    }
    fn __terrane_write_interpolation(
        &self,
        _key: &str,
        output: &mut String,
    ) -> Result<(), TerraneError> {
        terrane_scalar_support::ScalarDisplay::write_scalar(self, output);
        Ok(())
    }
}
impl From<f64> for Interpolatable {
    fn from(value: f64) -> Self {
        Self(Box::new(value))
    }
}
impl InterpolatableProtocol for String {
    fn clone_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn interpolate(&self, _key: &str) -> Result<String, TerraneError> {
        Ok(terrane_scalar_support::scalar_text(self))
    }
    fn __terrane_write_interpolation(
        &self,
        _key: &str,
        output: &mut String,
    ) -> Result<(), TerraneError> {
        terrane_scalar_support::ScalarDisplay::write_scalar(self, output);
        Ok(())
    }
}
impl From<String> for Interpolatable {
    fn from(value: String) -> Self {
        Self(Box::new(value))
    }
}
impl InterpolatableProtocol for () {
    fn clone_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.clone())
    }
    fn interpolate(&self, _key: &str) -> Result<String, TerraneError> {
        Ok(terrane_scalar_support::scalar_text(self))
    }
    fn __terrane_write_interpolation(
        &self,
        _key: &str,
        output: &mut String,
    ) -> Result<(), TerraneError> {
        terrane_scalar_support::ScalarDisplay::write_scalar(self, output);
        Ok(())
    }
}
impl From<()> for Interpolatable {
    fn from(value: ()) -> Self {
        Self(Box::new(value))
    }
}
impl InterpolatableProtocol for Box<dyn InterpolatableProtocol> {
    fn clone_box(&self) -> Box<dyn InterpolatableProtocol> {
        (**self).clone_box()
    }
    fn separate_box(&self) -> Box<dyn InterpolatableProtocol> {
        (**self).separate_box()
    }
    fn interpolate(&self, key: &str) -> Result<String, TerraneError> {
        (**self).interpolate(key)
    }
    fn __terrane_write_interpolation(
        &self,
        key: &str,
        output: &mut String,
    ) -> Result<(), TerraneError> {
        (**self).__terrane_write_interpolation(key, output)
    }
}
impl InterpolatableProtocol for Interpolatable {
    fn clone_box(&self) -> Box<dyn InterpolatableProtocol> {
        (*self.0).clone_box()
    }
    fn separate_box(&self) -> Box<dyn InterpolatableProtocol> {
        (*self.0).separate_box()
    }
    fn interpolate(&self, key: &str) -> Result<String, TerraneError> {
        (*self.0).interpolate(key)
    }
    fn __terrane_write_interpolation(
        &self,
        key: &str,
        output: &mut String,
    ) -> Result<(), TerraneError> {
        (*self.0).__terrane_write_interpolation(key, output)
    }
}
impl<T: InterpolatableProtocol> InterpolatableProtocol for Option<T> {
    fn clone_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.as_ref().map(|value| value.clone_box()))
    }
    fn separate_box(&self) -> Box<dyn InterpolatableProtocol> {
        Box::new(self.as_ref().map(|value| value.separate_box()))
    }
    fn interpolate(&self, key: &str) -> Result<String, TerraneError> {
        match self {
            Some(value) => value.interpolate(key),
            None => Ok(terrane_scalar_support::scalar_text(&())),
        }
    }
    fn __terrane_write_interpolation(
        &self,
        key: &str,
        output: &mut String,
    ) -> Result<(), TerraneError> {
        match self {
            Some(value) => value.__terrane_write_interpolation(key, output),
            None => {
                terrane_scalar_support::ScalarDisplay::write_scalar(&(), output);
                Ok(())
            }
        }
    }
}
impl<T: InterpolatableProtocol + 'static> From<Option<T>> for Interpolatable {
    fn from(value: Option<T>) -> Self {
        Self(Box::new(value))
    }
}
pub struct Interpolatable(Box<dyn InterpolatableProtocol>);
impl Clone for Interpolatable {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl Interpolatable {
    pub fn interpolate(&self, key: &str) -> Result<String, TerraneError> {
        self.0.interpolate(key)
    }
}
// Source: core/yaml.trn
// Namespace: core/documents/yaml
#[derive(Clone)]
pub struct YamlOptions {
    pub max_depth: terrane_int_support::Int,
    pub max_bytes: terrane_int_support::Int,
    pub max_alias_nodes: terrane_int_support::Int,
}
impl YamlOptions {
    pub fn terrane_construct(
        max_depth: terrane_int_support::Int,
        max_bytes: terrane_int_support::Int,
        max_alias_nodes: terrane_int_support::Int,
    ) -> Self {
        let mut __terrane_constructed_value = Self {
            max_depth: terrane_int_support::Int::from(128_i128),
            max_bytes: terrane_int_support::Int::from(16777216_i128),
            max_alias_nodes: terrane_int_support::Int::from(65536_i128),
        };
        __terrane_constructed_value.construct(max_depth, max_bytes, max_alias_nodes);
        __terrane_constructed_value
    }
    pub fn construct(
        &mut self,
        max_depth: terrane_int_support::Int,
        max_bytes: terrane_int_support::Int,
        max_alias_nodes: terrane_int_support::Int,
    ) {
        {
            let __terrane_value: terrane_int_support::Int = max_depth.clone();
            self.max_depth = __terrane_value;
        }
        {
            let __terrane_value: terrane_int_support::Int = max_bytes.clone();
            self.max_bytes = __terrane_value;
        }
        {
            let __terrane_value: terrane_int_support::Int = max_alias_nodes.clone();
            self.max_alias_nodes = __terrane_value;
        }
    }
}
pub fn default_yaml_options() -> YamlOptions {
    return YamlOptions::terrane_construct(
        terrane_int_support::Int::from(128_i128),
        terrane_int_support::Int::from(16777216_i128),
        terrane_int_support::Int::from(65536_i128),
    );
}
pub fn make_yaml_options(
    max_depth: terrane_int_support::Int,
    max_bytes: terrane_int_support::Int,
    max_alias_nodes: terrane_int_support::Int,
) -> YamlOptions {
    return YamlOptions::terrane_construct(
        max_depth.clone(),
        max_bytes.clone(),
        max_alias_nodes.clone(),
    );
}
#[derive(Clone)]
pub struct YamlEvent {
    pub kind: String,
    pub style: String,
    pub text: String,
    pub tag: String,
    pub anchor: terrane_int_support::Int,
    pub start: terrane_int_support::Int,
    pub end: terrane_int_support::Int,
    pub line: terrane_int_support::Int,
    pub column: terrane_int_support::Int,
}
impl YamlEvent {
    pub fn terrane_construct() -> Self {
        Self {
            kind: String::from(""),
            style: String::from(""),
            text: String::from(""),
            tag: String::from(""),
            anchor: terrane_int_support::Int::from(0_i128),
            start: terrane_int_support::Int::from(0_i128),
            end: terrane_int_support::Int::from(0_i128),
            line: terrane_int_support::Int::from(0_i128),
            column: terrane_int_support::Int::from(0_i128),
        }
    }
}
#[derive(Clone)]
pub struct YamlEventStream {
    pub source: String,
    pub lines: terrane_collection_support::List<terrane_int_support::Int>,
    pub events: terrane_collection_support::List<YamlEvent>,
    pub failed: bool,
    pub problem: String,
    pub message: String,
    pub line: terrane_int_support::Int,
    pub column: terrane_int_support::Int,
}
impl YamlEventStream {
    pub fn terrane_construct() -> Self {
        Self {
            source: String::from(""),
            lines: terrane_collection_support::List::<
                terrane_int_support::Int,
            >::new(vec![]),
            events: terrane_collection_support::List::<YamlEvent>::new(vec![]),
            failed: false,
            problem: String::from(""),
            message: String::from(""),
            line: terrane_int_support::Int::from(0_i128),
            column: terrane_int_support::Int::from(0_i128),
        }
    }
}
pub fn scan_yaml(
    input: &Vec<u8>,
    max_depth: terrane_int_support::Int,
    max_bytes: terrane_int_support::Int,
    max_events: terrane_int_support::Int,
    max_lines: terrane_int_support::Int,
) -> YamlEventStream {
    let mut error: YamlEventStream;
    if max_depth < terrane_int_support::Int::from(0_i128)
        || max_bytes < terrane_int_support::Int::from(0_i128)
        || max_events < terrane_int_support::Int::from(0_i128)
        || max_lines < terrane_int_support::Int::from(0_i128)
    {
        error = YamlEventStream::terrane_construct();
        {
            let __terrane_value: bool = true;
            error.failed = __terrane_value;
        }
        {
            let __terrane_value: String = String::from("limit");
            error.problem = __terrane_value;
        }
        {
            let __terrane_value: String = String::from(
                "YAML limits must be non-negative",
            );
            error.message = __terrane_value;
        }
        {
            let __terrane_value: terrane_int_support::Int = terrane_int_support::Int::from(
                1_i128,
            );
            error.line = __terrane_value;
        }
        {
            let __terrane_value: terrane_int_support::Int = terrane_int_support::Int::from(
                1_i128,
            );
            error.column = __terrane_value;
        }
        return error;
    }
    return {
        let mut result = YamlEventStream::terrane_construct();
        let mut events = Vec::new();
        let integer = |n: usize| terrane_int_support::Int::from(n as i128);
        let scanned = terrane_document_support::yaml_events::scan(
            &*input,
            max_depth.clone().as_usize().unwrap_or(usize::MAX),
            max_bytes.clone().as_usize().unwrap_or(usize::MAX),
            max_events.clone().as_usize().unwrap_or(usize::MAX),
            max_lines.clone().as_usize().unwrap_or(usize::MAX),
            |e| {
                events
                    .push(YamlEvent {
                        kind: e.kind.to_owned(),
                        style: e.style.to_owned(),
                        text: e.text,
                        tag: e.tag.to_owned(),
                        anchor: integer(e.anchor),
                        start: integer(e.start),
                        end: integer(e.end),
                        line: integer(e.line),
                        column: integer(e.column),
                    })
            },
        );
        result.events = terrane_collection_support::List::new(events);
        match scanned {
            Ok(source) => {
                result.source = source.source.to_owned();
                result.lines = terrane_collection_support::List::new(
                    source.lines.into_iter().map(integer).collect(),
                );
            }
            Err(error) => {
                result.failed = true;
                result.problem = error.problem.to_owned();
                result.message = error.message;
                result.line = integer(error.line);
                result.column = integer(error.column);
            }
        }
        result
    };
}
pub fn parse_yaml(input: String, options: YamlOptions) -> DocumentResult {
    let raw: terrane_document_support::DataResult;
    raw = terrane_yaml_parse(
        input,
        options.max_depth.clone(),
        options.max_bytes.clone(),
        options.max_alias_nodes.clone(),
    );
    return make_document_result(raw);
}
pub fn stringify_yaml(value: DocumentValue, options: YamlOptions) -> DocumentResult {
    let raw: terrane_document_support::DataResult;
    raw = terrane_json_stringify(
        &value.raw,
        options.max_depth.clone(),
        options.max_bytes.clone(),
    );
    return make_document_result(raw);
}
pub fn decode_yaml(
    input: String,
    mapping: Deserializable,
    options: YamlOptions,
) -> DocumentResult {
    let parsed: DocumentResult;
    parsed = parse_yaml(input, options);
    if parsed.failed {
        return parsed;
    }
    return deserialize_document(parsed.value.clone(), mapping);
}
pub fn encode_yaml(value: Serializable, options: YamlOptions) -> DocumentResult {
    return stringify_yaml(serialize_document(value), options);
}
// Source: core/documents.trn
// Namespace: core/documents
#[derive(Clone)]
pub struct DocumentInteger {
    pub text: String,
}
impl DocumentInteger {
    pub fn terrane_construct(text: String) -> Self {
        let mut __terrane_constructed_value = Self { text: String::from("0") };
        __terrane_constructed_value.construct(text);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, text: String) {
        {
            let __terrane_value: String = text;
            self.text = __terrane_value;
        }
    }
}
#[derive(Clone)]
pub struct DocumentDecimal {
    pub coefficient: String,
    pub exponent: terrane_int_support::Int,
    pub text: String,
}
impl DocumentDecimal {
    pub fn terrane_construct(
        coefficient: String,
        exponent: terrane_int_support::Int,
        text: String,
    ) -> Self {
        let mut __terrane_constructed_value = Self {
            coefficient: String::from("0"),
            exponent: terrane_int_support::Int::from(0_i128),
            text: String::from("0"),
        };
        __terrane_constructed_value.construct(coefficient, exponent, text);
        __terrane_constructed_value
    }
    pub fn construct(
        &mut self,
        coefficient: String,
        exponent: terrane_int_support::Int,
        text: String,
    ) {
        {
            let __terrane_value: String = coefficient;
            self.coefficient = __terrane_value;
        }
        {
            let __terrane_value: terrane_int_support::Int = exponent.clone();
            self.exponent = __terrane_value;
        }
        {
            let __terrane_value: String = text;
            self.text = __terrane_value;
        }
    }
}
pub trait SerializableProtocol: Send + Sync {
    fn clone_box(&self) -> Box<dyn SerializableProtocol>;
    fn separate_box(&self) -> Box<dyn SerializableProtocol>;
    fn to_document(&self) -> DocumentValue;
}
impl Clone for Box<dyn SerializableProtocol> {
    fn clone(&self) -> Self {
        SerializableProtocol::clone_box(&**self)
    }
}
pub struct Serializable(Box<dyn SerializableProtocol>);
impl Clone for Serializable {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl Serializable {
    pub fn to_document(&self) -> DocumentValue {
        self.0.to_document()
    }
}
pub trait DeserializableProtocol: Send + Sync {
    fn clone_box(&self) -> Box<dyn DeserializableProtocol>;
    fn separate_box(&self) -> Box<dyn DeserializableProtocol>;
    fn from_document(&self, value: DocumentValue) -> DocumentResult;
}
impl Clone for Box<dyn DeserializableProtocol> {
    fn clone(&self) -> Self {
        DeserializableProtocol::clone_box(&**self)
    }
}
pub struct Deserializable(Box<dyn DeserializableProtocol>);
impl Clone for Deserializable {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl Deserializable {
    pub fn from_document(&self, value: DocumentValue) -> DocumentResult {
        self.0.from_document(value)
    }
}
pub trait DocumentDecodableProtocol: Send + Sync {
    fn clone_box(&self) -> Box<dyn DocumentDecodableProtocol>;
    fn separate_box(&self) -> Box<dyn DocumentDecodableProtocol>;
}
impl Clone for Box<dyn DocumentDecodableProtocol> {
    fn clone(&self) -> Self {
        DocumentDecodableProtocol::clone_box(&**self)
    }
}
#[allow(
    dead_code,
    reason = "marker interface storage is materialized only when a value is erased to that marker"
)]
pub struct DocumentDecodable(Box<dyn DocumentDecodableProtocol>);
impl Clone for DocumentDecodable {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl DocumentDecodable {}
pub trait DocumentEncodableProtocol: Send + Sync {
    fn clone_box(&self) -> Box<dyn DocumentEncodableProtocol>;
    fn separate_box(&self) -> Box<dyn DocumentEncodableProtocol>;
}
impl Clone for Box<dyn DocumentEncodableProtocol> {
    fn clone(&self) -> Self {
        DocumentEncodableProtocol::clone_box(&**self)
    }
}
#[allow(
    dead_code,
    reason = "marker interface storage is materialized only when a value is erased to that marker"
)]
pub struct DocumentEncodable(Box<dyn DocumentEncodableProtocol>);
impl Clone for DocumentEncodable {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl DocumentEncodable {}
pub trait DocumentValidatableProtocol: Send + Sync {
    fn clone_box(&self) -> Box<dyn DocumentValidatableProtocol>;
    fn separate_box(&self) -> Box<dyn DocumentValidatableProtocol>;
    fn validate_document(&self) -> Option<String>;
}
impl Clone for Box<dyn DocumentValidatableProtocol> {
    fn clone(&self) -> Self {
        DocumentValidatableProtocol::clone_box(&**self)
    }
}
pub struct DocumentValidatable(Box<dyn DocumentValidatableProtocol>);
impl Clone for DocumentValidatable {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl DocumentValidatable {
    pub fn validate_document(&self) -> Option<String> {
        self.0.validate_document()
    }
}
#[derive(Clone)]
pub struct DocumentValue {
    pub raw: terrane_document_support::DataResult,
    pub encoded: String,
    pub kind: String,
    pub scalar: String,
    pub integer: DocumentInteger,
    pub decimal: DocumentDecimal,
}
impl DocumentValue {
    pub fn terrane_construct(raw: terrane_document_support::DataResult) -> Self {
        let mut __terrane_constructed_value = Self {
            raw: terrane_empty_document(),
            encoded: String::from(""),
            kind: String::from("invalid"),
            scalar: String::from(""),
            integer: DocumentInteger::terrane_construct(String::from("0")),
            decimal: DocumentDecimal::terrane_construct(
                String::from("0"),
                terrane_int_support::Int::from(0_i128),
                String::from("0"),
            ),
        };
        __terrane_constructed_value.construct(raw);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, raw: terrane_document_support::DataResult) {
        {
            let __terrane_value: String = terrane_document_kind(&raw);
            self.kind = __terrane_value;
        }
        {
            let __terrane_value: String = terrane_document_text(&raw);
            self.scalar = __terrane_value;
        }
        {
            let __terrane_value: String = terrane_data_encoded(&raw);
            self.encoded = __terrane_value;
        }
        if self.kind.as_str() == "integer" {
            {
                let __terrane_value: DocumentInteger = DocumentInteger::terrane_construct(
                    self.scalar.clone(),
                );
                self.integer = __terrane_value;
            }
        }
        if self.kind.as_str() == "decimal" {
            {
                let __terrane_value: DocumentDecimal = DocumentDecimal::terrane_construct(
                    terrane_document_coefficient(&raw),
                    terrane_document_exponent(&raw),
                    self.scalar.clone(),
                );
                self.decimal = __terrane_value;
            }
        }
        {
            let __terrane_value: terrane_document_support::DataResult = raw;
            self.raw = __terrane_value;
        }
    }
    pub fn length(&self) -> terrane_int_support::Int {
        return terrane_document_length(&self.raw);
    }
    pub fn to_document(&self) -> DocumentValue {
        return self.clone();
    }
    pub fn item(&self, index: terrane_int_support::Int) -> DocumentResult {
        let raw: terrane_document_support::DataResult;
        raw = terrane_document_item(&self.raw, index.clone());
        return make_document_result(raw);
    }
    pub fn key(&self, index: terrane_int_support::Int) -> String {
        return terrane_document_key(&self.raw, index.clone());
    }
    pub fn field(&self, name: String) -> DocumentResult {
        let raw: terrane_document_support::DataResult;
        raw = terrane_document_field(&self.raw, name);
        return make_document_result(raw);
    }
}
impl TerraneDocumentEncode for DocumentValue {
    fn terrane_encode_document(
        &self,
        writer: &mut terrane_document_support::JsonWriter,
    ) -> Result<(), terrane_document_support::DocumentError> {
        terrane_document_support::write_document_value(writer, &self.to_document().raw)
    }
}
impl SerializableProtocol for DocumentValue {
    fn clone_box(&self) -> Box<dyn SerializableProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn SerializableProtocol> {
        Box::new(self.clone())
    }
    fn to_document(&self) -> DocumentValue {
        DocumentValue::to_document(&*self)
    }
}
impl From<DocumentValue> for Serializable {
    fn from(value: DocumentValue) -> Self {
        Self(Box::new(value))
    }
}
#[derive(Clone)]
pub struct DocumentResult {
    pub failed: bool,
    pub message: String,
    pub path: String,
    pub expected: String,
    pub value: DocumentValue,
}
impl DocumentResult {
    pub fn terrane_construct(
        failed: bool,
        message: String,
        path: String,
        expected: String,
        raw: terrane_document_support::DataResult,
    ) -> Self {
        let mut __terrane_constructed_value = Self {
            failed: false,
            message: String::from(""),
            path: String::from("$"),
            expected: String::from(""),
            value: DocumentValue::terrane_construct(terrane_empty_document()),
        };
        __terrane_constructed_value.construct(failed, message, path, expected, raw);
        __terrane_constructed_value
    }
    pub fn construct(
        &mut self,
        failed: bool,
        message: String,
        path: String,
        expected: String,
        raw: terrane_document_support::DataResult,
    ) {
        {
            let __terrane_value: bool = failed;
            self.failed = __terrane_value;
        }
        {
            let __terrane_value: String = message;
            self.message = __terrane_value;
        }
        {
            let __terrane_value: String = path;
            self.path = __terrane_value;
        }
        {
            let __terrane_value: String = expected;
            self.expected = __terrane_value;
        }
        {
            let __terrane_value: DocumentValue = DocumentValue::terrane_construct(raw);
            self.value = __terrane_value;
        }
    }
}
#[derive(Clone)]
pub struct DocumentMapping {
    pub descriptor_name: String,
    pub expected_kind: String,
    pub field_names: terrane_collection_support::List<String>,
    pub optional_fields: terrane_collection_support::List<String>,
    pub default_fields: terrane_collection_support::List<String>,
    pub default_values: terrane_collection_support::List<String>,
    pub allow_unknown: bool,
}
impl DocumentMapping {
    pub fn terrane_construct(
        descriptor_name: String,
        expected_kind: String,
        allow_unknown: bool,
    ) -> Self {
        let mut __terrane_constructed_value = Self {
            descriptor_name: String::from("document-value"),
            expected_kind: String::from("map"),
            field_names: terrane_collection_support::List::<
                String,
            >::new(vec![String::from("")]),
            optional_fields: terrane_collection_support::List::<
                String,
            >::new(vec![String::from("")]),
            default_fields: terrane_collection_support::List::<
                String,
            >::new(vec![String::from("")]),
            default_values: terrane_collection_support::List::<
                String,
            >::new(vec![String::from("")]),
            allow_unknown: false,
        };
        __terrane_constructed_value
            .construct(descriptor_name, expected_kind, allow_unknown);
        __terrane_constructed_value
    }
    pub fn construct(
        &mut self,
        descriptor_name: String,
        expected_kind: String,
        allow_unknown: bool,
    ) {
        {
            let __terrane_value: String = descriptor_name;
            self.descriptor_name = __terrane_value;
        }
        {
            let __terrane_value: String = expected_kind;
            self.expected_kind = __terrane_value;
        }
        {
            let __terrane_value: bool = allow_unknown;
            self.allow_unknown = __terrane_value;
        }
    }
    pub fn from_document(&self, value: DocumentValue) -> DocumentResult {
        return decode_document(value, self.clone());
    }
}
impl DeserializableProtocol for DocumentMapping {
    fn clone_box(&self) -> Box<dyn DeserializableProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn DeserializableProtocol> {
        Box::new(self.clone())
    }
    fn from_document(&self, value: DocumentValue) -> DocumentResult {
        DocumentMapping::from_document(&*self, value)
    }
}
impl From<DocumentMapping> for Deserializable {
    fn from(value: DocumentMapping) -> Self {
        Self(Box::new(value))
    }
}
pub fn serialize_document(value: Serializable) -> DocumentValue {
    return value.to_document();
}
pub fn deserialize_document(
    value: DocumentValue,
    destination: Deserializable,
) -> DocumentResult {
    return {
        let __terrane_shared_argument_0 = value;
        destination.from_document(__terrane_shared_argument_0)
    };
}
pub fn make_document_result(
    raw: terrane_document_support::DataResult,
) -> DocumentResult {
    return DocumentResult::terrane_construct(
        terrane_data_failed(&raw),
        terrane_data_message(&raw),
        terrane_data_path(&raw),
        terrane_data_expected(&raw),
        raw,
    );
}
pub fn make_document_none() -> DocumentValue {
    return DocumentValue::terrane_construct(terrane_make_document_none());
}
pub fn make_document_bool(value: bool) -> DocumentValue {
    return DocumentValue::terrane_construct(terrane_make_document_bool(value));
}
pub fn make_document_string(value: String) -> DocumentValue {
    return DocumentValue::terrane_construct(terrane_make_document_string(value));
}
pub fn make_document_integer(value: String) -> DocumentResult {
    return make_document_result(terrane_make_document_integer(value));
}
pub fn make_document_decimal(value: String) -> DocumentResult {
    return make_document_result(terrane_make_document_decimal(value));
}
#[derive(Clone)]
pub struct DocumentMapEntries {
    pub entries: terrane_collection_support::List<
        terrane_collection_support::Entry<String, terrane_document_support::DataResult>,
    >,
}
impl DocumentMapEntries {
    pub fn terrane_construct() -> Self {
        Self {
            entries: terrane_collection_support::List::<
                terrane_collection_support::Entry<
                    String,
                    terrane_document_support::DataResult,
                >,
            >::new(vec![]),
        }
    }
    pub fn append(&mut self, key: String, value: DocumentValue) {
        {
            let __terrane_collection_argument_0 = terrane_collection_support::Entry::<
                String,
                terrane_document_support::DataResult,
            >::new(key, value.raw);
            self.entries.append(__terrane_collection_argument_0);
        };
    }
}
pub fn append_document_map_entry(
    mut entries: DocumentMapEntries,
    key: String,
    value: DocumentValue,
) -> DocumentMapEntries {
    {
        let __terrane_shared_argument_0 = key;
        let __terrane_shared_argument_1 = value;
        entries.append(__terrane_shared_argument_0, __terrane_shared_argument_1)
    };
    return entries;
}
pub fn make_document_list(
    values: terrane_collection_support::List<DocumentValue>,
) -> DocumentResult {
    return make_document_result(
        terrane_make_document_list(values.as_slice().iter().map(|item| &item.raw)),
    );
}
pub fn make_document_map(entries: DocumentMapEntries) -> DocumentResult {
    return make_document_result(
        terrane_make_document_map(
            entries
                .entries
                .as_slice()
                .iter()
                .map(|entry| (entry.key.as_str(), &entry.value)),
        ),
    );
}
pub fn mapping_required_fields(
    mapping: DocumentMapping,
) -> terrane_collection_support::List<String> {
    let fields: terrane_collection_support::List<String>;
    let optional_fields: terrane_collection_support::List<String>;
    let default_fields: terrane_collection_support::List<String>;
    let mut required: terrane_collection_support::List<String>;
    let mut index: terrane_int_support::Int;
    let mut field: String;
    let mut optional: bool;
    let mut optional_index: terrane_int_support::Int;
    let mut defaulted: bool;
    let mut default_index: terrane_int_support::Int;
    fields = mapping.field_names.clone();
    optional_fields = mapping.optional_fields.clone();
    default_fields = mapping.default_fields.clone();
    required = terrane_collection_support::List::<String>::new(vec![]);
    index = terrane_int_support::Int::from(0_i128);
    {
        let __terrane_list_append_0 = required.make_unique();
        while index < terrane_int_support::Int::from(fields.length()) {
            field = {
                let __terrane_index = __terrane_raised(
                    terrane_collection_support::index_from_int(&index.clone()),
                    723 /* terrane-site: core/documents.trn:147:24-147:29 */,
                );
                __terrane_raised(
                    fields.get_or_error(__terrane_index),
                    724 /* terrane-site: core/documents.trn:147:17-147:30 */,
                )
            };
            optional = false;
            optional_index = terrane_int_support::Int::from(0_i128);
            while optional_index
                < terrane_int_support::Int::from(optional_fields.length())
            {
                if {
                    let __terrane_index = __terrane_raised(
                        terrane_collection_support::index_from_int(
                            &optional_index.clone(),
                        ),
                        725 /* terrane-site: core/documents.trn:151:32-151:46 */,
                    );
                    __terrane_raised(
                        optional_fields.get_or_error(__terrane_index),
                        726 /* terrane-site: core/documents.trn:151:16-151:47 */,
                    )
                }
                    .as_str() == field.as_str()
                {
                    optional = true;
                }
                optional_index = &optional_index
                    + &terrane_int_support::Int::from(1_i128);
            }
            defaulted = false;
            default_index = terrane_int_support::Int::from(0_i128);
            while default_index < terrane_int_support::Int::from(default_fields.length())
            {
                if {
                    let __terrane_index = __terrane_raised(
                        terrane_collection_support::index_from_int(
                            &default_index.clone(),
                        ),
                        727 /* terrane-site: core/documents.trn:157:31-157:44 */,
                    );
                    __terrane_raised(
                        default_fields.get_or_error(__terrane_index),
                        728 /* terrane-site: core/documents.trn:157:16-157:45 */,
                    )
                }
                    .as_str() == field.as_str()
                {
                    defaulted = true;
                }
                default_index = &default_index + &terrane_int_support::Int::from(1_i128);
            }
            if field.as_str() != "" && !optional && !defaulted {
                {
                    let __terrane_collection_argument_0 = field;
                    __terrane_list_append_0.push(__terrane_collection_argument_0);
                };
            }
            index = &index + &terrane_int_support::Int::from(1_i128);
        }
    }
    return required;
}
pub fn decode_document(
    value: DocumentValue,
    mapping: DocumentMapping,
) -> DocumentResult {
    let required: terrane_collection_support::List<String>;
    let mut declared_fields: terrane_collection_support::List<String>;
    let mut field_index: terrane_int_support::Int;
    let mut default_fields: terrane_collection_support::List<String>;
    let mut default_values: terrane_collection_support::List<String>;
    let mut default_index: terrane_int_support::Int;
    let raw: terrane_document_support::DataResult;
    let mut result: DocumentResult;
    required = mapping_required_fields(mapping.clone());
    declared_fields = terrane_collection_support::List::<String>::new(vec![]);
    field_index = terrane_int_support::Int::from(0_i128);
    {
        let __terrane_list_append_1 = declared_fields.make_unique();
        while field_index < terrane_int_support::Int::from(mapping.field_names.length())
        {
            if {
                let __terrane_index = __terrane_raised(
                    terrane_collection_support::index_from_int(&field_index.clone()),
                    729 /* terrane-site: core/documents.trn:170:32-170:43 */,
                );
                __terrane_raised(
                    mapping.field_names.get_or_error(__terrane_index),
                    730 /* terrane-site: core/documents.trn:170:12-170:44 */,
                )
            }
                .as_str() != ""
            {
                {
                    let __terrane_collection_argument_0 = {
                        let __terrane_index = __terrane_raised(
                            terrane_collection_support::index_from_int(
                                &field_index.clone(),
                            ),
                            731 /* terrane-site: core/documents.trn:171:57-171:68 */,
                        );
                        __terrane_raised(
                            mapping.field_names.get_or_error(__terrane_index),
                            732 /* terrane-site: core/documents.trn:171:37-171:69 */,
                        )
                    };
                    __terrane_list_append_1.push(__terrane_collection_argument_0);
                };
            }
            field_index = &field_index + &terrane_int_support::Int::from(1_i128);
        }
    }
    default_fields = terrane_collection_support::List::<String>::new(vec![]);
    default_values = terrane_collection_support::List::<String>::new(vec![]);
    default_index = terrane_int_support::Int::from(0_i128);
    while default_index < terrane_int_support::Int::from(mapping.default_fields.length())
        && default_index
            < terrane_int_support::Int::from(mapping.default_values.length())
    {
        if {
            let __terrane_index = __terrane_raised(
                terrane_collection_support::index_from_int(&default_index.clone()),
                733 /* terrane-site: core/documents.trn:177:35-177:48 */,
            );
            __terrane_raised(
                mapping.default_fields.get_or_error(__terrane_index),
                734 /* terrane-site: core/documents.trn:177:12-177:49 */,
            )
        }
            .as_str() != ""
        {
            {
                let __terrane_collection_argument_0 = {
                    let __terrane_index = __terrane_raised(
                        terrane_collection_support::index_from_int(
                            &default_index.clone(),
                        ),
                        735 /* terrane-site: core/documents.trn:178:59-178:72 */,
                    );
                    __terrane_raised(
                        mapping.default_fields.get_or_error(__terrane_index),
                        736 /* terrane-site: core/documents.trn:178:36-178:73 */,
                    )
                };
                default_fields.append(__terrane_collection_argument_0);
            };
            {
                let __terrane_collection_argument_0 = {
                    let __terrane_index = __terrane_raised(
                        terrane_collection_support::index_from_int(
                            &default_index.clone(),
                        ),
                        737 /* terrane-site: core/documents.trn:179:59-179:72 */,
                    );
                    __terrane_raised(
                        mapping.default_values.get_or_error(__terrane_index),
                        738 /* terrane-site: core/documents.trn:179:36-179:73 */,
                    )
                };
                default_values.append(__terrane_collection_argument_0);
            };
        }
        default_index = &default_index + &terrane_int_support::Int::from(1_i128);
    }
    raw = terrane_validate_mapping(
        &value.raw,
        mapping.expected_kind,
        required,
        declared_fields,
        default_fields,
        default_values,
        mapping.allow_unknown,
    );
    result = make_document_result(raw);
    if result.failed {
        {
            let __terrane_value: String = mapping.descriptor_name.clone();
            result.expected = __terrane_value;
        }
    }
    return result;
}
// Source: core/json.trn
// Namespace: core/documents/json
#[derive(Clone)]
pub struct JsonOptions {
    pub max_depth: terrane_int_support::Int,
    pub max_bytes: terrane_int_support::Int,
}
impl JsonOptions {
    pub fn terrane_construct(
        max_depth: terrane_int_support::Int,
        max_bytes: terrane_int_support::Int,
    ) -> Self {
        let mut __terrane_constructed_value = Self {
            max_depth: terrane_int_support::Int::from(256_i128),
            max_bytes: terrane_int_support::Int::from(16777216_i128),
        };
        __terrane_constructed_value.construct(max_depth, max_bytes);
        __terrane_constructed_value
    }
    pub fn construct(
        &mut self,
        max_depth: terrane_int_support::Int,
        max_bytes: terrane_int_support::Int,
    ) {
        {
            let __terrane_value: terrane_int_support::Int = max_depth.clone();
            self.max_depth = __terrane_value;
        }
        {
            let __terrane_value: terrane_int_support::Int = max_bytes.clone();
            self.max_bytes = __terrane_value;
        }
    }
}
pub fn default_json_options() -> JsonOptions {
    return JsonOptions::terrane_construct(
        terrane_int_support::Int::from(256_i128),
        terrane_int_support::Int::from(16777216_i128),
    );
}
pub fn parse_json(input: String, options: JsonOptions) -> DocumentResult {
    let raw: terrane_document_support::DataResult;
    raw = terrane_json_parse(
        input,
        options.max_depth.clone(),
        options.max_bytes.clone(),
    );
    return make_document_result(raw);
}
pub fn stringify_json(value: DocumentValue, options: JsonOptions) -> DocumentResult {
    let raw: terrane_document_support::DataResult;
    raw = terrane_json_stringify(
        &value.raw,
        options.max_depth.clone(),
        options.max_bytes.clone(),
    );
    return make_document_result(raw);
}
pub fn canonical_json(value: DocumentValue) -> DocumentResult {
    let raw: terrane_document_support::DataResult;
    raw = terrane_json_canonical(&value.raw);
    return make_document_result(raw);
}
pub fn decode_json(
    input: String,
    mapping: Deserializable,
    options: JsonOptions,
) -> DocumentResult {
    let parsed: DocumentResult;
    parsed = parse_json(input, options);
    if parsed.failed {
        return parsed;
    }
    return deserialize_document(parsed.value.clone(), mapping);
}
pub fn encode_json(value: Serializable, options: JsonOptions) -> DocumentResult {
    return stringify_json(serialize_document(value), options);
}
// Source: core/urls.trn
// Namespace: core/urls
#[derive(Clone)]
pub struct UrlQuery {
    pub keys: terrane_collection_support::List<String>,
    pub values: terrane_collection_support::List<String>,
    pub count: terrane_int_support::Int,
}
impl UrlQuery {
    pub fn terrane_construct() -> Self {
        let mut __terrane_constructed_value = Self {
            keys: terrane_collection_support::List::<
                String,
            >::new(vec![String::from("")]),
            values: terrane_collection_support::List::<
                String,
            >::new(vec![String::from("")]),
            count: terrane_int_support::Int::from(0_i128),
        };
        __terrane_constructed_value.construct();
        __terrane_constructed_value
    }
    pub fn construct(&mut self) {
        let keys: terrane_collection_support::List<String>;
        let values: terrane_collection_support::List<String>;
        keys = terrane_collection_support::List::<String>::new(vec![]);
        values = terrane_collection_support::List::<String>::new(vec![]);
        {
            let __terrane_value: terrane_collection_support::List<String> = keys;
            self.keys = __terrane_value;
        }
        {
            let __terrane_value: terrane_collection_support::List<String> = values;
            self.values = __terrane_value;
        }
        {
            let __terrane_value: terrane_int_support::Int = terrane_int_support::Int::from(
                0_i128,
            );
            self.count = __terrane_value;
        }
    }
    pub fn length(&self) -> terrane_int_support::Int {
        return self.count.clone();
    }
    pub fn get(&self, name: String) -> String {
        let mut index: terrane_int_support::Int;
        index = terrane_int_support::Int::from(0_i128);
        while index < terrane_int_support::Int::from(self.keys.length()) {
            if {
                let __terrane_index = __terrane_raised(
                    terrane_collection_support::index_from_int(&index.clone()),
                    739 /* terrane-site: core/urls.trn:23:26-23:31 */,
                );
                __terrane_raised(
                    self.keys.get_or_error(__terrane_index),
                    740 /* terrane-site: core/urls.trn:23:16-23:32 */,
                )
            }
                .as_str() == name.as_str()
            {
                return {
                    let __terrane_index = __terrane_raised(
                        terrane_collection_support::index_from_int(&index.clone()),
                        741 /* terrane-site: core/urls.trn:24:36-24:41 */,
                    );
                    __terrane_raised(
                        self.values.get_or_error(__terrane_index),
                        742 /* terrane-site: core/urls.trn:24:24-24:42 */,
                    )
                };
            }
            index = &index + &terrane_int_support::Int::from(1_i128);
        }
        return String::from("");
    }
    pub fn get_all(&self, name: String) -> terrane_collection_support::List<String> {
        let mut result: terrane_collection_support::List<String>;
        let mut index: terrane_int_support::Int;
        result = terrane_collection_support::List::<String>::new(vec![]);
        index = terrane_int_support::Int::from(0_i128);
        {
            let __terrane_list_append_0 = result.make_unique();
            while index < terrane_int_support::Int::from(self.keys.length()) {
                if {
                    let __terrane_index = __terrane_raised(
                        terrane_collection_support::index_from_int(&index.clone()),
                        743 /* terrane-site: core/urls.trn:32:26-32:31 */,
                    );
                    __terrane_raised(
                        self.keys.get_or_error(__terrane_index),
                        744 /* terrane-site: core/urls.trn:32:16-32:32 */,
                    )
                }
                    .as_str() == name.as_str()
                {
                    {
                        let __terrane_collection_argument_0 = {
                            let __terrane_index = __terrane_raised(
                                terrane_collection_support::index_from_int(&index.clone()),
                                745 /* terrane-site: core/urls.trn:33:44-33:49 */,
                            );
                            __terrane_raised(
                                self.values.get_or_error(__terrane_index),
                                746 /* terrane-site: core/urls.trn:33:32-33:50 */,
                            )
                        };
                        __terrane_list_append_0.push(__terrane_collection_argument_0);
                    };
                }
                index = &index + &terrane_int_support::Int::from(1_i128);
            }
        }
        return result;
    }
}
pub fn append_query_entry(mut query: UrlQuery, name: String, value: String) -> UrlQuery {
    {
        let __terrane_value: terrane_int_support::Int = query.count.clone()
            + terrane_int_support::Int::from(1_i128);
        query.count = __terrane_value;
    }
    {
        let __terrane_collection_argument_0 = name;
        query.keys.append(__terrane_collection_argument_0);
    };
    {
        let __terrane_collection_argument_0 = value;
        query.values.append(__terrane_collection_argument_0);
    };
    return query;
}
#[derive(Clone)]
pub struct Url {
    pub serialized: String,
    pub display: String,
    pub scheme: String,
    pub username: String,
    pub password: String,
    pub host: String,
    pub port: String,
    pub path: String,
    pub query: UrlQuery,
    pub fragment: String,
    pub origin: String,
}
impl Url {
    pub fn terrane_construct(
        serialized: String,
        display: String,
        scheme: String,
        username: String,
        password: String,
        host: String,
        port: String,
        path: String,
        query: UrlQuery,
        fragment: String,
        origin: String,
    ) -> Self {
        let mut __terrane_constructed_value = Self {
            serialized: String::from(""),
            display: String::from(""),
            scheme: String::from(""),
            username: String::from(""),
            password: String::from(""),
            host: String::from(""),
            port: String::from(""),
            path: String::from(""),
            query: UrlQuery::terrane_construct(),
            fragment: String::from(""),
            origin: String::from(""),
        };
        __terrane_constructed_value
            .construct(
                serialized,
                display,
                scheme,
                username,
                password,
                host,
                port,
                path,
                query,
                fragment,
                origin,
            );
        __terrane_constructed_value
    }
    pub fn construct(
        &mut self,
        serialized: String,
        display: String,
        scheme: String,
        username: String,
        password: String,
        host: String,
        port: String,
        path: String,
        query: UrlQuery,
        fragment: String,
        origin: String,
    ) {
        {
            let __terrane_value: String = serialized;
            self.serialized = __terrane_value;
        }
        {
            let __terrane_value: String = display;
            self.display = __terrane_value;
        }
        {
            let __terrane_value: String = scheme;
            self.scheme = __terrane_value;
        }
        {
            let __terrane_value: String = username;
            self.username = __terrane_value;
        }
        {
            let __terrane_value: String = password;
            self.password = __terrane_value;
        }
        {
            let __terrane_value: String = host;
            self.host = __terrane_value;
        }
        {
            let __terrane_value: String = port;
            self.port = __terrane_value;
        }
        {
            let __terrane_value: String = path;
            self.path = __terrane_value;
        }
        {
            let __terrane_value: UrlQuery = query;
            self.query = __terrane_value;
        }
        {
            let __terrane_value: String = fragment;
            self.fragment = __terrane_value;
        }
        {
            let __terrane_value: String = origin;
            self.origin = __terrane_value;
        }
    }
    pub fn string(&self) -> String {
        return self.display.clone();
    }
    pub fn resolve(&self, relative: String) -> UrlResult {
        return parse_url_relative(relative, self.clone());
    }
}
#[derive(Clone)]
pub struct UrlResult {
    pub failed: bool,
    pub message: String,
    pub value: Url,
}
impl UrlResult {
    pub fn terrane_construct(failed: bool, message: String, parsed_url: Url) -> Self {
        let mut __terrane_constructed_value = Self {
            failed: false,
            message: String::from(""),
            value: Url::terrane_construct(
                String::from(""),
                String::from(""),
                String::from(""),
                String::from(""),
                String::from(""),
                String::from(""),
                String::from(""),
                String::from(""),
                UrlQuery::terrane_construct(),
                String::from(""),
                String::from(""),
            ),
        };
        __terrane_constructed_value.construct(failed, message, parsed_url);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, failed: bool, message: String, parsed_url: Url) {
        {
            let __terrane_value: bool = failed;
            self.failed = __terrane_value;
        }
        {
            let __terrane_value: String = message;
            self.message = __terrane_value;
        }
        {
            let __terrane_value: Url = parsed_url;
            self.value = __terrane_value;
        }
    }
}
pub fn url_from_platform(raw: terrane_document_support::UrlResult) -> UrlResult {
    let failed: bool;
    let empty_query: UrlQuery;
    let empty_url: Url;
    let mut query: UrlQuery;
    let count: terrane_int_support::Int;
    let mut index: terrane_int_support::Int;
    let value: Url;
    failed = terrane_url_failed(&raw);
    if failed {
        empty_query = UrlQuery::terrane_construct();
        empty_url = Url::terrane_construct(
            String::from(""),
            String::from(""),
            String::from(""),
            String::from(""),
            String::from(""),
            String::from(""),
            String::from(""),
            String::from(""),
            empty_query,
            String::from(""),
            String::from(""),
        );
        return UrlResult::terrane_construct(true, terrane_url_message(&raw), empty_url);
    }
    query = UrlQuery::terrane_construct();
    count = terrane_url_query_length(&raw);
    index = terrane_int_support::Int::from(0_i128);
    while index < count {
        query = append_query_entry(
            query,
            terrane_url_query_key(&raw, index.clone()),
            terrane_url_query_value(&raw, index.clone()),
        );
        index = &index + &terrane_int_support::Int::from(1_i128);
    }
    value = Url::terrane_construct(
        terrane_url_serialized(&raw),
        terrane_url_display(&raw),
        terrane_url_scheme(&raw),
        terrane_url_username(&raw),
        terrane_url_password(&raw),
        terrane_url_host(&raw),
        terrane_url_port(&raw),
        terrane_url_path(&raw),
        query,
        terrane_url_fragment(&raw),
        terrane_url_origin(&raw),
    );
    return UrlResult::terrane_construct(false, String::from(""), value);
}
pub fn parse_url(input: String) -> UrlResult {
    let raw: terrane_document_support::UrlResult;
    raw = terrane_url_parse(input, String::from(""));
    return url_from_platform(raw);
}
pub fn parse_url_relative(input: String, base: Url) -> UrlResult {
    let raw: terrane_document_support::UrlResult;
    raw = terrane_url_parse(input, base.serialized);
    return url_from_platform(raw);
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
// Source: core/process.trn
// Namespace: core/process
#[derive(Clone)]
pub struct NativeString {
    pub is_text: bool,
    pub text: String,
    pub raw: Vec<u8>,
}
impl NativeString {
    pub fn terrane_construct(encoded: String) -> Self {
        let mut __terrane_constructed_value = Self {
            is_text: true,
            text: String::from(""),
            raw: Vec::<u8>::from([]),
        };
        __terrane_constructed_value.construct(encoded);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, encoded: String) {
        {
            let __terrane_value: bool = terrane_platform_value_is_text(&encoded);
            self.is_text = __terrane_value;
        }
        {
            let __terrane_value: String = terrane_platform_value_text(&encoded);
            self.text = __terrane_value;
        }
        {
            let __terrane_value: Vec<u8> = terrane_platform_value_bytes(&encoded);
            self.raw = __terrane_value;
        }
    }
}
#[derive(Clone)]
pub struct EnvironmentEntry {
    pub name: NativeString,
    pub value: NativeString,
}
impl EnvironmentEntry {
    pub fn terrane_construct(name: NativeString, entry_value: NativeString) -> Self {
        let mut __terrane_constructed_value = Self {
            name: NativeString::terrane_construct(String::from("text:")),
            value: NativeString::terrane_construct(String::from("text:")),
        };
        __terrane_constructed_value.construct(name, entry_value);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, name: NativeString, entry_value: NativeString) {
        {
            let __terrane_value: NativeString = name;
            self.name = __terrane_value;
        }
        {
            let __terrane_value: NativeString = entry_value;
            self.value = __terrane_value;
        }
    }
}
#[derive(Clone)]
pub struct ProcessIdentityError {
    pub message: String,
}
impl ProcessIdentityError {
    pub fn terrane_construct(detail: String) -> Self {
        let mut __terrane_constructed_value = Self { message: String::from("") };
        __terrane_constructed_value.construct(detail);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, detail: String) {
        {
            let __terrane_value: String = detail;
            self.message = __terrane_value;
        }
    }
    pub fn render(&self) -> String {
        return self.message.clone();
    }
}
pub fn current_process_id() -> terrane_int_support::Int {
    return terrane_process_id();
}
pub fn current_process_group_id() -> terrane_int_support::Int {
    return terrane_process_group_id();
}
pub fn current_executable() -> Result<NativeString, TerraneError> {
    let raw: TerranePlatformResult;
    raw = terrane_platform_support::process_current_executable();
    if raw.failed {
        return Err({
            let value = ProcessIdentityError::terrane_construct(raw.message.clone());
            let rendered = value.render();
            let original = &value.message;
            let (message, rendered) = if &rendered == original {
                (rendered, None)
            } else {
                (original.clone(), Some(rendered))
            };
            TerraneError::raised_with_rendered_message(
                TerraneErrorKind::Custom(DescriptorId(10)),
                message,
                rendered,
                747 /* terrane-site: core/process.trn:42:9-42:74 */,
            )
        });
    }
    return Ok(NativeString::terrane_construct(raw.text.clone()));
}
#[derive(Clone)]
pub struct ProcessHostNameResult {
    pub failed: bool,
    pub available: bool,
    pub message: String,
    pub value: NativeString,
}
impl ProcessHostNameResult {
    pub fn terrane_construct(
        did_fail: bool,
        is_available: bool,
        detail: String,
        result_value: NativeString,
    ) -> Self {
        let mut __terrane_constructed_value = Self {
            failed: false,
            available: false,
            message: String::from(""),
            value: NativeString::terrane_construct(String::from("text:")),
        };
        __terrane_constructed_value
            .construct(did_fail, is_available, detail, result_value);
        __terrane_constructed_value
    }
    pub fn construct(
        &mut self,
        did_fail: bool,
        is_available: bool,
        detail: String,
        result_value: NativeString,
    ) {
        {
            let __terrane_value: bool = did_fail;
            self.failed = __terrane_value;
        }
        {
            let __terrane_value: bool = is_available;
            self.available = __terrane_value;
        }
        {
            let __terrane_value: String = detail;
            self.message = __terrane_value;
        }
        {
            let __terrane_value: NativeString = result_value;
            self.value = __terrane_value;
        }
    }
}
pub fn process_host_name() -> ProcessHostNameResult {
    let raw: TerranePlatformResult;
    raw = terrane_platform_support::system_host_name();
    return ProcessHostNameResult::terrane_construct(
        raw.failed,
        raw.flag,
        raw.message.clone(),
        NativeString::terrane_construct(raw.text.clone()),
    );
}
pub fn arguments() -> terrane_collection_support::List<NativeString> {
    let encoded: Vec<String>;
    let mut values: terrane_collection_support::List<NativeString>;
    let mut index: terrane_int_support::Int;
    encoded = terrane_process_arguments();
    values = terrane_collection_support::List::<NativeString>::new(Vec::new());
    index = terrane_int_support::Int::from(0_i128);
    {
        let __terrane_list_append_0 = values.make_unique();
        while index < terrane_int_support::Int::from(encoded.len() as i128) {
            {
                let __terrane_collection_argument_0 = NativeString::terrane_construct(
                    __terrane_raised(
                        {
                            let __terrane_index = __terrane_raised(
                                terrane_collection_support::index_from_int(&index.clone()),
                                748 /* terrane-site: core/process.trn:67:57-67:62 */,
                            );
                            encoded
                                .get(__terrane_index)
                                .cloned()
                                .ok_or_else(|| terrane_collection_support::IndexError::from_usize(
                                    __terrane_index,
                                ))
                        },
                        749 /* terrane-site: core/process.trn:67:49-67:63 */,
                    ),
                );
                __terrane_list_append_0.push(__terrane_collection_argument_0);
            };
            index = &index + &terrane_int_support::Int::from(1_i128);
        }
    }
    return values;
}
pub fn environment() -> terrane_collection_support::List<EnvironmentEntry> {
    let encoded: Vec<String>;
    let mut values: terrane_collection_support::List<EnvironmentEntry>;
    let mut index: terrane_int_support::Int;
    let mut name: NativeString;
    let mut value: NativeString;
    encoded = terrane_environment_entries();
    values = terrane_collection_support::List::<EnvironmentEntry>::new(Vec::new());
    index = terrane_int_support::Int::from(0_i128);
    {
        let __terrane_list_append_1 = values.make_unique();
        while &index + &terrane_int_support::Int::from(1_i128)
            < terrane_int_support::Int::from(encoded.len() as i128)
        {
            name = NativeString::terrane_construct(
                __terrane_raised(
                    {
                        let __terrane_index = __terrane_raised(
                            terrane_collection_support::index_from_int(&index.clone()),
                            750 /* terrane-site: core/process.trn:76:48-76:53 */,
                        );
                        encoded
                            .get(__terrane_index)
                            .cloned()
                            .ok_or_else(|| terrane_collection_support::IndexError::from_usize(
                                __terrane_index,
                            ))
                    },
                    751 /* terrane-site: core/process.trn:76:40-76:54 */,
                ),
            );
            value = NativeString::terrane_construct(
                __terrane_raised(
                    {
                        let __terrane_index = __terrane_raised(
                            terrane_collection_support::index_from_int(
                                &(&index + &terrane_int_support::Int::from(1_i128)),
                            ),
                            752 /* terrane-site: core/process.trn:77:49-77:58 */,
                        );
                        encoded
                            .get(__terrane_index)
                            .cloned()
                            .ok_or_else(|| terrane_collection_support::IndexError::from_usize(
                                __terrane_index,
                            ))
                    },
                    753 /* terrane-site: core/process.trn:77:41-77:59 */,
                ),
            );
            {
                let __terrane_collection_argument_0 = EnvironmentEntry::terrane_construct(
                    name,
                    value,
                );
                __terrane_list_append_1.push(__terrane_collection_argument_0);
            };
            index = &index + &terrane_int_support::Int::from(2_i128);
        }
    }
    return values;
}
#[derive(Clone)]
pub struct CliSchema {
    pub entries: terrane_collection_support::List<String>,
}
impl CliSchema {
    pub fn terrane_construct(
        declared: terrane_collection_support::List<String>,
    ) -> Self {
        let mut __terrane_constructed_value = Self {
            entries: terrane_collection_support::List::<String>::new(Vec::new()),
        };
        __terrane_constructed_value.construct(declared);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, declared: terrane_collection_support::List<String>) {
        {
            let __terrane_value: terrane_collection_support::List<String> = declared;
            self.entries = __terrane_value;
        }
    }
}
#[derive(Clone)]
pub struct CommandLine {
    pub flags: terrane_collection_support::List<String>,
    pub option_names: terrane_collection_support::List<String>,
    pub option_values: terrane_collection_support::List<NativeString>,
    pub positionals: terrane_collection_support::List<NativeString>,
    pub diagnostic_arguments: terrane_collection_support::List<terrane_int_support::Int>,
    pub diagnostic_messages: terrane_collection_support::List<String>,
}
impl CommandLine {
    pub fn terrane_construct() -> Self {
        Self {
            flags: terrane_collection_support::List::<String>::new(Vec::new()),
            option_names: terrane_collection_support::List::<String>::new(Vec::new()),
            option_values: terrane_collection_support::List::<
                NativeString,
            >::new(Vec::new()),
            positionals: terrane_collection_support::List::<
                NativeString,
            >::new(Vec::new()),
            diagnostic_arguments: terrane_collection_support::List::<
                terrane_int_support::Int,
            >::new(Vec::new()),
            diagnostic_messages: terrane_collection_support::List::<
                String,
            >::new(Vec::new()),
        }
    }
}
pub fn schema_has(schema: CliSchema, sought: String) -> bool {
    let mut entry: String;
    let __terrane_iterable_0 = schema.entries.clone();
    let mut __terrane_iterator_0 = terrane_collection_support::slice_iterator(
        __terrane_iterable_0.as_slice(),
    );
    loop {
        entry = match __terrane_iterator_0.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        if entry.as_str() == sought.as_str() {
            return true;
        }
    }
    return false;
}
pub fn parse_command_line(
    schema: CliSchema,
    supplied: terrane_collection_support::List<NativeString>,
) -> CommandLine {
    let mut flags: terrane_collection_support::List<String>;
    let mut option_names: terrane_collection_support::List<String>;
    let mut option_values: terrane_collection_support::List<NativeString>;
    let mut positionals: terrane_collection_support::List<NativeString>;
    let mut diagnostic_arguments: terrane_collection_support::List<
        terrane_int_support::Int,
    >;
    let mut diagnostic_messages: terrane_collection_support::List<String>;
    let mut index: terrane_int_support::Int;
    let mut argument: NativeString;
    let mut flag_entry: String;
    let mut value_entry: String;
    let mut result: CommandLine;
    flags = terrane_collection_support::List::<String>::new(Vec::new());
    option_names = terrane_collection_support::List::<String>::new(Vec::new());
    option_values = terrane_collection_support::List::<NativeString>::new(Vec::new());
    positionals = terrane_collection_support::List::<NativeString>::new(Vec::new());
    diagnostic_arguments = terrane_collection_support::List::<
        terrane_int_support::Int,
    >::new(Vec::new());
    diagnostic_messages = terrane_collection_support::List::<String>::new(Vec::new());
    index = terrane_int_support::Int::from(0_i128);
    {
        let __terrane_list_append_2 = diagnostic_arguments.make_unique();
        let __terrane_list_append_3 = diagnostic_messages.make_unique();
        let __terrane_list_append_4 = flags.make_unique();
        let __terrane_list_append_5 = option_names.make_unique();
        let __terrane_list_append_6 = option_values.make_unique();
        let __terrane_list_append_7 = positionals.make_unique();
        while index < terrane_int_support::Int::from(supplied.length()) {
            argument = {
                let __terrane_index = __terrane_raised(
                    terrane_collection_support::index_from_int(&index.clone()),
                    754 /* terrane-site: core/process.trn:112:29-112:34 */,
                );
                __terrane_raised(
                    supplied.get_or_error(__terrane_index),
                    755 /* terrane-site: core/process.trn:112:20-112:35 */,
                )
            };
            if !argument.is_text {
                {
                    let __terrane_collection_argument_0 = index.clone();
                    __terrane_list_append_2.push(__terrane_collection_argument_0);
                };
                {
                    let __terrane_collection_argument_0 = String::from(
                        "command-line option is not Unicode text",
                    );
                    __terrane_list_append_3.push(__terrane_collection_argument_0);
                };
            } else {
                flag_entry = {
                    let mut __terrane_text = String::with_capacity(5);
                    __terrane_text.push_str("flag:");
                    terrane_scalar_support::ScalarDisplay::write_scalar(
                        &argument.text,
                        &mut __terrane_text,
                    );
                    __terrane_text
                };
                value_entry = {
                    let mut __terrane_text = String::with_capacity(6);
                    __terrane_text.push_str("value:");
                    terrane_scalar_support::ScalarDisplay::write_scalar(
                        &argument.text,
                        &mut __terrane_text,
                    );
                    __terrane_text
                };
                if schema_has(schema.clone(), flag_entry) {
                    {
                        let __terrane_collection_argument_0 = argument.text.clone();
                        __terrane_list_append_4.push(__terrane_collection_argument_0);
                    };
                } else if schema_has(schema.clone(), value_entry) {
                    if &index + &terrane_int_support::Int::from(1_i128)
                        >= terrane_int_support::Int::from(supplied.length())
                    {
                        {
                            let __terrane_collection_argument_0 = index.clone();
                            __terrane_list_append_2
                                .push(__terrane_collection_argument_0);
                        };
                        {
                            let __terrane_collection_argument_0 = String::from(
                                "option requires a value",
                            );
                            __terrane_list_append_3
                                .push(__terrane_collection_argument_0);
                        };
                    } else {
                        {
                            let __terrane_collection_argument_0 = argument.text.clone();
                            __terrane_list_append_5
                                .push(__terrane_collection_argument_0);
                        };
                        {
                            let __terrane_collection_argument_0 = {
                                let __terrane_index = __terrane_raised(
                                    terrane_collection_support::index_from_int(
                                        &(&index + &terrane_int_support::Int::from(1_i128)),
                                    ),
                                    756 /* terrane-site: core/process.trn:127:52-127:61 */,
                                );
                                __terrane_raised(
                                    supplied.get_or_error(__terrane_index),
                                    757 /* terrane-site: core/process.trn:127:43-127:62 */,
                                )
                            };
                            __terrane_list_append_6
                                .push(__terrane_collection_argument_0);
                        };
                        index = &index + &terrane_int_support::Int::from(1_i128);
                    }
                } else if {
                    let __terrane_string_argument_0 = "--";
                    argument
                        .text
                        .starts_with(
                            std::convert::AsRef::<
                                str,
                            >::as_ref(&__terrane_string_argument_0),
                        )
                } {
                    {
                        let __terrane_collection_argument_0 = index.clone();
                        __terrane_list_append_2.push(__terrane_collection_argument_0);
                    };
                    {
                        let __terrane_collection_argument_0 = String::from(
                            "unknown option",
                        );
                        __terrane_list_append_3.push(__terrane_collection_argument_0);
                    };
                } else {
                    {
                        let __terrane_collection_argument_0 = argument;
                        __terrane_list_append_7.push(__terrane_collection_argument_0);
                    };
                }
            }
            index = &index + &terrane_int_support::Int::from(1_i128);
        }
    }
    result = CommandLine::terrane_construct();
    {
        let __terrane_value: terrane_collection_support::List<String> = flags;
        result.flags = __terrane_value;
    }
    {
        let __terrane_value: terrane_collection_support::List<String> = option_names;
        result.option_names = __terrane_value;
    }
    {
        let __terrane_value: terrane_collection_support::List<NativeString> = option_values;
        result.option_values = __terrane_value;
    }
    {
        let __terrane_value: terrane_collection_support::List<NativeString> = positionals;
        result.positionals = __terrane_value;
    }
    {
        let __terrane_value: terrane_collection_support::List<
            terrane_int_support::Int,
        > = diagnostic_arguments;
        result.diagnostic_arguments = __terrane_value;
    }
    {
        let __terrane_value: terrane_collection_support::List<String> = diagnostic_messages;
        result.diagnostic_messages = __terrane_value;
    }
    return result;
}
#[derive(Clone)]
pub struct ExitStatus {
    pub code: terrane_int_support::Int,
    pub valid: bool,
}
impl ExitStatus {
    pub fn terrane_construct() -> Self {
        Self {
            code: terrane_int_support::Int::from(0_i128),
            valid: true,
        }
    }
}
pub fn make_exit_status(requested: terrane_int_support::Int) -> ExitStatus {
    let mut result: ExitStatus;
    result = ExitStatus::terrane_construct();
    if requested < terrane_int_support::Int::from(0_i128)
        || requested > terrane_int_support::Int::from(255_i128)
    {
        {
            let __terrane_value: terrane_int_support::Int = terrane_int_support::Int::from(
                255_i128,
            );
            result.code = __terrane_value;
        }
        {
            let __terrane_value: bool = false;
            result.valid = __terrane_value;
        }
    } else {
        {
            let __terrane_value: terrane_int_support::Int = requested.clone();
            result.code = __terrane_value;
        }
    }
    return result;
}
pub fn exit(status: ExitStatus) {
    terrane_process_exit(status.code.clone());
}
pub fn native_text(value: String) -> NativeString {
    let encoded: String;
    encoded = terrane_platform_value_from_text(&value);
    return NativeString::terrane_construct(encoded);
}
pub fn native_raw(value: Vec<u8>) -> NativeString {
    let encoded: String;
    encoded = terrane_platform_value_from_bytes(&value);
    return NativeString::terrane_construct(encoded);
}
pub fn native_text_value(value: NativeString) -> Option<String> {
    if value.is_text {
        return Some(value.text.clone());
    }
    return None;
}
pub fn native_raw_value(value: NativeString) -> Vec<u8> {
    return value.raw.clone();
}
pub fn environment_pair(key: NativeString, item: NativeString) -> EnvironmentEntry {
    return EnvironmentEntry::terrane_construct(key, item);
}
pub fn encode_native_string(value: NativeString) -> String {
    if value.is_text {
        return terrane_platform_value_from_text(&value.text);
    }
    return terrane_platform_value_from_bytes(&value.raw);
}
// Source: core/time.trn
// Namespace: core/time
#[derive(Clone)]
pub struct InvalidDuration {
    pub message: String,
}
impl InvalidDuration {
    pub fn terrane_construct() -> Self {
        Self {
            message: String::from("duration must be exact and non-negative"),
        }
    }
    pub fn render(&self) -> String {
        return self.message.clone();
    }
}
#[derive(Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct DurationSubtraction {
    pub total_nanoseconds: terrane_int_support::Int,
}
impl DurationSubtraction {
    pub fn terrane_construct(total: terrane_int_support::Int) -> Self {
        let mut __terrane_constructed_value = Self {
            total_nanoseconds: terrane_int_support::Int::from(0_i128),
        };
        __terrane_constructed_value.construct(total);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, total: terrane_int_support::Int) {
        {
            let __terrane_value: terrane_int_support::Int = total.clone();
            self.total_nanoseconds = __terrane_value;
        }
    }
    pub fn checked(&self, other: Duration) -> Option<Duration> {
        let difference: terrane_int_support::Int;
        if self.total_nanoseconds.clone() < other.total_nanoseconds.clone() {
            return None;
        }
        difference = self.total_nanoseconds.clone() - other.total_nanoseconds.clone();
        return Some(
            Duration::terrane_construct(
                terrane_platform_time_div(&difference, 1000000000.clone()),
                terrane_platform_time_mod(&difference, 1000000000.clone()),
            ),
        );
    }
}
#[derive(Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Duration {
    pub seconds: terrane_int_support::Int,
    pub nanoseconds: terrane_int_support::Int,
    pub total_nanoseconds: terrane_int_support::Int,
    pub subtract: DurationSubtraction,
}
impl Duration {
    pub fn terrane_construct(
        whole_seconds: terrane_int_support::Int,
        fractional_nanoseconds: terrane_int_support::Int,
    ) -> Self {
        let mut __terrane_constructed_value = Self {
            seconds: terrane_int_support::Int::from(0_i128),
            nanoseconds: terrane_int_support::Int::from(0_i128),
            total_nanoseconds: terrane_int_support::Int::from(0_i128),
            subtract: DurationSubtraction::terrane_construct(
                terrane_int_support::Int::from(0_i128),
            ),
        };
        __terrane_constructed_value.construct(whole_seconds, fractional_nanoseconds);
        __terrane_constructed_value
    }
    pub fn construct(
        &mut self,
        whole_seconds: terrane_int_support::Int,
        fractional_nanoseconds: terrane_int_support::Int,
    ) {
        {
            let __terrane_value: terrane_int_support::Int = whole_seconds.clone();
            self.seconds = __terrane_value;
        }
        {
            let __terrane_value: terrane_int_support::Int = fractional_nanoseconds
                .clone();
            self.nanoseconds = __terrane_value;
        }
        {
            let __terrane_value: terrane_int_support::Int = &(&whole_seconds
                * &terrane_int_support::Int::from(1000000000_i128))
                + &fractional_nanoseconds;
            self.total_nanoseconds = __terrane_value;
        }
        {
            let __terrane_value: DurationSubtraction = DurationSubtraction::terrane_construct(
                self.total_nanoseconds.clone(),
            );
            self.subtract = __terrane_value;
        }
    }
    pub fn add(&self, other: Duration) -> Duration {
        let fractional: terrane_int_support::Int;
        fractional = self.nanoseconds.clone() + other.nanoseconds.clone();
        return Duration::terrane_construct(
            self.seconds.clone() + other.seconds.clone()
                + terrane_platform_time_div(&fractional, 1000000000.clone()),
            terrane_platform_time_mod(&fractional, 1000000000.clone()),
        );
    }
    pub fn multiply(
        &self,
        multiplier: terrane_int_support::Int,
    ) -> Result<Duration, TerraneError> {
        let total: terrane_int_support::Int;
        if multiplier < terrane_int_support::Int::from(0_i128) {
            return Err({
                let value = InvalidDuration::terrane_construct();
                let rendered = value.render();
                let original = &value.message;
                let (message, rendered) = if &rendered == original {
                    (rendered, None)
                } else {
                    (original.clone(), Some(rendered))
                };
                TerraneError::raised_with_rendered_message(
                    TerraneErrorKind::Custom(DescriptorId(11)),
                    message,
                    rendered,
                    758 /* terrane-site: core/time.trn:62:13-62:45 */,
                )
            });
        }
        total = &self.total_nanoseconds.clone() * &multiplier;
        return Ok(
            Duration::terrane_construct(
                terrane_platform_time_div(&total, 1000000000.clone()),
                terrane_platform_time_mod(&total, 1000000000.clone()),
            ),
        );
    }
    pub fn terrane_static_seconds(
        value: terrane_int_support::Int,
    ) -> Result<Duration, TerraneError> {
        if value < terrane_int_support::Int::from(0_i128) {
            return Err({
                let value = InvalidDuration::terrane_construct();
                let rendered = value.render();
                let original = &value.message;
                let (message, rendered) = if &rendered == original {
                    (rendered, None)
                } else {
                    (original.clone(), Some(rendered))
                };
                TerraneError::raised_with_rendered_message(
                    TerraneErrorKind::Custom(DescriptorId(11)),
                    message,
                    rendered,
                    759 /* terrane-site: core/time.trn:38:13-38:45 */,
                )
            });
        }
        return Ok(
            Duration::terrane_construct(
                value.clone(),
                terrane_int_support::Int::from(0_i128),
            ),
        );
    }
    pub fn terrane_static_milliseconds(
        value: terrane_int_support::Int,
    ) -> Result<Duration, TerraneError> {
        if value < terrane_int_support::Int::from(0_i128) {
            return Err({
                let value = InvalidDuration::terrane_construct();
                let rendered = value.render();
                let original = &value.message;
                let (message, rendered) = if &rendered == original {
                    (rendered, None)
                } else {
                    (original.clone(), Some(rendered))
                };
                TerraneError::raised_with_rendered_message(
                    TerraneErrorKind::Custom(DescriptorId(11)),
                    message,
                    rendered,
                    760 /* terrane-site: core/time.trn:43:13-43:45 */,
                )
            });
        }
        return Ok(
            Duration::terrane_construct(
                terrane_platform_time_div(&value, 1000.clone()),
                terrane_platform_time_mod(&value, 1000.clone())
                    * terrane_int_support::Int::from(1000000_i128),
            ),
        );
    }
    pub fn terrane_static_microseconds(
        value: terrane_int_support::Int,
    ) -> Result<Duration, TerraneError> {
        if value < terrane_int_support::Int::from(0_i128) {
            return Err({
                let value = InvalidDuration::terrane_construct();
                let rendered = value.render();
                let original = &value.message;
                let (message, rendered) = if &rendered == original {
                    (rendered, None)
                } else {
                    (original.clone(), Some(rendered))
                };
                TerraneError::raised_with_rendered_message(
                    TerraneErrorKind::Custom(DescriptorId(11)),
                    message,
                    rendered,
                    761 /* terrane-site: core/time.trn:48:13-48:45 */,
                )
            });
        }
        return Ok(
            Duration::terrane_construct(
                terrane_platform_time_div(&value, 1000000.clone()),
                terrane_platform_time_mod(&value, 1000000.clone())
                    * terrane_int_support::Int::from(1000_i128),
            ),
        );
    }
    pub fn terrane_static_nanoseconds(
        value: terrane_int_support::Int,
    ) -> Result<Duration, TerraneError> {
        if value < terrane_int_support::Int::from(0_i128) {
            return Err({
                let value = InvalidDuration::terrane_construct();
                let rendered = value.render();
                let original = &value.message;
                let (message, rendered) = if &rendered == original {
                    (rendered, None)
                } else {
                    (original.clone(), Some(rendered))
                };
                TerraneError::raised_with_rendered_message(
                    TerraneErrorKind::Custom(DescriptorId(11)),
                    message,
                    rendered,
                    762 /* terrane-site: core/time.trn:53:13-53:45 */,
                )
            });
        }
        return Ok(
            Duration::terrane_construct(
                terrane_platform_time_div(&value, 1000000000.clone()),
                terrane_platform_time_mod(&value, 1000000000.clone()),
            ),
        );
    }
}
#[derive(Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct MonotonicInstant {
    pub domain: terrane_int_support::Int,
    pub elapsed_nanoseconds: terrane_int_support::Int,
}
impl MonotonicInstant {
    pub fn terrane_construct(
        runtime_domain: terrane_int_support::Int,
        elapsed: terrane_int_support::Int,
    ) -> Self {
        let mut __terrane_constructed_value = Self {
            domain: terrane_int_support::Int::from(0_i128),
            elapsed_nanoseconds: terrane_int_support::Int::from(0_i128),
        };
        __terrane_constructed_value.construct(runtime_domain, elapsed);
        __terrane_constructed_value
    }
    pub fn construct(
        &mut self,
        runtime_domain: terrane_int_support::Int,
        elapsed: terrane_int_support::Int,
    ) {
        {
            let __terrane_value: terrane_int_support::Int = runtime_domain.clone();
            self.domain = __terrane_value;
        }
        {
            let __terrane_value: terrane_int_support::Int = elapsed.clone();
            self.elapsed_nanoseconds = __terrane_value;
        }
    }
    pub fn duration_until(
        &self,
        later: &MonotonicInstant,
    ) -> Result<Duration, TerraneError> {
        let elapsed: terrane_int_support::Int;
        if self.domain.clone()
            != {
                let __terrane_snapshot = later.domain.clone();
                __terrane_snapshot
            }
            || {
                let __terrane_snapshot = later.elapsed_nanoseconds.clone();
                __terrane_snapshot
            } < self.elapsed_nanoseconds.clone()
        {
            return Err({
                let value = InvalidDuration::terrane_construct();
                let rendered = value.render();
                let original = &value.message;
                let (message, rendered) = if &rendered == original {
                    (rendered, None)
                } else {
                    (original.clone(), Some(rendered))
                };
                TerraneError::raised_with_rendered_message(
                    TerraneErrorKind::Custom(DescriptorId(11)),
                    message,
                    rendered,
                    763 /* terrane-site: core/time.trn:76:13-76:45 */,
                )
            });
        }
        elapsed = {
            let __terrane_snapshot = later.elapsed_nanoseconds.clone();
            __terrane_snapshot
        } - self.elapsed_nanoseconds.clone();
        return Ok(
            Duration::terrane_construct(
                terrane_platform_time_div(&elapsed, 1000000000.clone()),
                terrane_platform_time_mod(&elapsed, 1000000000.clone()),
            ),
        );
    }
}
#[derive(Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Instant {
    pub unix_seconds: terrane_int_support::Int,
    pub nanoseconds: terrane_int_support::Int,
}
impl Instant {
    pub fn terrane_construct(
        seconds: terrane_int_support::Int,
        fractional_nanoseconds: terrane_int_support::Int,
    ) -> Self {
        let mut __terrane_constructed_value = Self {
            unix_seconds: terrane_int_support::Int::from(0_i128),
            nanoseconds: terrane_int_support::Int::from(0_i128),
        };
        __terrane_constructed_value.construct(seconds, fractional_nanoseconds);
        __terrane_constructed_value
    }
    pub fn construct(
        &mut self,
        seconds: terrane_int_support::Int,
        fractional_nanoseconds: terrane_int_support::Int,
    ) {
        {
            let __terrane_value: terrane_int_support::Int = seconds.clone();
            self.unix_seconds = __terrane_value;
        }
        {
            let __terrane_value: terrane_int_support::Int = fractional_nanoseconds
                .clone();
            self.nanoseconds = __terrane_value;
        }
    }
}
#[derive(Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Deadline {
    pub expires_at: MonotonicInstant,
}
impl Deadline {
    pub fn terrane_construct(target: MonotonicInstant) -> Self {
        let mut __terrane_constructed_value = Self {
            expires_at: MonotonicInstant::terrane_construct(
                terrane_int_support::Int::from(0_i128),
                terrane_int_support::Int::from(0_i128),
            ),
        };
        __terrane_constructed_value.construct(target);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, target: MonotonicInstant) {
        {
            let __terrane_value: MonotonicInstant = target;
            self.expires_at = __terrane_value;
        }
    }
    pub fn remaining(&self) -> Option<Duration> {
        let now: MonotonicInstant;
        let elapsed: terrane_int_support::Int;
        now = Clock::terrane_static_monotonic();
        if self.expires_at.elapsed_nanoseconds.clone() <= now.elapsed_nanoseconds.clone()
        {
            return None;
        }
        elapsed = self.expires_at.elapsed_nanoseconds.clone()
            - now.elapsed_nanoseconds.clone();
        return Some(
            Duration::terrane_construct(
                terrane_platform_time_div(&elapsed, 1000000000.clone()),
                terrane_platform_time_mod(&elapsed, 1000000000.clone()),
            ),
        );
    }
    pub fn expired(&self) -> bool {
        return self.remaining().is_none();
    }
    pub fn terrane_static_at(
        target: MonotonicInstant,
    ) -> Result<Deadline, TerraneError> {
        if target.domain.clone() != terrane_platform_time_domain() {
            return Err({
                let value = InvalidDuration::terrane_construct();
                let rendered = value.render();
                let original = &value.message;
                let (message, rendered) = if &rendered == original {
                    (rendered, None)
                } else {
                    (original.clone(), Some(rendered))
                };
                TerraneError::raised_with_rendered_message(
                    TerraneErrorKind::Custom(DescriptorId(11)),
                    message,
                    rendered,
                    764 /* terrane-site: core/time.trn:105:13-105:45 */,
                )
            });
        }
        return Ok(Deadline::terrane_construct(target));
    }
}
pub fn discard_none(value: ()) {
    let _ = &value;
    return ();
}
#[derive(Clone)]
pub struct Tick {
    pub scheduled: MonotonicInstant,
    pub observed: MonotonicInstant,
    pub count: terrane_int_support::Int,
}
impl Tick {
    pub fn terrane_construct(
        scheduled_at: MonotonicInstant,
        observed_at: MonotonicInstant,
        expirations: terrane_int_support::Int,
    ) -> Self {
        let mut __terrane_constructed_value = Self {
            scheduled: MonotonicInstant::terrane_construct(
                terrane_int_support::Int::from(0_i128),
                terrane_int_support::Int::from(0_i128),
            ),
            observed: MonotonicInstant::terrane_construct(
                terrane_int_support::Int::from(0_i128),
                terrane_int_support::Int::from(0_i128),
            ),
            count: terrane_int_support::Int::from(0_i128),
        };
        __terrane_constructed_value.construct(scheduled_at, observed_at, expirations);
        __terrane_constructed_value
    }
    pub fn construct(
        &mut self,
        scheduled_at: MonotonicInstant,
        observed_at: MonotonicInstant,
        expirations: terrane_int_support::Int,
    ) {
        {
            let __terrane_value: MonotonicInstant = scheduled_at;
            self.scheduled = __terrane_value;
        }
        {
            let __terrane_value: MonotonicInstant = observed_at;
            self.observed = __terrane_value;
        }
        {
            let __terrane_value: terrane_int_support::Int = expirations.clone();
            self.count = __terrane_value;
        }
    }
}
#[derive(Clone)]
pub struct Ticker {
    __terrane_constructed: bool,
    __terrane_lifetime: std::sync::Arc<()>,
    pub anchor: MonotonicInstant,
    pub period: Duration,
    pub next_index: terrane_int_support::Int,
}
impl Ticker {
    pub fn terrane_construct(interval: Duration) -> Self {
        let mut __terrane_constructed_value = Self {
            __terrane_constructed: false,
            anchor: MonotonicInstant::terrane_construct(
                terrane_int_support::Int::from(0_i128),
                terrane_int_support::Int::from(0_i128),
            ),
            period: Duration::terrane_construct(
                terrane_int_support::Int::from(0_i128),
                terrane_int_support::Int::from(0_i128),
            ),
            next_index: terrane_int_support::Int::from(1_i128),
            __terrane_lifetime: std::sync::Arc::new(()),
        };
        __terrane_constructed_value.construct(interval);
        __terrane_constructed_value.__terrane_constructed = true;
        __terrane_constructed_value
    }
    pub fn terrane_separate(&self) -> Self {
        let mut value = self.clone();
        value.__terrane_lifetime = std::sync::Arc::new(());
        value
    }
    pub fn construct(&mut self, interval: Duration) {
        {
            let __terrane_value: MonotonicInstant = Clock::terrane_static_monotonic();
            self.anchor = __terrane_value;
        }
        {
            let __terrane_value: Duration = interval;
            self.period = __terrane_value;
        }
    }
    pub async fn next(&mut self) -> Tick {
        let period_total: terrane_int_support::Int;
        let scheduled_nanoseconds: terrane_int_support::Int;
        let observed: MonotonicInstant;
        let elapsed: terrane_int_support::Int;
        let mut observed_index: terrane_int_support::Int;
        let count: terrane_int_support::Int;
        let delivered: MonotonicInstant;
        period_total = self.period.total_nanoseconds.clone();
        scheduled_nanoseconds = self.anchor.elapsed_nanoseconds.clone()
            + period_total.clone() * self.next_index.clone();
        discard_none(
            __terrane_await(terrane_platform_time_sleep_until(scheduled_nanoseconds))
                .await,
        );
        observed = Clock::terrane_static_monotonic();
        elapsed = observed.elapsed_nanoseconds.clone()
            - self.anchor.elapsed_nanoseconds.clone();
        observed_index = terrane_platform_time_div(&elapsed, period_total.clone());
        if observed_index < self.next_index.clone() {
            observed_index = self.next_index.clone();
        }
        count = observed_index.clone() - self.next_index.clone()
            + terrane_int_support::Int::from(1_i128);
        delivered = MonotonicInstant::terrane_construct(
            self.anchor.domain.clone(),
            self.anchor.elapsed_nanoseconds.clone() + &period_total * &observed_index,
        );
        {
            let __terrane_value: terrane_int_support::Int = &observed_index
                + &terrane_int_support::Int::from(1_i128);
            self.next_index = __terrane_value;
        }
        return Tick::terrane_construct(delivered, observed, count.clone());
    }
    pub async fn __terrane_shared_async_next(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
    ) -> Tick {
        let period_total: terrane_int_support::Int;
        let scheduled_nanoseconds: terrane_int_support::Int;
        let observed: MonotonicInstant;
        let elapsed: terrane_int_support::Int;
        let mut observed_index: terrane_int_support::Int;
        let count: terrane_int_support::Int;
        let delivered: MonotonicInstant;
        period_total = {
            let __terrane_snapshot = __terrane_shared_handle
                .lock()
                .expect("shared async receiver lock poisoned")
                .period
                .clone();
            __terrane_snapshot
        }
            .total_nanoseconds
            .clone();
        scheduled_nanoseconds = {
            let __terrane_snapshot = __terrane_shared_handle
                .lock()
                .expect("shared async receiver lock poisoned")
                .anchor
                .clone();
            __terrane_snapshot
        }
            .elapsed_nanoseconds
            .clone()
            + period_total.clone()
                * {
                    let __terrane_snapshot = __terrane_shared_handle
                        .lock()
                        .expect("shared async receiver lock poisoned")
                        .next_index
                        .clone();
                    __terrane_snapshot
                };
        discard_none(
            __terrane_await(terrane_platform_time_sleep_until(scheduled_nanoseconds))
                .await,
        );
        observed = Clock::terrane_static_monotonic();
        elapsed = observed.elapsed_nanoseconds.clone()
            - {
                let __terrane_snapshot = __terrane_shared_handle
                    .lock()
                    .expect("shared async receiver lock poisoned")
                    .anchor
                    .clone();
                __terrane_snapshot
            }
                .elapsed_nanoseconds
                .clone();
        observed_index = terrane_platform_time_div(&elapsed, period_total.clone());
        if observed_index
            < {
                let __terrane_snapshot = __terrane_shared_handle
                    .lock()
                    .expect("shared async receiver lock poisoned")
                    .next_index
                    .clone();
                __terrane_snapshot
            }
        {
            observed_index = {
                let __terrane_snapshot = __terrane_shared_handle
                    .lock()
                    .expect("shared async receiver lock poisoned")
                    .next_index
                    .clone();
                __terrane_snapshot
            };
        }
        count = observed_index.clone()
            - {
                let __terrane_snapshot = __terrane_shared_handle
                    .lock()
                    .expect("shared async receiver lock poisoned")
                    .next_index
                    .clone();
                __terrane_snapshot
            } + terrane_int_support::Int::from(1_i128);
        delivered = MonotonicInstant::terrane_construct(
            {
                let __terrane_snapshot = __terrane_shared_handle
                    .lock()
                    .expect("shared async receiver lock poisoned")
                    .anchor
                    .clone();
                __terrane_snapshot
            }
                .domain
                .clone(),
            {
                let __terrane_snapshot = __terrane_shared_handle
                    .lock()
                    .expect("shared async receiver lock poisoned")
                    .anchor
                    .clone();
                __terrane_snapshot
            }
                .elapsed_nanoseconds
                .clone() + &period_total * &observed_index,
        );
        {
            let __terrane_value: terrane_int_support::Int = &observed_index
                + &terrane_int_support::Int::from(1_i128);
            __terrane_shared_handle
                .lock()
                .expect("shared async receiver lock poisoned")
                .next_index = __terrane_value;
        }
        return Tick::terrane_construct(delivered, observed, count.clone());
    }
    pub fn destruct(&mut self) {
        discard_none(());
    }
}
impl Drop for Ticker {
    fn drop(&mut self) {
        if !self.__terrane_constructed {
            return;
        }
        if std::sync::Arc::strong_count(&self.__terrane_lifetime) != 1 {
            return;
        }
        self.destruct();
    }
}
#[derive(Clone)]
pub struct Clock {}
impl Clock {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn terrane_static_wall() -> Instant {
        let raw: TerranePlatformResult;
        raw = terrane_platform_time_wall();
        return Instant::terrane_construct(
            terrane_platform_time_wall_seconds(&raw),
            terrane_platform_time_wall_nanoseconds(&raw),
        );
    }
    pub fn terrane_static_monotonic() -> MonotonicInstant {
        return MonotonicInstant::terrane_construct(
            terrane_platform_time_domain(),
            terrane_platform_time_monotonic(),
        );
    }
    pub async fn terrane_static_sleep(elapsed: Duration) {
        let target: terrane_int_support::Int;
        target = terrane_platform_time_monotonic() + elapsed.total_nanoseconds.clone();
        return __terrane_await(terrane_platform_time_sleep_until(target)).await;
    }
    pub async fn terrane_static_sleep_until(
        target: MonotonicInstant,
    ) -> Result<(), TerraneError> {
        if target.domain.clone() != terrane_platform_time_domain() {
            return Err({
                let value = InvalidDuration::terrane_construct();
                let rendered = value.render();
                let original = &value.message;
                let (message, rendered) = if &rendered == original {
                    (rendered, None)
                } else {
                    (original.clone(), Some(rendered))
                };
                TerraneError::raised_with_rendered_message(
                    TerraneErrorKind::Custom(DescriptorId(11)),
                    message,
                    rendered,
                    765 /* terrane-site: core/time.trn:161:13-161:45 */,
                )
            });
        }
        return Ok(
            __terrane_await(
                    terrane_platform_time_sleep_until(target.elapsed_nanoseconds),
                )
                .await,
        );
    }
    pub fn terrane_static_deadline(elapsed: Duration) -> Deadline {
        let now: MonotonicInstant;
        let target: MonotonicInstant;
        now = Clock::terrane_static_monotonic();
        target = MonotonicInstant::terrane_construct(
            now.domain.clone(),
            now.elapsed_nanoseconds.clone() + elapsed.total_nanoseconds.clone(),
        );
        return Deadline::terrane_construct(target);
    }
    pub fn terrane_static_interval(period: Duration) -> Result<Ticker, TerraneError> {
        if period.total_nanoseconds.clone() == terrane_int_support::Int::from(0_i128) {
            return Err({
                let value = InvalidDuration::terrane_construct();
                let rendered = value.render();
                let original = &value.message;
                let (message, rendered) = if &rendered == original {
                    (rendered, None)
                } else {
                    (original.clone(), Some(rendered))
                };
                TerraneError::raised_with_rendered_message(
                    TerraneErrorKind::Custom(DescriptorId(11)),
                    message,
                    rendered,
                    766 /* terrane-site: core/time.trn:172:13-172:45 */,
                )
            });
        }
        return Ok(Ticker::terrane_construct(period));
    }
}
