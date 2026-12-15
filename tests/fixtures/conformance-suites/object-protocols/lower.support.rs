// Vendored support crates: terrane-int-support, terrane-collection-support, terrane-scalar-support, terrane-string-support, terrane-stream-abi, terrane-platform-support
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
mod __terrane_error_registry {
    #[allow(dead_code, reason = "custom descriptors are absent from some programs")]
    pub static DESCRIPTORS: [&str; 4] = [
        "/captured-specialized-throws::problem",
        "/dispatch-slot-generic-error::parse-failure",
        "/dispatch-slot-throwable-bound::issue",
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
    pub static FILES: [&str; 32] = [
        "tests/integration/authored-generic-partial-construction/case.trn",
        "tests/integration/bounded-borrowed-collections/case.trn",
        "tests/integration/bounded-interface-receiver-modes/case.trn",
        "tests/integration/captured-specialized-throws/case.trn",
        "tests/integration/class-field-metadata/case.trn",
        "tests/integration/codec-class-methods/case.trn",
        "tests/integration/collection-generic-keys-and-get/case.trn",
        "tests/integration/completion-finally-loop-break/case.trn",
        "tests/integration/completion-finally-loop-repeat/case.trn",
        "tests/integration/completion-finally-nested-post-read/case.trn",
        "tests/integration/completion-finally-post-read/case.trn",
        "tests/integration/direct-async-method-loans/case.trn",
        "tests/integration/dispatch-slot-effects/case.trn",
        "tests/integration/dispatch-slot-generic-error/case.trn",
        "tests/integration/dispatch-slot-throwable-bound/case.trn",
        "tests/integration/generic-conditional-clone-and-inherited-interface/case.trn",
        "tests/integration/generic-index-borrow-controls/case.trn",
        "tests/integration/implicit-class-field-defaults/case.trn",
        "tests/integration/incomplete-construction-destructor/case.trn",
        "tests/integration/inherited-interface-bounded-dispatch/case.trn",
        "tests/integration/inherited-shared-field-writes/case.trn",
        "tests/integration/interface-throwing-dispatch/case.trn",
        "tests/integration/named-instance-receiver/case.trn",
        "tests/integration/nested-trait-loan-storage/case.trn",
        "tests/integration/object-field-owned-snapshot/case.trn",
        "tests/integration/resource-owning-collections/case.trn",
        "tests/integration/shared-object-field-comparisons/case.trn",
        "tests/integration/source-finally-only-rewrite/case.trn",
        "tests/integration/trait-field-defaults/case.trn",
        "tests/integration/trait-user-slot-effects/case.trn",
        "core/streams.trn",
        "core/time.trn",
    ];
    pub static FUNCTIONS: [&str; 73] = [
        "/authored-generic-partial-construction::construct",
        "/authored-generic-partial-construction::test-scenario",
        "/bounded-borrowed-collections::observe-map",
        "/bounded-borrowed-collections::observe-unordered",
        "/bounded-interface-receiver-modes::observe",
        "/captured-specialized-throws::decode",
        "/captured-specialized-throws::divide",
        "/captured-specialized-throws::forward",
        "/captured-specialized-throws::forward-later",
        "/captured-specialized-throws::test-scenario",
        "/class-field-metadata::test-scenario",
        "/codec-class-methods::test-scenario",
        "/collection-generic-keys-and-get::test-scenario",
        "/completion-finally-loop-break::eat",
        "/completion-finally-loop-break::test-scenario",
        "/completion-finally-loop-repeat::eat",
        "/completion-finally-nested-post-read::eat",
        "/completion-finally-nested-post-read::test-scenario",
        "/completion-finally-post-read::eat",
        "/completion-finally-post-read::test-scenario",
        "/direct-async-method-loans::invoke",
        "/direct-async-method-loans::test-scenario",
        "/dispatch-slot-effects::divide-value",
        "/dispatch-slot-effects::divide-later",
        "/dispatch-slot-effects::invoke",
        "/dispatch-slot-effects::test-scenario",
        "/dispatch-slot-generic-error::parse-value",
        "/dispatch-slot-generic-error::parse-direct",
        "/dispatch-slot-generic-error::parse-inherited",
        "/dispatch-slot-generic-error::test-scenario",
        "/dispatch-slot-throwable-bound::parse-value",
        "/dispatch-slot-throwable-bound::test-scenario",
        "/generic-conditional-clone-and-inherited-interface::test-scenario",
        "/generic-index-borrow-controls::first",
        "/generic-index-borrow-controls::borrowed-first",
        "/implicit-class-field-defaults::test-scenario",
        "/incomplete-construction-destructor::construct",
        "/incomplete-construction-destructor::destruct",
        "/incomplete-construction-destructor::succeed",
        "/incomplete-construction-destructor::test-scenario",
        "/inherited-interface-bounded-dispatch::inspect",
        "/inherited-shared-field-writes::test-scenario",
        "/interface-throwing-dispatch::quotient",
        "/interface-throwing-dispatch::test-scenario",
        "/named-instance-receiver::test-scenario",
        "/nested-trait-loan-storage::test-scenario",
        "/object-field-owned-snapshot::test-scenario",
        "/resource-owning-collections::remove-items",
        "/resource-owning-collections::remove-copyable",
        "/resource-owning-collections::remove-unordered-map",
        "/resource-owning-collections::test-scenario",
        "/shared-object-field-comparisons",
        "/shared-object-field-comparisons::replace",
        "/shared-object-field-comparisons::test-scenario",
        "/source-finally-only-rewrite::eat",
        "/source-finally-only-rewrite::test-scenario",
        "/trait-field-defaults::test-scenario",
        "/trait-user-slot-effects::decode",
        "/trait-user-slot-effects::invoke",
        "/trait-user-slot-effects::test-scenario",
        "/core/streams::read",
        "/core/streams::read-exact",
        "/core/streams::read-all",
        "/core/streams::read-async",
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
    pub static SITES: [Site; 187] = [
        /* terrane-site-row: site 0: /authored-generic-partial-construction::construct (tests/integration/authored-generic-partial-construction/case.trn:19:13-19:33) */
        { Site { function: 0, file: 0, line: 19, column: 13, end_line: 19, end_column: 33 } },
        /* terrane-site-row: site 1: /authored-generic-partial-construction::test-scenario (tests/integration/authored-generic-partial-construction/case.trn:33:17-33:61) */
        { Site { function: 1, file: 0, line: 33, column: 17, end_line: 33, end_column: 61 } },
        /* terrane-site-row: site 2: /bounded-borrowed-collections::observe-map (tests/integration/bounded-borrowed-collections/case.trn:16:12-16:26) */
        { Site { function: 2, file: 1, line: 16, column: 12, end_line: 16, end_column: 26 } },
        /* terrane-site-row: site 3: /bounded-borrowed-collections::observe-unordered (tests/integration/bounded-borrowed-collections/case.trn:18:12-18:26) */
        { Site { function: 3, file: 1, line: 18, column: 12, end_line: 18, end_column: 26 } },
        /* terrane-site-row: site 4: /bounded-interface-receiver-modes::observe (tests/integration/bounded-interface-receiver-modes/case.trn:24:19-24:20) */
        { Site { function: 4, file: 2, line: 24, column: 19, end_line: 24, end_column: 20 } },
        /* terrane-site-row: site 5: /bounded-interface-receiver-modes::observe (tests/integration/bounded-interface-receiver-modes/case.trn:24:12-24:21) */
        { Site { function: 4, file: 2, line: 24, column: 12, end_line: 24, end_column: 21 } },
        /* terrane-site-row: site 6: /captured-specialized-throws::decode (tests/integration/captured-specialized-throws/case.trn:19:9-19:40) */
        { Site { function: 5, file: 3, line: 19, column: 9, end_line: 19, end_column: 40 } },
        /* terrane-site-row: site 7: /captured-specialized-throws::divide (tests/integration/captured-specialized-throws/case.trn:21:16-21:26) */
        { Site { function: 6, file: 3, line: 21, column: 16, end_line: 21, end_column: 26 } },
        /* terrane-site-row: site 8: /captured-specialized-throws::forward (tests/integration/captured-specialized-throws/case.trn:27:17-27:29) */
        { Site { function: 7, file: 3, line: 27, column: 17, end_line: 27, end_column: 29 } },
        /* terrane-site-row: site 9: /captured-specialized-throws::forward (tests/integration/captured-specialized-throws/case.trn:30:9-30:14) */
        { Site { function: 7, file: 3, line: 30, column: 9, end_line: 30, end_column: 14 } },
        /* terrane-site-row: site 10: /captured-specialized-throws::forward-later (tests/integration/captured-specialized-throws/case.trn:35:18-35:22) */
        { Site { function: 8, file: 3, line: 35, column: 18, end_line: 35, end_column: 22 } },
        /* terrane-site-row: site 11: /captured-specialized-throws::test-scenario (tests/integration/captured-specialized-throws/case.trn:40:17-40:32) */
        { Site { function: 9, file: 3, line: 40, column: 17, end_line: 40, end_column: 32 } },
        /* terrane-site-row: site 12: /captured-specialized-throws::test-scenario (tests/integration/captured-specialized-throws/case.trn:45:23-45:44) */
        { Site { function: 9, file: 3, line: 45, column: 23, end_line: 45, end_column: 44 } },
        /* terrane-site-row: site 13: /captured-specialized-throws::test-scenario (tests/integration/captured-specialized-throws/case.trn:45:22-45:45) */
        { Site { function: 9, file: 3, line: 45, column: 22, end_line: 45, end_column: 45 } },
        /* terrane-site-row: site 14: /class-field-metadata::test-scenario (tests/integration/class-field-metadata/case.trn:12:35-12:36) */
        { Site { function: 10, file: 4, line: 12, column: 35, end_line: 12, end_column: 36 } },
        /* terrane-site-row: site 15: /class-field-metadata::test-scenario (tests/integration/class-field-metadata/case.trn:12:12-12:37) */
        { Site { function: 10, file: 4, line: 12, column: 12, end_line: 12, end_column: 37 } },
        /* terrane-site-row: site 16: /class-field-metadata::test-scenario (tests/integration/class-field-metadata/case.trn:12:76-12:77) */
        { Site { function: 10, file: 4, line: 12, column: 76, end_line: 12, end_column: 77 } },
        /* terrane-site-row: site 17: /class-field-metadata::test-scenario (tests/integration/class-field-metadata/case.trn:12:44-12:78) */
        { Site { function: 10, file: 4, line: 12, column: 44, end_line: 12, end_column: 78 } },
        /* terrane-site-row: site 18: /class-field-metadata::test-scenario (tests/integration/class-field-metadata/case.trn:13:39-13:40) */
        { Site { function: 10, file: 4, line: 13, column: 39, end_line: 13, end_column: 40 } },
        /* terrane-site-row: site 19: /class-field-metadata::test-scenario (tests/integration/class-field-metadata/case.trn:13:12-13:41) */
        { Site { function: 10, file: 4, line: 13, column: 12, end_line: 13, end_column: 41 } },
        /* terrane-site-row: site 20: /class-field-metadata::test-scenario (tests/integration/class-field-metadata/case.trn:13:69-13:70) */
        { Site { function: 10, file: 4, line: 13, column: 69, end_line: 13, end_column: 70 } },
        /* terrane-site-row: site 21: /class-field-metadata::test-scenario (tests/integration/class-field-metadata/case.trn:13:43-13:71) */
        { Site { function: 10, file: 4, line: 13, column: 43, end_line: 13, end_column: 71 } },
        /* terrane-site-row: site 22: /class-field-metadata::test-scenario (tests/integration/class-field-metadata/case.trn:13:97-13:98) */
        { Site { function: 10, file: 4, line: 13, column: 97, end_line: 13, end_column: 98 } },
        /* terrane-site-row: site 23: /class-field-metadata::test-scenario (tests/integration/class-field-metadata/case.trn:13:73-13:99) */
        { Site { function: 10, file: 4, line: 13, column: 73, end_line: 13, end_column: 99 } },
        /* terrane-site-row: site 24: /codec-class-methods::test-scenario (tests/integration/codec-class-methods/case.trn:8:13-8:43) */
        { Site { function: 11, file: 5, line: 8, column: 13, end_line: 8, end_column: 43 } },
        /* terrane-site-row: site 25: /codec-class-methods::test-scenario (tests/integration/codec-class-methods/case.trn:13:13-13:46) */
        { Site { function: 11, file: 5, line: 13, column: 13, end_line: 13, end_column: 46 } },
        /* terrane-site-row: site 26: /collection-generic-keys-and-get::test-scenario (tests/integration/collection-generic-keys-and-get/case.trn:10:18-10:19) */
        { Site { function: 12, file: 6, line: 10, column: 18, end_line: 10, end_column: 19 } },
        /* terrane-site-row: site 27: /collection-generic-keys-and-get::test-scenario (tests/integration/collection-generic-keys-and-get/case.trn:10:12-10:20) */
        { Site { function: 12, file: 6, line: 10, column: 12, end_line: 10, end_column: 20 } },
        /* terrane-site-row: site 28: /collection-generic-keys-and-get::test-scenario (tests/integration/collection-generic-keys-and-get/case.trn:11:18-11:19) */
        { Site { function: 12, file: 6, line: 11, column: 18, end_line: 11, end_column: 19 } },
        /* terrane-site-row: site 29: /collection-generic-keys-and-get::test-scenario (tests/integration/collection-generic-keys-and-get/case.trn:11:12-11:20) */
        { Site { function: 12, file: 6, line: 11, column: 12, end_line: 11, end_column: 20 } },
        /* terrane-site-row: site 30: /collection-generic-keys-and-get::test-scenario (tests/integration/collection-generic-keys-and-get/case.trn:12:13-12:32) */
        { Site { function: 12, file: 6, line: 12, column: 13, end_line: 12, end_column: 32 } },
        /* terrane-site-row: site 31: /collection-generic-keys-and-get::test-scenario (tests/integration/collection-generic-keys-and-get/case.trn:16:24-16:25) */
        { Site { function: 12, file: 6, line: 16, column: 24, end_line: 16, end_column: 25 } },
        /* terrane-site-row: site 32: /collection-generic-keys-and-get::test-scenario (tests/integration/collection-generic-keys-and-get/case.trn:16:12-16:26) */
        { Site { function: 12, file: 6, line: 16, column: 12, end_line: 16, end_column: 26 } },
        /* terrane-site-row: site 33: /collection-generic-keys-and-get::test-scenario (tests/integration/collection-generic-keys-and-get/case.trn:17:23-17:41) */
        { Site { function: 12, file: 6, line: 17, column: 23, end_line: 17, end_column: 41 } },
        /* terrane-site-row: site 34: /collection-generic-keys-and-get::test-scenario (tests/integration/collection-generic-keys-and-get/case.trn:20:13-20:33) */
        { Site { function: 12, file: 6, line: 20, column: 13, end_line: 20, end_column: 33 } },
        /* terrane-site-row: site 35: /collection-generic-keys-and-get::test-scenario (tests/integration/collection-generic-keys-and-get/case.trn:22:13-22:31) */
        { Site { function: 12, file: 6, line: 22, column: 13, end_line: 22, end_column: 31 } },
        /* terrane-site-row: site 36: /completion-finally-loop-break::eat (tests/integration/completion-finally-loop-break/case.trn:5:14-5:15) */
        { Site { function: 13, file: 7, line: 5, column: 14, end_line: 5, end_column: 15 } },
        /* terrane-site-row: site 37: /completion-finally-loop-break::eat (tests/integration/completion-finally-loop-break/case.trn:5:12-5:16) */
        { Site { function: 13, file: 7, line: 5, column: 12, end_line: 5, end_column: 16 } },
        /* terrane-site-row: site 38: /completion-finally-loop-break::test-scenario (tests/integration/completion-finally-loop-break/case.trn:16:14-16:15) */
        { Site { function: 14, file: 7, line: 16, column: 14, end_line: 16, end_column: 15 } },
        /* terrane-site-row: site 39: /completion-finally-loop-break::test-scenario (tests/integration/completion-finally-loop-break/case.trn:16:12-16:16) */
        { Site { function: 14, file: 7, line: 16, column: 12, end_line: 16, end_column: 16 } },
        /* terrane-site-row: site 40: /completion-finally-loop-repeat::eat (tests/integration/completion-finally-loop-repeat/case.trn:5:14-5:15) */
        { Site { function: 15, file: 8, line: 5, column: 14, end_line: 5, end_column: 15 } },
        /* terrane-site-row: site 41: /completion-finally-loop-repeat::eat (tests/integration/completion-finally-loop-repeat/case.trn:5:12-5:16) */
        { Site { function: 15, file: 8, line: 5, column: 12, end_line: 5, end_column: 16 } },
        /* terrane-site-row: site 42: /completion-finally-nested-post-read::eat (tests/integration/completion-finally-nested-post-read/case.trn:5:14-5:15) */
        { Site { function: 16, file: 9, line: 5, column: 14, end_line: 5, end_column: 15 } },
        /* terrane-site-row: site 43: /completion-finally-nested-post-read::eat (tests/integration/completion-finally-nested-post-read/case.trn:5:12-5:16) */
        { Site { function: 16, file: 9, line: 5, column: 12, end_line: 5, end_column: 16 } },
        /* terrane-site-row: site 44: /completion-finally-nested-post-read::test-scenario (tests/integration/completion-finally-nested-post-read/case.trn:14:18-14:19) */
        { Site { function: 17, file: 9, line: 14, column: 18, end_line: 14, end_column: 19 } },
        /* terrane-site-row: site 45: /completion-finally-nested-post-read::test-scenario (tests/integration/completion-finally-nested-post-read/case.trn:14:16-14:20) */
        { Site { function: 17, file: 9, line: 14, column: 16, end_line: 14, end_column: 20 } },
        /* terrane-site-row: site 46: /completion-finally-post-read::eat (tests/integration/completion-finally-post-read/case.trn:5:14-5:15) */
        { Site { function: 18, file: 10, line: 5, column: 14, end_line: 5, end_column: 15 } },
        /* terrane-site-row: site 47: /completion-finally-post-read::eat (tests/integration/completion-finally-post-read/case.trn:5:12-5:16) */
        { Site { function: 18, file: 10, line: 5, column: 12, end_line: 5, end_column: 16 } },
        /* terrane-site-row: site 48: /completion-finally-post-read::test-scenario (tests/integration/completion-finally-post-read/case.trn:13:14-13:15) */
        { Site { function: 19, file: 10, line: 13, column: 14, end_line: 13, end_column: 15 } },
        /* terrane-site-row: site 49: /completion-finally-post-read::test-scenario (tests/integration/completion-finally-post-read/case.trn:13:12-13:16) */
        { Site { function: 19, file: 10, line: 13, column: 12, end_line: 13, end_column: 16 } },
        /* terrane-site-row: site 50: /direct-async-method-loans::invoke (tests/integration/direct-async-method-loans/case.trn:21:11-21:39) */
        { Site { function: 20, file: 11, line: 21, column: 11, end_line: 21, end_column: 39 } },
        /* terrane-site-row: site 51: /direct-async-method-loans::invoke (tests/integration/direct-async-method-loans/case.trn:22:11-22:38) */
        { Site { function: 20, file: 11, line: 22, column: 11, end_line: 22, end_column: 38 } },
        /* terrane-site-row: site 52: /direct-async-method-loans::test-scenario (tests/integration/direct-async-method-loans/case.trn:26:15-26:29) */
        { Site { function: 21, file: 11, line: 26, column: 15, end_line: 26, end_column: 29 } },
        /* terrane-site-row: site 53: /dispatch-slot-effects::divide-value (tests/integration/dispatch-slot-effects/case.trn:9:17-9:35) */
        { Site { function: 22, file: 12, line: 9, column: 17, end_line: 9, end_column: 35 } },
        /* terrane-site-row: site 54: /dispatch-slot-effects::divide-later (tests/integration/dispatch-slot-effects/case.trn:12:17-12:35) */
        { Site { function: 23, file: 12, line: 12, column: 17, end_line: 12, end_column: 35 } },
        /* terrane-site-row: site 55: /dispatch-slot-effects::divide-value (tests/integration/dispatch-slot-effects/case.trn:27:17-27:35) */
        { Site { function: 22, file: 12, line: 27, column: 17, end_line: 27, end_column: 35 } },
        /* terrane-site-row: site 56: /dispatch-slot-effects::invoke (tests/integration/dispatch-slot-effects/case.trn:30:13-30:40) */
        { Site { function: 24, file: 12, line: 30, column: 13, end_line: 30, end_column: 40 } },
        /* terrane-site-row: site 57: /dispatch-slot-effects::test-scenario (tests/integration/dispatch-slot-effects/case.trn:38:13-38:44) */
        { Site { function: 25, file: 12, line: 38, column: 13, end_line: 38, end_column: 44 } },
        /* terrane-site-row: site 58: /dispatch-slot-effects::test-scenario (tests/integration/dispatch-slot-effects/case.trn:38:48-38:75) */
        { Site { function: 25, file: 12, line: 38, column: 48, end_line: 38, end_column: 75 } },
        /* terrane-site-row: site 59: /dispatch-slot-effects::test-scenario (tests/integration/dispatch-slot-effects/case.trn:38:79-38:102) */
        { Site { function: 25, file: 12, line: 38, column: 79, end_line: 38, end_column: 102 } },
        /* terrane-site-row: site 60: /dispatch-slot-effects::test-scenario (tests/integration/dispatch-slot-effects/case.trn:38:132-38:166) */
        { Site { function: 25, file: 12, line: 38, column: 132, end_line: 38, end_column: 166 } },
        /* terrane-site-row: site 61: /dispatch-slot-effects::test-scenario (tests/integration/dispatch-slot-effects/case.trn:40:17-40:44) */
        { Site { function: 25, file: 12, line: 40, column: 17, end_line: 40, end_column: 44 } },
        /* terrane-site-row: site 62: /dispatch-slot-effects::test-scenario (tests/integration/dispatch-slot-effects/case.trn:46:19-46:48) */
        { Site { function: 25, file: 12, line: 46, column: 19, end_line: 46, end_column: 48 } },
        /* terrane-site-row: site 63: /dispatch-slot-effects::test-scenario (tests/integration/dispatch-slot-effects/case.trn:48:23-48:51) */
        { Site { function: 25, file: 12, line: 48, column: 23, end_line: 48, end_column: 51 } },
        /* terrane-site-row: site 64: /dispatch-slot-generic-error::parse-value (tests/integration/dispatch-slot-generic-error/case.trn:11:17-11:33) */
        { Site { function: 26, file: 13, line: 11, column: 17, end_line: 11, end_column: 33 } },
        /* terrane-site-row: site 65: /dispatch-slot-generic-error::parse-value (tests/integration/dispatch-slot-generic-error/case.trn:30:9-30:75) */
        { Site { function: 26, file: 13, line: 30, column: 9, end_line: 30, end_column: 75 } },
        /* terrane-site-row: site 66: /dispatch-slot-generic-error::parse-direct (tests/integration/dispatch-slot-generic-error/case.trn:33:13-33:38) */
        { Site { function: 27, file: 13, line: 33, column: 13, end_line: 33, end_column: 38 } },
        /* terrane-site-row: site 67: /dispatch-slot-generic-error::parse-inherited (tests/integration/dispatch-slot-generic-error/case.trn:36:13-36:38) */
        { Site { function: 28, file: 13, line: 36, column: 13, end_line: 36, end_column: 38 } },
        /* terrane-site-row: site 68: /dispatch-slot-generic-error::test-scenario (tests/integration/dispatch-slot-generic-error/case.trn:41:13-41:38) */
        { Site { function: 29, file: 13, line: 41, column: 13, end_line: 41, end_column: 38 } },
        /* terrane-site-row: site 69: /dispatch-slot-generic-error::test-scenario (tests/integration/dispatch-slot-generic-error/case.trn:41:42-41:73) */
        { Site { function: 29, file: 13, line: 41, column: 42, end_line: 41, end_column: 73 } },
        /* terrane-site-row: site 70: /dispatch-slot-generic-error::test-scenario (tests/integration/dispatch-slot-generic-error/case.trn:43:17-43:54) */
        { Site { function: 29, file: 13, line: 43, column: 17, end_line: 43, end_column: 54 } },
        /* terrane-site-row: site 71: /dispatch-slot-generic-error::test-scenario (tests/integration/dispatch-slot-generic-error/case.trn:49:13-49:43) */
        { Site { function: 29, file: 13, line: 49, column: 13, end_line: 49, end_column: 43 } },
        /* terrane-site-row: site 72: /dispatch-slot-generic-error::test-scenario (tests/integration/dispatch-slot-generic-error/case.trn:49:47-49:87) */
        { Site { function: 29, file: 13, line: 49, column: 47, end_line: 49, end_column: 87 } },
        /* terrane-site-row: site 73: /dispatch-slot-generic-error::test-scenario (tests/integration/dispatch-slot-generic-error/case.trn:53:17-53:48) */
        { Site { function: 29, file: 13, line: 53, column: 17, end_line: 53, end_column: 48 } },
        /* terrane-site-row: site 74: /dispatch-slot-throwable-bound::parse-value (tests/integration/dispatch-slot-throwable-bound/case.trn:21:9-21:20) */
        { Site { function: 30, file: 14, line: 21, column: 9, end_line: 21, end_column: 20 } },
        /* terrane-site-row: site 75: /dispatch-slot-throwable-bound::test-scenario (tests/integration/dispatch-slot-throwable-bound/case.trn:26:17-26:40) */
        { Site { function: 31, file: 14, line: 26, column: 17, end_line: 26, end_column: 40 } },
        /* terrane-site-row: site 76: /dispatch-slot-throwable-bound::test-scenario (tests/integration/dispatch-slot-throwable-bound/case.trn:34:17-34:43) */
        { Site { function: 31, file: 14, line: 34, column: 17, end_line: 34, end_column: 43 } },
        /* terrane-site-row: site 77: /dispatch-slot-throwable-bound::test-scenario (tests/integration/dispatch-slot-throwable-bound/case.trn:40:17-40:41) */
        { Site { function: 31, file: 14, line: 40, column: 17, end_line: 40, end_column: 41 } },
        /* terrane-site-row: site 78: /generic-conditional-clone-and-inherited-interface::test-scenario (tests/integration/generic-conditional-clone-and-inherited-interface/case.trn:56:12-56:21) */
        { Site { function: 32, file: 15, line: 56, column: 12, end_line: 56, end_column: 21 } },
        /* terrane-site-row: site 79: /generic-conditional-clone-and-inherited-interface::test-scenario (tests/integration/generic-conditional-clone-and-inherited-interface/case.trn:56:29-56:30) */
        { Site { function: 32, file: 15, line: 56, column: 29, end_line: 56, end_column: 30 } },
        /* terrane-site-row: site 80: /generic-conditional-clone-and-inherited-interface::test-scenario (tests/integration/generic-conditional-clone-and-inherited-interface/case.trn:56:12-56:31) */
        { Site { function: 32, file: 15, line: 56, column: 12, end_line: 56, end_column: 31 } },
        /* terrane-site-row: site 81: /generic-index-borrow-controls::first (tests/integration/generic-index-borrow-controls/case.trn:9:18-9:19) */
        { Site { function: 33, file: 16, line: 9, column: 18, end_line: 9, end_column: 19 } },
        /* terrane-site-row: site 82: /generic-index-borrow-controls::first (tests/integration/generic-index-borrow-controls/case.trn:9:12-9:20) */
        { Site { function: 33, file: 16, line: 9, column: 12, end_line: 9, end_column: 20 } },
        /* terrane-site-row: site 83: /generic-index-borrow-controls::borrowed-first (tests/integration/generic-index-borrow-controls/case.trn:13:21-13:29) */
        { Site { function: 34, file: 16, line: 13, column: 21, end_line: 13, end_column: 29 } },
        /* terrane-site-row: site 84: /implicit-class-field-defaults::test-scenario (tests/integration/implicit-class-field-defaults/case.trn:38:66-38:67) */
        { Site { function: 35, file: 17, line: 38, column: 66, end_line: 38, end_column: 67 } },
        /* terrane-site-row: site 85: /implicit-class-field-defaults::test-scenario (tests/integration/implicit-class-field-defaults/case.trn:38:39-38:68) */
        { Site { function: 35, file: 17, line: 38, column: 39, end_line: 38, end_column: 68 } },
        /* terrane-site-row: site 86: /implicit-class-field-defaults::test-scenario (tests/integration/implicit-class-field-defaults/case.trn:38:102-38:104) */
        { Site { function: 35, file: 17, line: 38, column: 102, end_line: 38, end_column: 104 } },
        /* terrane-site-row: site 87: /implicit-class-field-defaults::test-scenario (tests/integration/implicit-class-field-defaults/case.trn:38:75-38:105) */
        { Site { function: 35, file: 17, line: 38, column: 75, end_line: 38, end_column: 105 } },
        /* terrane-site-row: site 88: /incomplete-construction-destructor::construct (tests/integration/incomplete-construction-destructor/case.trn:7:9-7:29) */
        { Site { function: 36, file: 18, line: 7, column: 9, end_line: 7, end_column: 29 } },
        /* terrane-site-row: site 89: /incomplete-construction-destructor::construct (tests/integration/incomplete-construction-destructor/case.trn:22:13-22:33) */
        { Site { function: 36, file: 18, line: 22, column: 13, end_line: 22, end_column: 33 } },
        /* terrane-site-row: site 90: /incomplete-construction-destructor::destruct (tests/integration/incomplete-construction-destructor/case.trn:25:30-25:55) */
        { Site { function: 37, file: 18, line: 25, column: 30, end_line: 25, end_column: 55 } },
        /* terrane-site-row: site 91: /incomplete-construction-destructor::succeed (tests/integration/incomplete-construction-destructor/case.trn:31:13-31:34) */
        { Site { function: 38, file: 18, line: 31, column: 13, end_line: 31, end_column: 34 } },
        /* terrane-site-row: site 92: /incomplete-construction-destructor::test-scenario (tests/integration/incomplete-construction-destructor/case.trn:37:17-37:32) */
        { Site { function: 39, file: 18, line: 37, column: 17, end_line: 37, end_column: 32 } },
        /* terrane-site-row: site 93: /incomplete-construction-destructor::test-scenario (tests/integration/incomplete-construction-destructor/case.trn:42:19-42:39) */
        { Site { function: 39, file: 18, line: 42, column: 19, end_line: 42, end_column: 39 } },
        /* terrane-site-row: site 94: /incomplete-construction-destructor::test-scenario (tests/integration/incomplete-construction-destructor/case.trn:46:5-46:13) */
        { Site { function: 39, file: 18, line: 46, column: 5, end_line: 46, end_column: 13 } },
        /* terrane-site-row: site 95: /inherited-interface-bounded-dispatch::inspect (tests/integration/inherited-interface-bounded-dispatch/case.trn:23:19-23:20) */
        { Site { function: 40, file: 19, line: 23, column: 19, end_line: 23, end_column: 20 } },
        /* terrane-site-row: site 96: /inherited-interface-bounded-dispatch::inspect (tests/integration/inherited-interface-bounded-dispatch/case.trn:23:12-23:21) */
        { Site { function: 40, file: 19, line: 23, column: 12, end_line: 23, end_column: 21 } },
        /* terrane-site-row: site 97: /inherited-shared-field-writes::test-scenario (tests/integration/inherited-shared-field-writes/case.trn:39:5-39:32) */
        { Site { function: 41, file: 20, line: 39, column: 5, end_line: 39, end_column: 32 } },
        /* terrane-site-row: site 98: /inherited-shared-field-writes::test-scenario (tests/integration/inherited-shared-field-writes/case.trn:40:25-40:26) */
        { Site { function: 41, file: 20, line: 40, column: 25, end_line: 40, end_column: 26 } },
        /* terrane-site-row: site 99: /inherited-shared-field-writes::test-scenario (tests/integration/inherited-shared-field-writes/case.trn:40:12-40:27) */
        { Site { function: 41, file: 20, line: 40, column: 12, end_line: 40, end_column: 27 } },
        /* terrane-site-row: site 100: /inherited-shared-field-writes::test-scenario (tests/integration/inherited-shared-field-writes/case.trn:40:46-40:47) */
        { Site { function: 41, file: 20, line: 40, column: 46, end_line: 40, end_column: 47 } },
        /* terrane-site-row: site 101: /inherited-shared-field-writes::test-scenario (tests/integration/inherited-shared-field-writes/case.trn:40:34-40:48) */
        { Site { function: 41, file: 20, line: 40, column: 34, end_line: 40, end_column: 48 } },
        /* terrane-site-row: site 102: /interface-throwing-dispatch::quotient (tests/integration/interface-throwing-dispatch/case.trn:13:17-13:38) */
        { Site { function: 42, file: 21, line: 13, column: 17, end_line: 13, end_column: 38 } },
        /* terrane-site-row: site 103: /interface-throwing-dispatch::quotient (tests/integration/interface-throwing-dispatch/case.trn:25:21-25:42) */
        { Site { function: 42, file: 21, line: 25, column: 21, end_line: 25, end_column: 42 } },
        /* terrane-site-row: site 104: /interface-throwing-dispatch::test-scenario (tests/integration/interface-throwing-dispatch/case.trn:32:17-32:36) */
        { Site { function: 43, file: 21, line: 32, column: 17, end_line: 32, end_column: 36 } },
        /* terrane-site-row: site 105: /interface-throwing-dispatch::test-scenario (tests/integration/interface-throwing-dispatch/case.trn:33:17-33:36) */
        { Site { function: 43, file: 21, line: 33, column: 17, end_line: 33, end_column: 36 } },
        /* terrane-site-row: site 106: /interface-throwing-dispatch::test-scenario (tests/integration/interface-throwing-dispatch/case.trn:38:17-38:39) */
        { Site { function: 43, file: 21, line: 38, column: 17, end_line: 38, end_column: 39 } },
        /* terrane-site-row: site 107: /interface-throwing-dispatch::test-scenario (tests/integration/interface-throwing-dispatch/case.trn:42:13-42:36) */
        { Site { function: 43, file: 21, line: 42, column: 13, end_line: 42, end_column: 36 } },
        /* terrane-site-row: site 108: /named-instance-receiver::test-scenario (tests/integration/named-instance-receiver/case.trn:47:19-47:28) */
        { Site { function: 44, file: 22, line: 47, column: 19, end_line: 47, end_column: 28 } },
        /* terrane-site-row: site 109: /named-instance-receiver::test-scenario (tests/integration/named-instance-receiver/case.trn:47:13-47:29) */
        { Site { function: 44, file: 22, line: 47, column: 13, end_line: 47, end_column: 29 } },
        /* terrane-site-row: site 110: /named-instance-receiver::test-scenario (tests/integration/named-instance-receiver/case.trn:47:45-47:53) */
        { Site { function: 44, file: 22, line: 47, column: 45, end_line: 47, end_column: 53 } },
        /* terrane-site-row: site 111: /named-instance-receiver::test-scenario (tests/integration/named-instance-receiver/case.trn:48:25-48:34) */
        { Site { function: 44, file: 22, line: 48, column: 25, end_line: 48, end_column: 34 } },
        /* terrane-site-row: site 112: /named-instance-receiver::test-scenario (tests/integration/named-instance-receiver/case.trn:48:19-48:35) */
        { Site { function: 44, file: 22, line: 48, column: 19, end_line: 48, end_column: 35 } },
        /* terrane-site-row: site 113: /named-instance-receiver::test-scenario (tests/integration/named-instance-receiver/case.trn:49:12-49:20) */
        { Site { function: 44, file: 22, line: 49, column: 12, end_line: 49, end_column: 20 } },
        /* terrane-site-row: site 114: /named-instance-receiver::test-scenario (tests/integration/named-instance-receiver/case.trn:49:33-49:41) */
        { Site { function: 44, file: 22, line: 49, column: 33, end_line: 49, end_column: 41 } },
        /* terrane-site-row: site 115: /named-instance-receiver::test-scenario (tests/integration/named-instance-receiver/case.trn:51:15-51:24) */
        { Site { function: 44, file: 22, line: 51, column: 15, end_line: 51, end_column: 24 } },
        /* terrane-site-row: site 116: /named-instance-receiver::test-scenario (tests/integration/named-instance-receiver/case.trn:51:9-51:25) */
        { Site { function: 44, file: 22, line: 51, column: 9, end_line: 51, end_column: 25 } },
        /* terrane-site-row: site 117: /named-instance-receiver::test-scenario (tests/integration/named-instance-receiver/case.trn:56:9-56:24) */
        { Site { function: 44, file: 22, line: 56, column: 9, end_line: 56, end_column: 24 } },
        /* terrane-site-row: site 118: /named-instance-receiver::test-scenario (tests/integration/named-instance-receiver/case.trn:56:25-56:35) */
        { Site { function: 44, file: 22, line: 56, column: 25, end_line: 56, end_column: 35 } },
        /* terrane-site-row: site 119: /named-instance-receiver::test-scenario (tests/integration/named-instance-receiver/case.trn:56:9-56:36) */
        { Site { function: 44, file: 22, line: 56, column: 9, end_line: 56, end_column: 36 } },
        /* terrane-site-row: site 120: /named-instance-receiver::test-scenario (tests/integration/named-instance-receiver/case.trn:67:35-67:39) */
        { Site { function: 44, file: 22, line: 67, column: 35, end_line: 67, end_column: 39 } },
        /* terrane-site-row: site 121: /nested-trait-loan-storage::test-scenario (tests/integration/nested-trait-loan-storage/case.trn:56:24-56:25) */
        { Site { function: 45, file: 23, line: 56, column: 24, end_line: 56, end_column: 25 } },
        /* terrane-site-row: site 122: /nested-trait-loan-storage::test-scenario (tests/integration/nested-trait-loan-storage/case.trn:56:12-56:26) */
        { Site { function: 45, file: 23, line: 56, column: 12, end_line: 56, end_column: 26 } },
        /* terrane-site-row: site 123: /nested-trait-loan-storage::test-scenario (tests/integration/nested-trait-loan-storage/case.trn:63:30-63:31) */
        { Site { function: 45, file: 23, line: 63, column: 30, end_line: 63, end_column: 31 } },
        /* terrane-site-row: site 124: /nested-trait-loan-storage::test-scenario (tests/integration/nested-trait-loan-storage/case.trn:63:12-63:32) */
        { Site { function: 45, file: 23, line: 63, column: 12, end_line: 63, end_column: 32 } },
        /* terrane-site-row: site 125: /object-field-owned-snapshot::test-scenario (tests/integration/object-field-owned-snapshot/case.trn:99:5-99:25) */
        { Site { function: 46, file: 24, line: 99, column: 5, end_line: 99, end_column: 25 } },
        /* terrane-site-row: site 126: /object-field-owned-snapshot::test-scenario (tests/integration/object-field-owned-snapshot/case.trn:100:18-100:19) */
        { Site { function: 46, file: 24, line: 100, column: 18, end_line: 100, end_column: 19 } },
        /* terrane-site-row: site 127: /object-field-owned-snapshot::test-scenario (tests/integration/object-field-owned-snapshot/case.trn:100:12-100:20) */
        { Site { function: 46, file: 24, line: 100, column: 12, end_line: 100, end_column: 20 } },
        /* terrane-site-row: site 128: /object-field-owned-snapshot::test-scenario (tests/integration/object-field-owned-snapshot/case.trn:101:24-101:25) */
        { Site { function: 46, file: 24, line: 101, column: 24, end_line: 101, end_column: 25 } },
        /* terrane-site-row: site 129: /object-field-owned-snapshot::test-scenario (tests/integration/object-field-owned-snapshot/case.trn:101:12-101:26) */
        { Site { function: 46, file: 24, line: 101, column: 12, end_line: 101, end_column: 26 } },
        /* terrane-site-row: site 130: /resource-owning-collections::remove-items (tests/integration/resource-owning-collections/case.trn:36:13-36:28) */
        { Site { function: 47, file: 25, line: 36, column: 13, end_line: 36, end_column: 28 } },
        /* terrane-site-row: site 131: /resource-owning-collections::remove-copyable (tests/integration/resource-owning-collections/case.trn:40:13-40:28) */
        { Site { function: 48, file: 25, line: 40, column: 13, end_line: 40, end_column: 28 } },
        /* terrane-site-row: site 132: /resource-owning-collections::remove-unordered-map (tests/integration/resource-owning-collections/case.trn:49:13-49:33) */
        { Site { function: 49, file: 25, line: 49, column: 13, end_line: 49, end_column: 33 } },
        /* terrane-site-row: site 133: /resource-owning-collections::test-scenario (tests/integration/resource-owning-collections/case.trn:66:3-66:38) */
        { Site { function: 50, file: 25, line: 66, column: 3, end_line: 66, end_column: 38 } },
        /* terrane-site-row: site 134: /resource-owning-collections::test-scenario (tests/integration/resource-owning-collections/case.trn:67:16-67:38) */
        { Site { function: 50, file: 25, line: 67, column: 16, end_line: 67, end_column: 38 } },
        /* terrane-site-row: site 135: /resource-owning-collections::test-scenario (tests/integration/resource-owning-collections/case.trn:74:9-74:24) */
        { Site { function: 50, file: 25, line: 74, column: 9, end_line: 74, end_column: 24 } },
        /* terrane-site-row: site 136: /resource-owning-collections::test-scenario (tests/integration/resource-owning-collections/case.trn:74:3-74:25) */
        { Site { function: 50, file: 25, line: 74, column: 3, end_line: 74, end_column: 25 } },
        /* terrane-site-row: site 137: /resource-owning-collections::test-scenario (tests/integration/resource-owning-collections/case.trn:76:11-76:12) */
        { Site { function: 50, file: 25, line: 76, column: 11, end_line: 76, end_column: 12 } },
        /* terrane-site-row: site 138: /resource-owning-collections::test-scenario (tests/integration/resource-owning-collections/case.trn:76:5-76:13) */
        { Site { function: 50, file: 25, line: 76, column: 5, end_line: 76, end_column: 13 } },
        /* terrane-site-row: site 139: /resource-owning-collections::test-scenario (tests/integration/resource-owning-collections/case.trn:84:26-84:27) */
        { Site { function: 50, file: 25, line: 84, column: 26, end_line: 84, end_column: 27 } },
        /* terrane-site-row: site 140: /resource-owning-collections::test-scenario (tests/integration/resource-owning-collections/case.trn:84:21-84:28) */
        { Site { function: 50, file: 25, line: 84, column: 21, end_line: 84, end_column: 28 } },
        /* terrane-site-row: site 141: /resource-owning-collections::test-scenario (tests/integration/resource-owning-collections/case.trn:85:12-85:20) */
        { Site { function: 50, file: 25, line: 85, column: 12, end_line: 85, end_column: 20 } },
        /* terrane-site-row: site 142: /resource-owning-collections::test-scenario (tests/integration/resource-owning-collections/case.trn:87:5-87:20) */
        { Site { function: 50, file: 25, line: 87, column: 5, end_line: 87, end_column: 20 } },
        /* terrane-site-row: site 143: /resource-owning-collections::test-scenario (tests/integration/resource-owning-collections/case.trn:90:13-90:28) */
        { Site { function: 50, file: 25, line: 90, column: 13, end_line: 90, end_column: 28 } },
        /* terrane-site-row: site 144: /resource-owning-collections::test-scenario (tests/integration/resource-owning-collections/case.trn:97:21-97:33) */
        { Site { function: 50, file: 25, line: 97, column: 21, end_line: 97, end_column: 33 } },
        /* terrane-site-row: site 145: /resource-owning-collections::test-scenario (tests/integration/resource-owning-collections/case.trn:98:3-98:15) */
        { Site { function: 50, file: 25, line: 98, column: 3, end_line: 98, end_column: 15 } },
        /* terrane-site-row: site 146: /resource-owning-collections::test-scenario (tests/integration/resource-owning-collections/case.trn:99:37-99:49) */
        { Site { function: 50, file: 25, line: 99, column: 37, end_line: 99, end_column: 49 } },
        /* terrane-site-row: site 147: /resource-owning-collections::test-scenario (tests/integration/resource-owning-collections/case.trn:100:12-100:24) */
        { Site { function: 50, file: 25, line: 100, column: 12, end_line: 100, end_column: 24 } },
        /* terrane-site-row: site 148: /resource-owning-collections::test-scenario (tests/integration/resource-owning-collections/case.trn:105:3-105:22) */
        { Site { function: 50, file: 25, line: 105, column: 3, end_line: 105, end_column: 22 } },
        /* terrane-site-row: site 149: /resource-owning-collections::test-scenario (tests/integration/resource-owning-collections/case.trn:107:5-107:29) */
        { Site { function: 50, file: 25, line: 107, column: 5, end_line: 107, end_column: 29 } },
        /* terrane-site-row: site 150: /resource-owning-collections::test-scenario (tests/integration/resource-owning-collections/case.trn:117:12-117:26) */
        { Site { function: 50, file: 25, line: 117, column: 12, end_line: 117, end_column: 26 } },
        /* terrane-site-row: site 151: /resource-owning-collections::test-scenario (tests/integration/resource-owning-collections/case.trn:118:3-118:24) */
        { Site { function: 50, file: 25, line: 118, column: 3, end_line: 118, end_column: 24 } },
        /* terrane-site-row: site 152: /resource-owning-collections::test-scenario (tests/integration/resource-owning-collections/case.trn:119:3-119:24) */
        { Site { function: 50, file: 25, line: 119, column: 3, end_line: 119, end_column: 24 } },
        /* terrane-site-row: site 153: /resource-owning-collections::test-scenario (tests/integration/resource-owning-collections/case.trn:132:3-132:42) */
        { Site { function: 50, file: 25, line: 132, column: 3, end_line: 132, end_column: 42 } },
        /* terrane-site-row: site 154: /shared-object-field-comparisons (tests/integration/shared-object-field-comparisons/case.trn:5:18-5:38) */
        { Site { function: 51, file: 26, line: 5, column: 18, end_line: 5, end_column: 38 } },
        /* terrane-site-row: site 155: /shared-object-field-comparisons (tests/integration/shared-object-field-comparisons/case.trn:6:18-6:38) */
        { Site { function: 51, file: 26, line: 6, column: 18, end_line: 6, end_column: 38 } },
        /* terrane-site-row: site 156: /shared-object-field-comparisons::replace (tests/integration/shared-object-field-comparisons/case.trn:18:15-18:35) */
        { Site { function: 52, file: 26, line: 18, column: 15, end_line: 18, end_column: 35 } },
        /* terrane-site-row: site 157: /shared-object-field-comparisons::test-scenario (tests/integration/shared-object-field-comparisons/case.trn:23:13-23:33) */
        { Site { function: 53, file: 26, line: 23, column: 13, end_line: 23, end_column: 33 } },
        /* terrane-site-row: site 158: /shared-object-field-comparisons::test-scenario (tests/integration/shared-object-field-comparisons/case.trn:32:19-32:33) */
        { Site { function: 53, file: 26, line: 32, column: 19, end_line: 32, end_column: 33 } },
        /* terrane-site-row: site 159: /shared-object-field-comparisons::test-scenario (tests/integration/shared-object-field-comparisons/case.trn:39:58-39:78) */
        { Site { function: 53, file: 26, line: 39, column: 58, end_line: 39, end_column: 78 } },
        /* terrane-site-row: site 160: /shared-object-field-comparisons::test-scenario (tests/integration/shared-object-field-comparisons/case.trn:39:82-39:102) */
        { Site { function: 53, file: 26, line: 39, column: 82, end_line: 39, end_column: 102 } },
        /* terrane-site-row: site 161: /source-finally-only-rewrite::eat (tests/integration/source-finally-only-rewrite/case.trn:8:19-8:20) */
        { Site { function: 54, file: 27, line: 8, column: 19, end_line: 8, end_column: 20 } },
        /* terrane-site-row: site 162: /source-finally-only-rewrite::eat (tests/integration/source-finally-only-rewrite/case.trn:8:12-8:21) */
        { Site { function: 54, file: 27, line: 8, column: 12, end_line: 8, end_column: 21 } },
        /* terrane-site-row: site 163: /source-finally-only-rewrite::test-scenario (tests/integration/source-finally-only-rewrite/case.trn:21:23-21:24) */
        { Site { function: 55, file: 27, line: 21, column: 23, end_line: 21, end_column: 24 } },
        /* terrane-site-row: site 164: /source-finally-only-rewrite::test-scenario (tests/integration/source-finally-only-rewrite/case.trn:21:16-21:25) */
        { Site { function: 55, file: 27, line: 21, column: 16, end_line: 21, end_column: 25 } },
        /* terrane-site-row: site 165: /trait-field-defaults::test-scenario (tests/integration/trait-field-defaults/case.trn:17:66-17:67) */
        { Site { function: 56, file: 28, line: 17, column: 66, end_line: 17, end_column: 67 } },
        /* terrane-site-row: site 166: /trait-field-defaults::test-scenario (tests/integration/trait-field-defaults/case.trn:17:39-17:68) */
        { Site { function: 56, file: 28, line: 17, column: 39, end_line: 17, end_column: 68 } },
        /* terrane-site-row: site 167: /trait-field-defaults::test-scenario (tests/integration/trait-field-defaults/case.trn:17:102-17:103) */
        { Site { function: 56, file: 28, line: 17, column: 102, end_line: 17, end_column: 103 } },
        /* terrane-site-row: site 168: /trait-field-defaults::test-scenario (tests/integration/trait-field-defaults/case.trn:17:75-17:104) */
        { Site { function: 56, file: 28, line: 17, column: 75, end_line: 17, end_column: 104 } },
        /* terrane-site-row: site 169: /trait-user-slot-effects::decode (tests/integration/trait-user-slot-effects/case.trn:16:16-16:30) */
        { Site { function: 57, file: 29, line: 16, column: 16, end_line: 16, end_column: 30 } },
        /* terrane-site-row: site 170: /trait-user-slot-effects::invoke (tests/integration/trait-user-slot-effects/case.trn:20:13-20:29) */
        { Site { function: 58, file: 29, line: 20, column: 13, end_line: 20, end_column: 29 } },
        /* terrane-site-row: site 171: /trait-user-slot-effects::test-scenario (tests/integration/trait-user-slot-effects/case.trn:29:13-29:30) */
        { Site { function: 59, file: 29, line: 29, column: 13, end_line: 29, end_column: 30 } },
        /* terrane-site-row: site 172: /trait-user-slot-effects::test-scenario (tests/integration/trait-user-slot-effects/case.trn:31:13-31:36) */
        { Site { function: 59, file: 29, line: 31, column: 13, end_line: 31, end_column: 36 } },
        /* terrane-site-row: site 173: /trait-user-slot-effects::test-scenario (tests/integration/trait-user-slot-effects/case.trn:33:17-33:40) */
        { Site { function: 59, file: 29, line: 33, column: 17, end_line: 33, end_column: 40 } },
        /* terrane-site-row: site 174: /core/streams::read (core/streams.trn:381:23-381:50) */
        { Site { function: 60, file: 30, line: 381, column: 23, end_line: 381, end_column: 50 } },
        /* terrane-site-row: site 175: /core/streams::read-exact (core/streams.trn:403:23-403:46) */
        { Site { function: 61, file: 30, line: 403, column: 23, end_line: 403, end_column: 46 } },
        /* terrane-site-row: site 176: /core/streams::read-all (core/streams.trn:422:23-422:46) */
        { Site { function: 62, file: 30, line: 422, column: 23, end_line: 422, end_column: 46 } },
        /* terrane-site-row: site 177: /core/streams::read-async (core/streams.trn:427:23-427:50) */
        { Site { function: 63, file: 30, line: 427, column: 23, end_line: 427, end_column: 50 } },
        /* terrane-site-row: site 178: /core/time::multiply (core/time.trn:62:13-62:45) */
        { Site { function: 64, file: 31, line: 62, column: 13, end_line: 62, end_column: 45 } },
        /* terrane-site-row: site 179: /core/time::seconds (core/time.trn:38:13-38:45) */
        { Site { function: 65, file: 31, line: 38, column: 13, end_line: 38, end_column: 45 } },
        /* terrane-site-row: site 180: /core/time::milliseconds (core/time.trn:43:13-43:45) */
        { Site { function: 66, file: 31, line: 43, column: 13, end_line: 43, end_column: 45 } },
        /* terrane-site-row: site 181: /core/time::microseconds (core/time.trn:48:13-48:45) */
        { Site { function: 67, file: 31, line: 48, column: 13, end_line: 48, end_column: 45 } },
        /* terrane-site-row: site 182: /core/time::nanoseconds (core/time.trn:53:13-53:45) */
        { Site { function: 68, file: 31, line: 53, column: 13, end_line: 53, end_column: 45 } },
        /* terrane-site-row: site 183: /core/time::duration-until (core/time.trn:76:13-76:45) */
        { Site { function: 69, file: 31, line: 76, column: 13, end_line: 76, end_column: 45 } },
        /* terrane-site-row: site 184: /core/time::at (core/time.trn:105:13-105:45) */
        { Site { function: 70, file: 31, line: 105, column: 13, end_line: 105, end_column: 45 } },
        /* terrane-site-row: site 185: /core/time::sleep-until (core/time.trn:161:13-161:45) */
        { Site { function: 71, file: 31, line: 161, column: 13, end_line: 161, end_column: 45 } },
        /* terrane-site-row: site 186: /core/time::interval (core/time.trn:172:13-172:45) */
        { Site { function: 72, file: 31, line: 172, column: 13, end_line: 172, end_column: 45 } },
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
use std::future::Future;
#[derive(Clone)]
struct TerraneCancellation {
    state: std::sync::Arc<TerraneCancellationState>,
}
struct TerraneCancellationState {
    cancelled: std::sync::atomic::AtomicBool,
    notification: tokio::sync::Notify,
}
impl TerraneCancellation {
    fn new() -> Self {
        Self {
            state: std::sync::Arc::new(TerraneCancellationState {
                cancelled: std::sync::atomic::AtomicBool::new(false),
                notification: tokio::sync::Notify::new(),
            }),
        }
    }
    fn cancel(&self) {
        if !self.state.cancelled.swap(true, std::sync::atomic::Ordering::AcqRel) {
            self.state.notification.notify_waiters();
        }
    }
    fn is_cancelled(&self) -> bool {
        self.state.cancelled.load(std::sync::atomic::Ordering::Acquire)
    }
    async fn cancelled(&self) {
        let notified = self.state.notification.notified();
        if !self.is_cancelled() {
            notified.await;
        }
    }
}
trait TerraneTaskCleanup: Send + Sync {
    fn cancel(&self);
    fn cleanup(
        self: std::sync::Arc<Self>,
    ) -> std::pin::Pin<Box<dyn Future<Output = ()> + Send + 'static>>;
}
struct TerraneFinalizerState {
    depth: std::sync::atomic::AtomicUsize,
    changed: tokio::sync::Notify,
    task_groups: parking_lot::Mutex<Vec<std::sync::Weak<dyn TerraneTaskCleanup>>>,
    pending_groups: parking_lot::Mutex<Vec<std::sync::Arc<dyn TerraneTaskCleanup>>>,
}
impl TerraneFinalizerState {
    fn new() -> Self {
        Self {
            depth: std::sync::atomic::AtomicUsize::new(0),
            changed: tokio::sync::Notify::new(),
            task_groups: parking_lot::Mutex::new(Vec::new()),
            pending_groups: parking_lot::Mutex::new(Vec::new()),
        }
    }
    #[allow(
        dead_code,
        reason = "native scope support is shared by packages without asynchronous finally"
    )]
    fn register(self: &std::sync::Arc<Self>) -> TerraneFinallyGuard {
        let depth = self.depth.fetch_add(1, std::sync::atomic::Ordering::AcqRel) + 1;
        TerraneFinallyGuard {
            state: Some(self.clone()),
            depth,
        }
    }
    #[allow(
        dead_code,
        reason = "group registration is shared by native async packages without groups"
    )]
    fn register_task_group<T: TerraneTaskCleanup + Send + Sync + 'static>(
        &self,
        group: std::sync::Weak<T>,
    ) {
        let group: std::sync::Weak<dyn TerraneTaskCleanup> = group;
        let mut groups = self.task_groups.lock();
        groups.retain(|group| group.strong_count() != 0);
        groups.push(group);
    }
    #[allow(
        dead_code,
        reason = "group cleanup is shared by native async packages without groups"
    )]
    fn retain_task_group(&self, group: std::sync::Arc<dyn TerraneTaskCleanup>) {
        self.task_groups
            .lock()
            .retain(|weak| {
                !std::ptr::addr_eq(weak.as_ptr(), std::sync::Arc::as_ptr(&group))
            });
        self.pending_groups.lock().push(group);
    }
    async fn drain_task_groups(&self) {
        let mut groups = std::mem::take(&mut *self.pending_groups.lock());
        {
            let mut registry = self.task_groups.lock();
            groups.extend(registry.iter().filter_map(std::sync::Weak::upgrade));
            registry.retain(|group| group.strong_count() != 0);
        }
        for group in &groups {
            group.cancel();
        }
        for group in groups {
            group.cleanup().await;
        }
    }
    #[allow(
        dead_code,
        reason = "native scope support is shared by packages without asynchronous finally"
    )]
    fn unregister(&self, depth: usize) {
        let current = self.depth.fetch_sub(1, std::sync::atomic::Ordering::AcqRel);
        debug_assert_eq!(current, depth, "finally regions must leave innermost first");
        self.changed.notify_waiters();
    }
    #[allow(
        dead_code,
        reason = "projected cleanup tracking is shared by packages without projected entries"
    )]
    async fn reaches(&self, depth: usize) {
        loop {
            let changed = self.changed.notified();
            if self.depth() == depth {
                return;
            }
            changed.await;
        }
    }
    fn depth(&self) -> usize {
        self.depth.load(std::sync::atomic::Ordering::Acquire)
    }
}
#[allow(
    dead_code,
    reason = "native scope support is shared by packages without asynchronous finally"
)]
struct TerraneCancellationContext {
    cancellation: TerraneCancellation,
    deadline: Option<terrane_int_support::Int>,
    finalizers: std::sync::Arc<TerraneFinalizerState>,
}
tokio::task_local! {
    static TERRANE_CANCELLATION_CONTEXT : TerraneCancellationContext;
}
static TERRANE_PROJECTED_CLEANUPS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(
    0,
);
static TERRANE_PROJECTED_CLEANUPS_CHANGED: tokio::sync::Notify = tokio::sync::Notify::const_new();
#[allow(
    dead_code,
    reason = "projected asynchronous entry support is shared by asynchronous packages"
)]
struct TerraneProjectedEntryGuard<T: Send + 'static> {
    cancellation: TerraneCancellation,
    finalizers: std::sync::Arc<TerraneFinalizerState>,
    task: Option<tokio::task::JoinHandle<T>>,
    armed: bool,
}
impl<T: Send + 'static> Drop for TerraneProjectedEntryGuard<T> {
    fn drop(&mut self) {
        if !self.armed {
            return;
        }
        TERRANE_PROJECTED_CLEANUPS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        self.cancellation.cancel();
        let finalizers = self.finalizers.clone();
        let task = self
            .task
            .take()
            .expect("armed projected entry guard must own its task");
        tokio::spawn(async move {
            finalizers.reaches(0).await;
            task.abort();
            let _ = task.await;
            if TERRANE_PROJECTED_CLEANUPS
                .fetch_sub(1, std::sync::atomic::Ordering::SeqCst) == 1
            {
                TERRANE_PROJECTED_CLEANUPS_CHANGED.notify_waiters();
            }
        });
    }
}
#[allow(
    dead_code,
    reason = "projected asynchronous entry support is shared by asynchronous packages"
)]
async fn __terrane_projected_async_entry<F, T>(future: F) -> T
where
    F: Future<Output = T> + Send + 'static,
    T: Send + 'static,
{
    let cancellation = TerraneCancellation::new();
    let finalizers = std::sync::Arc::new(TerraneFinalizerState::new());
    let context = TerraneCancellationContext {
        cancellation: cancellation.clone(),
        deadline: None,
        finalizers: finalizers.clone(),
    };
    let mut future = Box::pin(TERRANE_CANCELLATION_CONTEXT.scope(context, future));
    let first_poll = std::future::poll_fn(|cx| std::task::Poll::Ready(
            future.as_mut().poll(cx),
        ))
        .await;
    if let std::task::Poll::Ready(output) = first_poll {
        return output;
    }
    let task = tokio::spawn(future);
    let mut guard = TerraneProjectedEntryGuard {
        cancellation,
        finalizers,
        task: Some(task),
        armed: true,
    };
    let output = guard
        .task
        .as_mut()
        .expect("projected entry guard owns its task")
        .await
        .expect("projected asynchronous dependency entry task failed");
    guard.armed = false;
    output
}
#[allow(
    dead_code,
    reason = "projected asynchronous entry support is shared by asynchronous packages"
)]
async fn __terrane_wait_projected_cleanups() {
    loop {
        let changed = TERRANE_PROJECTED_CLEANUPS_CHANGED.notified();
        if TERRANE_PROJECTED_CLEANUPS.load(std::sync::atomic::Ordering::SeqCst) == 0 {
            return;
        }
        changed.await;
    }
}
#[allow(
    dead_code,
    reason = "native scope support is shared by packages without asynchronous finally"
)]
struct TerraneFinallyGuard {
    state: Option<std::sync::Arc<TerraneFinalizerState>>,
    depth: usize,
}
#[allow(
    dead_code,
    reason = "native scope support is shared by packages without asynchronous finally"
)]
impl TerraneFinallyGuard {
    fn finish(&mut self) {
        if let Some(state) = self.state.take() {
            state.unregister(self.depth);
        }
    }
}
impl Drop for TerraneFinallyGuard {
    fn drop(&mut self) {
        self.finish();
    }
}
#[allow(
    dead_code,
    reason = "selection support is shared by native async packages without select statements"
)]
#[derive(Clone)]
struct TerraneSelectControl {
    requested: std::sync::Arc<std::sync::atomic::AtomicBool>,
    waker: std::sync::Arc<std::sync::Mutex<Option<std::task::Waker>>>,
}
#[allow(
    dead_code,
    reason = "selection support is shared by native async packages without select statements"
)]
impl TerraneSelectControl {
    fn request_cancel(&self) {
        self.requested.store(true, std::sync::atomic::Ordering::Release);
        if let Some(waker) = self
            .waker
            .lock()
            .expect("select cancellation waker lock poisoned")
            .take()
        {
            waker.wake();
        }
    }
    fn is_cancelled(&self) -> bool {
        self.requested.load(std::sync::atomic::Ordering::Acquire)
    }
}
#[allow(
    dead_code,
    reason = "selection support is shared by native async packages without select statements"
)]
fn __terrane_select_control() -> TerraneSelectControl {
    TerraneSelectControl {
        requested: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
        waker: std::sync::Arc::new(std::sync::Mutex::new(None)),
    }
}
#[allow(
    dead_code,
    reason = "selection support is shared by native async packages without select statements"
)]
async fn __terrane_select_operation<F: Future>(
    control: TerraneSelectControl,
    future: F,
) -> Option<F::Output> {
    let deadline = TERRANE_CANCELLATION_CONTEXT
        .try_with(|context| context.deadline.clone())
        .ok()
        .flatten();
    let cancellation = TerraneCancellation::new();
    let finalizers = std::sync::Arc::new(TerraneFinalizerState::new());
    let context = TerraneCancellationContext {
        cancellation: cancellation.clone(),
        deadline,
        finalizers: finalizers.clone(),
    };
    TERRANE_CANCELLATION_CONTEXT
        .scope(
            context,
            async move {
                let mut future = std::pin::pin!(future);
                let cleanup = finalizers.clone();
                let output = std::future::poll_fn(move |cx| {
                        if control.is_cancelled() {
                            cancellation.cancel();
                            let mut stored_waker = control
                                .waker
                                .lock()
                                .expect("select cancellation waker lock poisoned");
                            if stored_waker
                                .as_ref()
                                .is_none_or(|waker| !waker.will_wake(cx.waker()))
                            {
                                *stored_waker = Some(cx.waker().clone());
                            }
                            drop(stored_waker);
                            return match Future::poll(future.as_mut(), cx) {
                                std::task::Poll::Ready(output) => {
                                    std::task::Poll::Ready(Some(output))
                                }
                                std::task::Poll::Pending if finalizers.depth() == 0 => {
                                    std::task::Poll::Ready(None)
                                }
                                std::task::Poll::Pending => std::task::Poll::Pending,
                            };
                        }
                        Future::poll(future.as_mut(), cx).map(Some)
                    })
                    .await;
                if output.is_none() {
                    cleanup.drain_task_groups().await;
                }
                output
            },
        )
        .await
}
#[allow(
    dead_code,
    reason = "native scope support is shared by packages without asynchronous finally"
)]
fn __terrane_finally_guard() -> TerraneFinallyGuard {
    TERRANE_CANCELLATION_CONTEXT
        .try_with(|context| context.finalizers.register())
        .unwrap_or(TerraneFinallyGuard {
            state: None,
            depth: 0,
        })
}
async fn __terrane_cancellation_requested(
    cancellation: TerraneCancellation,
    deadline: Option<terrane_int_support::Int>,
) {
    if let Some(deadline) = deadline {
        tokio::select! {
            () = cancellation.cancelled() => {} () = terrane_time_sleep_until(deadline)
            => { cancellation.cancel(); }
        }
    } else {
        cancellation.cancelled().await;
    }
}
#[allow(
    dead_code,
    reason = "selection support is shared by native async packages without select statements"
)]
fn __terrane_cancellation_is_requested() -> bool {
    TERRANE_CANCELLATION_CONTEXT
        .try_with(|context| {
            if context.deadline.as_ref().is_some_and(terrane_time_deadline_expired) {
                context.cancellation.cancel();
            }
            context.cancellation.is_cancelled()
        })
        .unwrap_or(false)
}
#[allow(
    dead_code,
    reason = "native scope support is shared by packages without asynchronous finally"
)]
fn __terrane_cancel_operation<'a, F: Future + 'a>(
    guard: &'a TerraneFinallyGuard,
    future: F,
) -> impl Future<Output = Option<F::Output>> + 'a {
    let mut future = Box::pin(future);
    async move {
        let cancellation = TERRANE_CANCELLATION_CONTEXT
            .try_with(|context| {
                guard
                    .state
                    .as_ref()
                    .map(|state| {
                        (
                            context.cancellation.clone(),
                            context.deadline.clone(),
                            state.clone(),
                        )
                    })
            })
            .ok()
            .flatten();
        if let Some((cancellation, deadline, finalizers)) = cancellation {
            tokio::select! {
                biased; output = future.as_mut() => Some(output), () =
                __terrane_cancellation_requested(cancellation, deadline) => { let output
                = std::future::poll_fn(| cx | { match Future::poll(future.as_mut(), cx) {
                std::task::Poll::Ready(output) => std::task::Poll::Ready(Some(output)),
                std::task::Poll::Pending if finalizers.depth() == guard.depth => {
                std::task::Poll::Ready(None) } std::task::Poll::Pending =>
                std::task::Poll::Pending, } }). await; if output.is_none() { finalizers
                .drain_task_groups(). await; } output },
            }
        } else {
            Some(future.await)
        }
    }
}
#[allow(
    dead_code,
    reason = "native scope support is shared by packages without asynchronous finally"
)]
async fn __terrane_finish_cancelled_finally(mut guard: TerraneFinallyGuard) -> ! {
    guard.finish();
    std::future::pending().await
}
#[allow(
    dead_code,
    reason = "selection support is shared by native async packages without select statements"
)]
async fn __terrane_finish_cancelled_select(mut guard: TerraneFinallyGuard) -> ! {
    guard.finish();
    std::future::pending().await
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
fn __terrane_cancellable<F: Future>(
    future: F,
    cancellation: TerraneCancellation,
    deadline: Option<terrane_int_support::Int>,
) -> impl Future<Output = Option<F::Output>> {
    let mut future = Box::pin(future);
    async move {
        let finalizers = std::sync::Arc::new(TerraneFinalizerState::new());
        let context = TerraneCancellationContext {
            cancellation: cancellation.clone(),
            deadline: deadline.clone(),
            finalizers: finalizers.clone(),
        };
        TERRANE_CANCELLATION_CONTEXT
            .scope(
                context,
                async move {
                    let output = tokio::select! {
                        biased; output = future.as_mut() => Some(output), () =
                        __terrane_cancellation_requested(cancellation, deadline.clone())
                        => { finalizers.drain_task_groups(). await;
                        std::future::poll_fn(| cx | { match Future::poll(future.as_mut(),
                        cx) { std::task::Poll::Ready(output) =>
                        std::task::Poll::Ready(Some(output)), std::task::Poll::Pending if
                        finalizers.depth() == 0 => { std::task::Poll::Ready(None) }
                        std::task::Poll::Pending => std::task::Poll::Pending, } }). await
                        },
                    };
                    finalizers.drain_task_groups().await;
                    output
                },
            )
            .await
    }
}
#[allow(
    dead_code,
    reason = "async entry support is emitted for libraries without an entrypoint"
)]
async fn __terrane_async_entry<F: Future>(future: F) -> F::Output {
    let finalizers = std::sync::Arc::new(TerraneFinalizerState::new());
    let context = TerraneCancellationContext {
        cancellation: TerraneCancellation::new(),
        deadline: None,
        finalizers: finalizers.clone(),
    };
    TERRANE_CANCELLATION_CONTEXT
        .scope(
            context,
            async {
                let output = future.await;
                finalizers.drain_task_groups().await;
                output
            },
        )
        .await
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
#[derive(Clone)]
pub struct TerranePlatformStreamHandle(std::sync::Arc<i64>);
impl Default for TerranePlatformStreamHandle {
    fn default() -> Self {
        Self(std::sync::Arc::new(0))
    }
}
impl From<terrane_stream_abi::StreamHandle> for TerranePlatformStreamHandle {
    fn from(handle: terrane_stream_abi::StreamHandle) -> Self {
        Self(std::sync::Arc::new(handle.id()))
    }
}
impl TerranePlatformStreamHandle {
    fn abi_handle(&self) -> terrane_stream_abi::StreamHandle {
        terrane_stream_abi::StreamHandle::from_id(*self.0)
    }
}
#[derive(Clone)]
pub struct TerranePlatformReadResult {
    pub data: Vec<u8>,
    pub completed: terrane_int_support::Int,
    pub end: bool,
    pub failed: bool,
    pub message: String,
    pub error_kind: &'static str,
    pub deadline_exceeded: bool,
}
#[derive(Clone)]
pub struct TerranePlatformWriteResult {
    pub data: Vec<u8>,
    pub completed: terrane_int_support::Int,
    pub failed: bool,
    pub message: String,
    pub error_kind: &'static str,
    pub deadline_exceeded: bool,
}
#[derive(Clone)]
pub struct TerranePlatformUnitResult {
    pub failed: bool,
    pub message: String,
    pub error_kind: &'static str,
}
pub fn terrane_platform_read(
    handle: &TerranePlatformStreamHandle,
    limit: terrane_int_support::Int,
) -> TerranePlatformReadResult {
    let Some(limit) = limit.as_usize() else {
        return TerranePlatformReadResult {
            data: Vec::new(),
            completed: terrane_int_support::Int::from(0_i64),
            end: false,
            failed: true,
            message: "stream read count is outside the supported size range".to_owned(),
            error_kind: "invalid-input",
            deadline_exceeded: false,
        };
    };
    match terrane_stream_abi::read(handle.abi_handle(), limit) {
        Ok(outcome) => {
            TerranePlatformReadResult {
                completed: terrane_int_support::Int::from(outcome.data.len() as i128),
                data: outcome.data,
                end: outcome.end,
                failed: false,
                message: String::new(),
                error_kind: "none",
                deadline_exceeded: false,
            }
        }
        Err(error) => {
            TerranePlatformReadResult {
                data: Vec::new(),
                completed: terrane_int_support::Int::from(0_i64),
                end: false,
                failed: true,
                message: error.to_string(),
                error_kind: terrane_stream_abi::io_error_kind(error.kind()),
                deadline_exceeded: false,
            }
        }
    }
}
pub fn terrane_platform_write(
    handle: &TerranePlatformStreamHandle,
    data: &[u8],
    offset: terrane_int_support::Int,
) -> TerranePlatformWriteResult {
    let Some(offset) = offset.as_usize().filter(|offset| *offset <= data.len()) else {
        return TerranePlatformWriteResult {
            data: Vec::new(),
            completed: terrane_int_support::Int::from(0_i64),
            failed: true,
            message: "stream write offset is outside the buffer".to_owned(),
            error_kind: "invalid-input",
            deadline_exceeded: false,
        };
    };
    match terrane_stream_abi::write(handle.abi_handle(), &data[offset..]) {
        Ok(completed) => {
            TerranePlatformWriteResult {
                data: Vec::new(),
                completed: terrane_int_support::Int::from(completed as i128),
                failed: false,
                message: String::new(),
                error_kind: "none",
                deadline_exceeded: false,
            }
        }
        Err(error) => {
            TerranePlatformWriteResult {
                data: Vec::new(),
                completed: terrane_int_support::Int::from(0_i64),
                failed: true,
                message: error.to_string(),
                error_kind: terrane_stream_abi::io_error_kind(error.kind()),
                deadline_exceeded: false,
            }
        }
    }
}
pub fn terrane_platform_flush(
    handle: &TerranePlatformStreamHandle,
) -> TerranePlatformUnitResult {
    terrane_platform_unit(terrane_stream_abi::flush(handle.abi_handle()))
}
pub fn terrane_platform_sync_data(
    handle: &TerranePlatformStreamHandle,
) -> TerranePlatformUnitResult {
    terrane_platform_unit(terrane_stream_abi::sync_data(handle.abi_handle()))
}
pub fn terrane_platform_sync_all(
    handle: &TerranePlatformStreamHandle,
) -> TerranePlatformUnitResult {
    terrane_platform_unit(terrane_stream_abi::sync_all(handle.abi_handle()))
}
pub fn terrane_platform_close(
    handle: &TerranePlatformStreamHandle,
) -> TerranePlatformUnitResult {
    terrane_platform_unit(terrane_stream_abi::close(handle.abi_handle()))
}
pub fn terrane_platform_release(
    handle: &TerranePlatformStreamHandle,
) -> TerranePlatformUnitResult {
    if std::sync::Arc::strong_count(&handle.0) == 1 {
        terrane_platform_unit(terrane_stream_abi::release(handle.abi_handle()))
    } else {
        TerranePlatformUnitResult {
            failed: false,
            message: String::new(),
            error_kind: "none",
        }
    }
}
pub fn terrane_platform_unit(result: std::io::Result<()>) -> TerranePlatformUnitResult {
    match result {
        Ok(()) => {
            TerranePlatformUnitResult {
                failed: false,
                message: String::new(),
                error_kind: "none",
            }
        }
        Err(error) => {
            TerranePlatformUnitResult {
                failed: true,
                message: error.to_string(),
                error_kind: terrane_stream_abi::io_error_kind(error.kind()),
            }
        }
    }
}
pub async fn terrane_platform_read_async(
    handle: &TerranePlatformStreamHandle,
    limit: terrane_int_support::Int,
    deadline: terrane_int_support::Int,
    cancellation: Option<&TerranePlatformCapability>,
) -> TerranePlatformReadResult {
    if let Some(error) = terrane_platform_stream_options(&deadline, cancellation) {
        let error_kind = terrane_platform_stream_option_error_kind(&error);
        return TerranePlatformReadResult {
            data: Vec::new(),
            completed: 0_i64.into(),
            end: false,
            failed: error.failed,
            message: error.message,
            error_kind,
            deadline_exceeded: error.deadline_exceeded,
        };
    }
    let handle = handle.clone();
    let _wait = __terrane_finally_guard();
    tokio::task::spawn_blocking(move || terrane_platform_read(&handle, limit))
        .await
        .expect("delegated stream read must not panic")
}
pub fn terrane_platform_buffer_create(
    capacity: &terrane_int_support::Int,
) -> TerranePlatformResult {
    let capacity = match terrane_platform_i128(capacity, "read buffer capacity") {
        Ok(value) => value,
        Err(error) => return error,
    };
    terrane_platform_support::buffer_create(capacity)
}
pub fn terrane_platform_buffer_clear(
    buffer: &TerranePlatformCapability,
) -> TerranePlatformResult {
    terrane_platform_support::buffer_clear(buffer)
}
pub fn terrane_platform_buffer_capacity(
    buffer: &TerranePlatformCapability,
) -> terrane_int_support::Int {
    terrane_int_support::Int::from(
        terrane_platform_support::platform_buffer_capacity(buffer).number,
    )
}
pub fn terrane_platform_buffer_completed(
    buffer: &TerranePlatformCapability,
) -> terrane_int_support::Int {
    terrane_int_support::Int::from(
        terrane_platform_support::platform_buffer_completed(buffer).number,
    )
}
pub fn terrane_platform_buffer_filled_bytes(
    buffer: &TerranePlatformCapability,
) -> TerranePlatformResult {
    terrane_platform_support::buffer_filled_bytes(buffer)
}
pub fn terrane_platform_buffer_filled_text(
    buffer: &TerranePlatformCapability,
) -> TerranePlatformResult {
    terrane_platform_support::buffer_filled_text(buffer)
}
pub async fn terrane_platform_tcp_read_into_async(
    stream: &TerranePlatformCapability,
    buffer: &TerranePlatformCapability,
    limit: terrane_int_support::Int,
    deadline: terrane_int_support::Int,
    cancellation: Option<&TerranePlatformCapability>,
) -> TerranePlatformResult {
    let limit = match terrane_platform_i128(&limit, "TCP read limit") {
        Ok(value) => value,
        Err(error) => return error,
    };
    terrane_platform_support::tcp_read_into_async(
            stream,
            buffer,
            limit,
            terrane_platform_timeout_nanos(deadline),
            cancellation,
        )
        .await
}
pub async fn terrane_platform_tls_read_into_async(
    stream: &TerranePlatformCapability,
    buffer: &TerranePlatformCapability,
    limit: terrane_int_support::Int,
    deadline: terrane_int_support::Int,
    cancellation: Option<&TerranePlatformCapability>,
) -> TerranePlatformResult {
    let limit = match terrane_platform_i128(&limit, "TLS read limit") {
        Ok(value) => value,
        Err(error) => return error,
    };
    terrane_platform_support::tls_read_into_async(
            stream,
            buffer,
            limit,
            terrane_platform_timeout_nanos(deadline),
            cancellation,
        )
        .await
}
pub async fn terrane_platform_stream_read_into_async(
    handle: &TerranePlatformStreamHandle,
    buffer: &TerranePlatformCapability,
    limit: terrane_int_support::Int,
    deadline: terrane_int_support::Int,
    cancellation: Option<&TerranePlatformCapability>,
) -> TerranePlatformResult {
    if let Some(error) = terrane_platform_stream_options(&deadline, cancellation) {
        return error;
    }
    let Some(limit) = limit.as_usize() else {
        return TerranePlatformResult::error(
            "stream read count is outside the supported size range",
        );
    };
    let handle = handle.clone();
    let buffer = buffer.clone();
    let _wait = __terrane_finally_guard();
    tokio::task::spawn_blocking(move || {
            let mut result = terrane_platform_support::buffer_read_with(
                &buffer,
                |storage| {
                    if limit > storage.len() {
                        return Err(
                            std::io::Error::new(
                                std::io::ErrorKind::InvalidInput,
                                "stream read count exceeds read buffer capacity",
                            ),
                        );
                    }
                    if limit == 0 {
                        return Ok(0);
                    }
                    terrane_stream_abi::read_into(
                        handle.abi_handle(),
                        &mut storage[..limit],
                    )
                },
            );
            if limit == 0 && !result.failed {
                result.flag = false;
            }
            result
        })
        .await
        .expect("delegated stream buffer read must not panic")
}
pub async fn terrane_platform_write_async(
    handle: &TerranePlatformStreamHandle,
    data: Vec<u8>,
    offset: terrane_int_support::Int,
    deadline: terrane_int_support::Int,
    cancellation: Option<&TerranePlatformCapability>,
) -> TerranePlatformWriteResult {
    if let Some(error) = terrane_platform_stream_options(&deadline, cancellation) {
        let error_kind = terrane_platform_stream_option_error_kind(&error);
        return TerranePlatformWriteResult {
            data,
            completed: 0_i64.into(),
            failed: error.failed,
            message: error.message,
            error_kind,
            deadline_exceeded: error.deadline_exceeded,
        };
    }
    let handle = handle.clone();
    let _wait = __terrane_finally_guard();
    tokio::task::spawn_blocking(move || {
            let mut result = terrane_platform_write(&handle, &data, offset);
            result.data = data;
            result
        })
        .await
        .expect("delegated stream write must not panic")
}
pub fn terrane_platform_buffer_close(
    buffer: &TerranePlatformCapability,
) -> TerranePlatformResult {
    terrane_platform_support::close(buffer)
}
fn terrane_platform_stream_option_error_kind(
    error: &TerranePlatformResult,
) -> &'static str {
    if error.deadline_exceeded {
        "timed-out"
    } else if error.flag {
        "interrupted"
    } else {
        "invalid-input"
    }
}
fn terrane_platform_stream_options(
    deadline: &terrane_int_support::Int,
    cancellation: Option<&TerranePlatformCapability>,
) -> Option<TerranePlatformResult> {
    if let Some(token) = cancellation {
        let result = terrane_platform_support::check_cancellation(Some(token));
        if result.failed {
            return Some(result);
        }
    }
    match terrane_platform_i128(deadline, "stream deadline") {
        Ok(-1) => None,
        Ok(0) => {
            Some(TerranePlatformResult {
                failed: true,
                deadline_exceeded: true,
                message: "stream deadline exceeded".to_owned(),
                ..TerranePlatformResult::default()
            })
        }
        Ok(value) if value < -1 => {
            Some(
                TerranePlatformResult::error(
                    "stream deadline is outside the supported range",
                ),
            )
        }
        Ok(_) => None,
        Err(error) => Some(error),
    }
}
pub fn terrane_platform_acquire_stdin() -> TerranePlatformStreamHandle {
    terrane_stream_abi::acquire_stdin().into()
}
pub fn terrane_platform_acquire_stdout() -> TerranePlatformStreamHandle {
    terrane_stream_abi::acquire_stdout().into()
}
pub fn terrane_platform_acquire_stderr() -> TerranePlatformStreamHandle {
    terrane_stream_abi::acquire_stderr().into()
}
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
pub mod __terrane_builtin_errors {
    #[derive(Clone)]
    pub enum ArithmeticOverflow {}
    #[derive(Clone)]
    pub enum DivisionByZero {}
    #[derive(Clone)]
    pub enum IntegerConversionOverflow {}
    #[derive(Clone)]
    pub enum NegativeShiftCount {}
    #[derive(Clone)]
    pub enum ResourceError {}
    #[derive(Clone)]
    pub enum CoercionError {}
    #[derive(Clone)]
    pub enum DecodeError {}
    #[derive(Clone)]
    pub enum ReplaceError {}
    #[derive(Clone)]
    pub enum IndexError {}
    #[derive(Clone)]
    pub enum MissingKey {}
    #[derive(Clone)]
    pub enum DependencyError {}
    #[derive(Clone)]
    pub enum DependencyPanic {}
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
// Source: core/streams.trn
// Namespace: core/streams
#[derive(Clone)]
pub struct StreamOperationResult {
    pub failed: bool,
    pub message: String,
    pub deadline_exceeded: bool,
}
impl StreamOperationResult {
    pub fn terrane_construct(
        failed: bool,
        message: String,
        deadline_exceeded: bool,
    ) -> Self {
        let mut __terrane_constructed_value = Self {
            failed: false,
            message: String::from(""),
            deadline_exceeded: false,
        };
        __terrane_constructed_value.construct(failed, message, deadline_exceeded);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, failed: bool, message: String, deadline_exceeded: bool) {
        {
            let __terrane_value: bool = failed;
            self.failed = __terrane_value;
        }
        {
            let __terrane_value: String = message;
            self.message = __terrane_value;
        }
        {
            let __terrane_value: bool = deadline_exceeded;
            self.deadline_exceeded = __terrane_value;
        }
    }
}
#[derive(Clone)]
pub struct BufferBytesResult {
    pub failed: bool,
    pub message: String,
    pub value: Vec<u8>,
}
impl BufferBytesResult {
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
pub struct BufferTextResult {
    pub failed: bool,
    pub message: String,
    pub value: String,
}
impl BufferTextResult {
    pub fn terrane_construct(failed: bool, message: String, text: String) -> Self {
        let mut __terrane_constructed_value = Self {
            failed: false,
            message: String::from(""),
            value: String::from(""),
        };
        __terrane_constructed_value.construct(failed, message, text);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, failed: bool, message: String, text: String) {
        {
            let __terrane_value: bool = failed;
            self.failed = __terrane_value;
        }
        {
            let __terrane_value: String = message;
            self.message = __terrane_value;
        }
        {
            let __terrane_value: String = text;
            self.value = __terrane_value;
        }
    }
}
pub struct ReadBufferResult {
    pub failed: bool,
    pub message: String,
    pub value: OwnedReadBuffer,
}
impl ReadBufferResult {
    pub fn terrane_construct(
        failed: bool,
        message: String,
        buffer: OwnedReadBuffer,
    ) -> Self {
        let mut __terrane_constructed_value = Self {
            failed: false,
            message: String::from(""),
            value: OwnedReadBuffer::terrane_construct(terrane_platform_no_resource()),
        };
        __terrane_constructed_value.construct(failed, message, buffer);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, failed: bool, message: String, buffer: OwnedReadBuffer) {
        {
            let __terrane_value: bool = failed;
            self.failed = __terrane_value;
        }
        {
            let __terrane_value: String = message;
            self.message = __terrane_value;
        }
        {
            let __terrane_value: OwnedReadBuffer = buffer;
            self.value = __terrane_value;
        }
    }
}
pub struct OwnedReadBuffer {
    __terrane_constructed: bool,
    pub handle: Option<TerranePlatformCapability>,
}
impl OwnedReadBuffer {
    pub fn terrane_construct(handle: TerranePlatformCapability) -> Self {
        let mut __terrane_constructed_value = Self {
            __terrane_constructed: false,
            handle: None,
        };
        __terrane_constructed_value.construct(handle);
        __terrane_constructed_value.__terrane_constructed = true;
        __terrane_constructed_value
    }
    pub fn construct(&mut self, handle: TerranePlatformCapability) {
        {
            let __terrane_value: TerranePlatformCapability = handle;
            self.handle = Some(__terrane_value);
        }
    }
    pub fn capacity(&self) -> terrane_int_support::Int {
        return terrane_platform_buffer_capacity(
            &self.handle.as_ref().expect("required field initialized"),
        );
    }
    pub fn completed(&self) -> terrane_int_support::Int {
        return terrane_platform_buffer_completed(
            &self.handle.as_ref().expect("required field initialized"),
        );
    }
    pub fn clear(&mut self) -> StreamOperationResult {
        let raw: TerranePlatformResult;
        raw = terrane_platform_buffer_clear(
            &self.handle.as_ref().expect("required field initialized"),
        );
        return StreamOperationResult::terrane_construct(
            terrane_platform_result_failed(&raw),
            terrane_platform_result_message(&raw),
            false,
        );
    }
    pub fn filled_bytes(&self) -> BufferBytesResult {
        let raw: TerranePlatformResult;
        raw = terrane_platform_buffer_filled_bytes(
            &self.handle.as_ref().expect("required field initialized"),
        );
        return BufferBytesResult::terrane_construct(
            terrane_platform_result_failed(&raw),
            terrane_platform_result_message(&raw),
            terrane_platform_result_bytes(&raw),
        );
    }
    pub fn filled_text(&self) -> BufferTextResult {
        let raw: TerranePlatformResult;
        raw = terrane_platform_buffer_filled_text(
            &self.handle.as_ref().expect("required field initialized"),
        );
        return BufferTextResult::terrane_construct(
            terrane_platform_result_failed(&raw),
            terrane_platform_result_message(&raw),
            terrane_platform_result_text(&raw),
        );
    }
    pub fn destruct(&mut self) {
        terrane_platform_buffer_close(
            &self.handle.as_ref().expect("required field initialized"),
        );
    }
}
impl Drop for OwnedReadBuffer {
    fn drop(&mut self) {
        if !self.__terrane_constructed {
            return;
        }
        self.destruct();
    }
}
pub struct BufferedReadResult {
    pub buffer: Option<OwnedReadBuffer>,
    pub completed: terrane_int_support::Int,
    pub end: bool,
    pub failed: bool,
    pub message: String,
    pub deadline_exceeded: bool,
}
impl BufferedReadResult {
    pub fn terrane_construct(
        buffer: OwnedReadBuffer,
        completed: terrane_int_support::Int,
        end: bool,
        failed: bool,
        message: String,
        deadline_exceeded: bool,
    ) -> Self {
        let mut __terrane_constructed_value = Self {
            buffer: None,
            completed: terrane_int_support::Int::from(0_i128),
            end: false,
            failed: false,
            message: String::from(""),
            deadline_exceeded: false,
        };
        __terrane_constructed_value
            .construct(buffer, completed, end, failed, message, deadline_exceeded);
        __terrane_constructed_value
    }
    pub fn construct(
        &mut self,
        buffer: OwnedReadBuffer,
        completed: terrane_int_support::Int,
        end: bool,
        failed: bool,
        message: String,
        deadline_exceeded: bool,
    ) {
        {
            let __terrane_value: OwnedReadBuffer = buffer;
            self.buffer = Some(__terrane_value);
        }
        {
            let __terrane_value: terrane_int_support::Int = completed.clone();
            self.completed = __terrane_value;
        }
        {
            let __terrane_value: bool = end;
            self.end = __terrane_value;
        }
        {
            let __terrane_value: bool = failed;
            self.failed = __terrane_value;
        }
        {
            let __terrane_value: String = message;
            self.message = __terrane_value;
        }
        {
            let __terrane_value: bool = deadline_exceeded;
            self.deadline_exceeded = __terrane_value;
        }
    }
}
pub fn make_read_buffer(capacity: terrane_int_support::Int) -> ReadBufferResult {
    let raw: TerranePlatformResult;
    let buffer: OwnedReadBuffer;
    raw = terrane_platform_buffer_create(&capacity);
    buffer = OwnedReadBuffer::terrane_construct(
        terrane_platform_result_capability(&raw),
    );
    return ReadBufferResult::terrane_construct(
        terrane_platform_result_failed(&raw),
        terrane_platform_result_message(&raw),
        buffer,
    );
}
#[derive(Clone)]
pub struct ReadResult {
    pub data: Vec<u8>,
    pub completed: terrane_int_support::Int,
    pub end: bool,
    pub failed: bool,
    pub message: String,
    pub deadline_exceeded: bool,
}
impl ReadResult {
    pub fn terrane_construct(
        data: Vec<u8>,
        completed: terrane_int_support::Int,
        end: bool,
        failed: bool,
        message: String,
        deadline_exceeded: bool,
    ) -> Self {
        let mut __terrane_constructed_value = Self {
            data: Vec::<u8>::from([]),
            completed: terrane_int_support::Int::from(0_i128),
            end: false,
            failed: false,
            message: String::from(""),
            deadline_exceeded: false,
        };
        __terrane_constructed_value
            .construct(data, completed, end, failed, message, deadline_exceeded);
        __terrane_constructed_value
    }
    pub fn construct(
        &mut self,
        data: Vec<u8>,
        completed: terrane_int_support::Int,
        end: bool,
        failed: bool,
        message: String,
        deadline_exceeded: bool,
    ) {
        {
            let __terrane_value: Vec<u8> = data;
            self.data = __terrane_value;
        }
        {
            let __terrane_value: terrane_int_support::Int = completed.clone();
            self.completed = __terrane_value;
        }
        {
            let __terrane_value: bool = end;
            self.end = __terrane_value;
        }
        {
            let __terrane_value: bool = failed;
            self.failed = __terrane_value;
        }
        {
            let __terrane_value: String = message;
            self.message = __terrane_value;
        }
        {
            let __terrane_value: bool = deadline_exceeded;
            self.deadline_exceeded = __terrane_value;
        }
    }
}
#[derive(Clone)]
pub struct TextReadResult {
    pub text: String,
    pub completed: terrane_int_support::Int,
    pub end: bool,
    pub failed: bool,
    pub message: String,
}
impl TextReadResult {
    pub fn terrane_construct(
        text: String,
        completed: terrane_int_support::Int,
        end: bool,
        failed: bool,
        message: String,
    ) -> Self {
        let mut __terrane_constructed_value = Self {
            text: String::from(""),
            completed: terrane_int_support::Int::from(0_i128),
            end: false,
            failed: false,
            message: String::from(""),
        };
        __terrane_constructed_value.construct(text, completed, end, failed, message);
        __terrane_constructed_value
    }
    pub fn construct(
        &mut self,
        text: String,
        completed: terrane_int_support::Int,
        end: bool,
        failed: bool,
        message: String,
    ) {
        {
            let __terrane_value: String = text;
            self.text = __terrane_value;
        }
        {
            let __terrane_value: terrane_int_support::Int = completed.clone();
            self.completed = __terrane_value;
        }
        {
            let __terrane_value: bool = end;
            self.end = __terrane_value;
        }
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
pub struct WriteResult {
    pub data: Vec<u8>,
    pub completed: terrane_int_support::Int,
    pub failed: bool,
    pub message: String,
    pub deadline_exceeded: bool,
}
impl WriteResult {
    pub fn terrane_construct(
        data: Vec<u8>,
        completed: terrane_int_support::Int,
        failed: bool,
        message: String,
        deadline_exceeded: bool,
    ) -> Self {
        let mut __terrane_constructed_value = Self {
            data: Vec::<u8>::from([]),
            completed: terrane_int_support::Int::from(0_i128),
            failed: false,
            message: String::from(""),
            deadline_exceeded: false,
        };
        __terrane_constructed_value
            .construct(data, completed, failed, message, deadline_exceeded);
        __terrane_constructed_value
    }
    pub fn construct(
        &mut self,
        data: Vec<u8>,
        completed: terrane_int_support::Int,
        failed: bool,
        message: String,
        deadline_exceeded: bool,
    ) {
        if completed == terrane_int_support::Int::from(data.len() as i128) && !failed {
            {
                let __terrane_value: Vec<u8> = Vec::<u8>::from([]);
                self.data = __terrane_value;
            }
        } else {
            {
                let __terrane_value: Vec<u8> = data;
                self.data = __terrane_value;
            }
        }
        {
            let __terrane_value: terrane_int_support::Int = completed.clone();
            self.completed = __terrane_value;
        }
        {
            let __terrane_value: bool = failed;
            self.failed = __terrane_value;
        }
        {
            let __terrane_value: String = message;
            self.message = __terrane_value;
        }
        {
            let __terrane_value: bool = deadline_exceeded;
            self.deadline_exceeded = __terrane_value;
        }
    }
}
#[derive(Clone)]
pub struct ExactReadProgress {
    pub target: terrane_int_support::Int,
    pub completed: terrane_int_support::Int,
    pub end: bool,
    pub failed: bool,
    pub deadline_exceeded: bool,
    pub message: String,
}
impl ExactReadProgress {
    pub fn terrane_construct(count: terrane_int_support::Int) -> Self {
        let mut __terrane_constructed_value = Self {
            target: terrane_int_support::Int::from(0_i128),
            completed: terrane_int_support::Int::from(0_i128),
            end: false,
            failed: false,
            deadline_exceeded: false,
            message: String::from(""),
        };
        __terrane_constructed_value.construct(count);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, count: terrane_int_support::Int) {
        {
            let __terrane_value: terrane_int_support::Int = count.clone();
            self.target = __terrane_value;
        }
    }
    pub fn pending(&self) -> bool {
        return self.completed.clone() < self.target.clone() && !self.end && !self.failed
            && !self.deadline_exceeded;
    }
    pub fn remaining(&self) -> terrane_int_support::Int {
        return self.target.clone() - self.completed.clone();
    }
    pub fn advance(
        &mut self,
        completed: terrane_int_support::Int,
        end: bool,
        failed: bool,
        deadline_exceeded: bool,
        message: String,
    ) {
        {
            let __terrane_value: terrane_int_support::Int = &self.completed.clone()
                + &completed;
            self.completed = __terrane_value;
        }
        {
            let __terrane_value: bool = end;
            self.end = __terrane_value;
        }
        {
            let __terrane_value: bool = failed;
            self.failed = __terrane_value;
        }
        {
            let __terrane_value: bool = deadline_exceeded;
            self.deadline_exceeded = __terrane_value;
        }
        {
            let __terrane_value: String = message;
            self.message = __terrane_value;
        }
        if completed == terrane_int_support::Int::from(0_i128) && !end && !failed
            && !deadline_exceeded
        {
            {
                let __terrane_value: bool = true;
                self.failed = __terrane_value;
            }
            {
                let __terrane_value: String = String::from(
                    "stream read made no progress",
                );
                self.message = __terrane_value;
            }
        }
        return ();
    }
    pub fn result(&self, data: Vec<u8>) -> ReadResult {
        let mut failed: bool;
        let mut message: String;
        failed = self.failed;
        message = self.message.clone();
        if self.end && self.completed.clone() < self.target.clone() && !failed
            && !self.deadline_exceeded
        {
            failed = true;
            message = String::from("stream ended before exact byte count");
        }
        return ReadResult::terrane_construct(
            data,
            self.completed.clone(),
            self.end,
            failed,
            message,
            self.deadline_exceeded,
        );
    }
}
#[derive(Clone)]
pub struct WriteProgress {
    pub completed: terrane_int_support::Int,
    pub failed: bool,
    pub deadline_exceeded: bool,
    pub message: String,
}
impl WriteProgress {
    pub fn terrane_construct() -> Self {
        Self {
            completed: terrane_int_support::Int::from(0_i128),
            failed: false,
            deadline_exceeded: false,
            message: String::from(""),
        }
    }
    pub fn pending(&self, count: terrane_int_support::Int) -> bool {
        return self.completed.clone() < count && !self.failed && !self.deadline_exceeded;
    }
    pub fn advance(
        &mut self,
        completed: terrane_int_support::Int,
        failed: bool,
        deadline_exceeded: bool,
        message: String,
    ) {
        {
            let __terrane_value: terrane_int_support::Int = &self.completed.clone()
                + &completed;
            self.completed = __terrane_value;
        }
        {
            let __terrane_value: bool = failed;
            self.failed = __terrane_value;
        }
        {
            let __terrane_value: bool = deadline_exceeded;
            self.deadline_exceeded = __terrane_value;
        }
        {
            let __terrane_value: String = message;
            self.message = __terrane_value;
        }
        if completed == terrane_int_support::Int::from(0_i128) && !failed
            && !deadline_exceeded
        {
            {
                let __terrane_value: bool = true;
                self.failed = __terrane_value;
            }
            {
                let __terrane_value: String = String::from(
                    "stream write made no progress",
                );
                self.message = __terrane_value;
            }
        }
        return ();
    }
    pub fn result(&self, data: Vec<u8>) -> WriteResult {
        return WriteResult::terrane_construct(
            data,
            self.completed.clone(),
            self.failed,
            self.message.clone(),
            self.deadline_exceeded,
        );
    }
}
pub trait AsyncByteReaderProtocol: Send + Sync {
    fn read_async(
        &self,
        count: terrane_int_support::Int,
        options: Option<IoOperationOptions>,
    ) -> std::pin::Pin<Box<dyn Future<Output = ReadResult> + Send + '_>>;
    fn read_exact_async(
        &self,
        count: terrane_int_support::Int,
        options: Option<IoOperationOptions>,
    ) -> std::pin::Pin<Box<dyn Future<Output = ReadResult> + Send + '_>>;
    fn read_into_async(
        &self,
        buffer: OwnedReadBuffer,
        count: terrane_int_support::Int,
        options: Option<IoOperationOptions>,
    ) -> std::pin::Pin<Box<dyn Future<Output = BufferedReadResult> + Send + '_>>;
    fn close(self: Box<Self>) -> StreamOperationResult;
}
pub struct AsyncByteReader(Box<dyn AsyncByteReaderProtocol>);
impl AsyncByteReader {
    pub async fn read_async(
        &self,
        count: terrane_int_support::Int,
        options: Option<IoOperationOptions>,
    ) -> ReadResult {
        self.0.read_async(count, options).await
    }
    pub async fn read_exact_async(
        &self,
        count: terrane_int_support::Int,
        options: Option<IoOperationOptions>,
    ) -> ReadResult {
        self.0.read_exact_async(count, options).await
    }
    pub async fn read_into_async(
        &self,
        buffer: OwnedReadBuffer,
        count: terrane_int_support::Int,
        options: Option<IoOperationOptions>,
    ) -> BufferedReadResult {
        self.0.read_into_async(buffer, count, options).await
    }
    pub fn close(self) -> StreamOperationResult {
        self.0.close()
    }
}
pub trait AsyncByteWriterProtocol: Send + Sync {
    fn write_async(
        &self,
        data: Vec<u8>,
        options: Option<IoOperationOptions>,
    ) -> std::pin::Pin<Box<dyn Future<Output = WriteResult> + Send + '_>>;
    fn write_all_async(
        &self,
        data: Vec<u8>,
        options: Option<IoOperationOptions>,
    ) -> std::pin::Pin<Box<dyn Future<Output = WriteResult> + Send + '_>>;
    fn close(self: Box<Self>) -> StreamOperationResult;
}
pub struct AsyncByteWriter(Box<dyn AsyncByteWriterProtocol>);
impl AsyncByteWriter {
    pub async fn write_async(
        &self,
        data: Vec<u8>,
        options: Option<IoOperationOptions>,
    ) -> WriteResult {
        self.0.write_async(data, options).await
    }
    pub async fn write_all_async(
        &self,
        data: Vec<u8>,
        options: Option<IoOperationOptions>,
    ) -> WriteResult {
        self.0.write_all_async(data, options).await
    }
    pub fn close(self) -> StreamOperationResult {
        self.0.close()
    }
}
pub struct ByteReader {
    __terrane_constructed: bool,
    pub handle: Option<TerranePlatformStreamHandle>,
}
impl ByteReader {
    pub fn terrane_construct(handle: TerranePlatformStreamHandle) -> Self {
        let mut __terrane_constructed_value = Self {
            __terrane_constructed: false,
            handle: None,
        };
        __terrane_constructed_value.construct(handle);
        __terrane_constructed_value.__terrane_constructed = true;
        __terrane_constructed_value
    }
    pub fn construct(&mut self, handle: TerranePlatformStreamHandle) {
        {
            let __terrane_value: TerranePlatformStreamHandle = handle;
            self.handle = Some(__terrane_value);
        }
    }
    pub fn read(&self, count: terrane_int_support::Int) -> ReadResult {
        let raw: TerranePlatformReadResult;
        raw = terrane_platform_read(
            &self.handle.as_ref().expect("required field initialized"),
            count,
        );
        return ReadResult::terrane_construct(
            raw.data.clone(),
            raw.completed.clone(),
            raw.end,
            raw.failed,
            raw.message.clone(),
            false,
        );
    }
    pub fn read_exact(&self, count: terrane_int_support::Int) -> ReadResult {
        let mut data: Vec<u8>;
        let mut completed: terrane_int_support::Int;
        let mut end: bool;
        let mut failed: bool;
        let mut message: String;
        let mut part: TerranePlatformReadResult;
        data = Vec::<u8>::from([]);
        completed = terrane_int_support::Int::from(0_i128);
        end = false;
        failed = false;
        message = String::from("");
        while completed < count && !end && !failed {
            part = terrane_platform_read(
                &self.handle.as_ref().expect("required field initialized"),
                &count - &completed,
            );
            data = {
                let mut bytes = data;
                let part_0: Vec<u8> = part.data.clone();
                let additional = match [part_0.len()]
                    .into_iter()
                    .try_fold(0usize, usize::checked_add)
                {
                    Some(length) => length,
                    None => std::process::abort(),
                };
                if bytes.try_reserve(additional).is_err() {
                    std::process::abort();
                }
                bytes.extend(part_0);
                bytes
            };
            completed = completed.clone() + part.completed.clone();
            end = part.end;
            failed = part.failed;
            message = part.message.clone();
            if part.completed.clone() == terrane_int_support::Int::from(0_i128)
                && !part.end && !part.failed
            {
                failed = true;
                message = String::from("stream read made no progress");
            }
        }
        if end && completed < count && !failed {
            failed = true;
            message = String::from("stream ended before exact byte count");
        }
        return ReadResult::terrane_construct(
            data,
            completed.clone(),
            end,
            failed,
            message,
            false,
        );
    }
    pub fn read_all(&self, count: terrane_int_support::Int) -> ReadResult {
        let mut data: Vec<u8>;
        let mut completed: terrane_int_support::Int;
        let mut end: bool;
        let mut failed: bool;
        let mut message: String;
        let mut part: TerranePlatformReadResult;
        data = Vec::<u8>::from([]);
        completed = terrane_int_support::Int::from(0_i128);
        end = false;
        failed = false;
        message = String::from("");
        while completed < count && !end && !failed {
            part = terrane_platform_read(
                &self.handle.as_ref().expect("required field initialized"),
                &count - &completed,
            );
            data = {
                let mut bytes = data;
                let part_0: Vec<u8> = part.data.clone();
                let additional = match [part_0.len()]
                    .into_iter()
                    .try_fold(0usize, usize::checked_add)
                {
                    Some(length) => length,
                    None => std::process::abort(),
                };
                if bytes.try_reserve(additional).is_err() {
                    std::process::abort();
                }
                bytes.extend(part_0);
                bytes
            };
            completed = completed.clone() + part.completed.clone();
            end = part.end;
            failed = part.failed;
            message = part.message.clone();
            if part.completed.clone() == terrane_int_support::Int::from(0_i128)
                && !part.end && !part.failed
            {
                failed = true;
                message = String::from("stream read made no progress");
            }
        }
        return ReadResult::terrane_construct(
            data,
            completed.clone(),
            end,
            failed,
            message,
            false,
        );
    }
    pub async fn read_async(
        &self,
        count: terrane_int_support::Int,
        options: Option<IoOperationOptions>,
    ) -> ReadResult {
        let operation_timeout: terrane_int_support::Int;
        let operation_token: Option<TerranePlatformCapability>;
        let raw: TerranePlatformReadResult;
        operation_timeout = operation_deadline(options.clone());
        operation_token = operation_cancellation(options);
        raw = __terrane_await(
                terrane_platform_read_async(
                    &self.handle.as_ref().expect("required field initialized"),
                    count,
                    operation_timeout,
                    operation_token.as_ref(),
                ),
            )
            .await;
        return ReadResult::terrane_construct(
            raw.data.clone(),
            raw.completed.clone(),
            raw.end,
            raw.failed,
            raw.message.clone(),
            raw.deadline_exceeded,
        );
    }
    pub async fn __terrane_shared_async_read_async(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
        count: terrane_int_support::Int,
        options: Option<IoOperationOptions>,
    ) -> ReadResult {
        let operation_timeout: terrane_int_support::Int;
        let operation_token: Option<TerranePlatformCapability>;
        let raw: TerranePlatformReadResult;
        operation_timeout = operation_deadline(options.clone());
        operation_token = operation_cancellation(options);
        raw = __terrane_await(
                terrane_platform_read_async(
                    &{
                        let __terrane_snapshot = __terrane_shared_handle
                            .lock()
                            .expect("shared async receiver lock poisoned")
                            .handle
                            .as_ref()
                            .expect("required field initialized")
                            .clone();
                        __terrane_snapshot
                    },
                    count,
                    operation_timeout,
                    operation_token.as_ref(),
                ),
            )
            .await;
        return ReadResult::terrane_construct(
            raw.data.clone(),
            raw.completed.clone(),
            raw.end,
            raw.failed,
            raw.message.clone(),
            raw.deadline_exceeded,
        );
    }
    pub async fn read_exact_async(
        &self,
        count: terrane_int_support::Int,
        options: Option<IoOperationOptions>,
    ) -> ReadResult {
        let mut progress: ExactReadProgress;
        let mut data: Vec<u8>;
        let mut part: ReadResult;
        if count < terrane_int_support::Int::from(0_i128) {
            return {
                let __terrane_shared_argument_0 = count.clone();
                let __terrane_shared_argument_1 = options;
                __terrane_await(
                        self
                            .read_async(
                                __terrane_shared_argument_0,
                                __terrane_shared_argument_1,
                            ),
                    )
                    .await
            };
        }
        progress = ExactReadProgress::terrane_construct(count.clone());
        data = Vec::<u8>::from([]);
        while progress.pending() {
            part = {
                let __terrane_shared_argument_0 = progress.remaining();
                let __terrane_shared_argument_1 = options.clone();
                __terrane_await(
                        self
                            .read_async(
                                __terrane_shared_argument_0,
                                __terrane_shared_argument_1,
                            ),
                    )
                    .await
            };
            data = {
                let mut bytes = data;
                let part_0: Vec<u8> = part.data;
                let additional = match [part_0.len()]
                    .into_iter()
                    .try_fold(0usize, usize::checked_add)
                {
                    Some(length) => length,
                    None => std::process::abort(),
                };
                if bytes.try_reserve(additional).is_err() {
                    std::process::abort();
                }
                bytes.extend(part_0);
                bytes
            };
            {
                let __terrane_shared_argument_0 = part.completed.clone();
                let __terrane_shared_argument_1 = part.end;
                let __terrane_shared_argument_2 = part.failed;
                let __terrane_shared_argument_3 = part.deadline_exceeded;
                let __terrane_shared_argument_4 = part.message.clone();
                progress
                    .advance(
                        __terrane_shared_argument_0,
                        __terrane_shared_argument_1,
                        __terrane_shared_argument_2,
                        __terrane_shared_argument_3,
                        __terrane_shared_argument_4,
                    )
            };
        }
        return {
            let __terrane_shared_argument_0 = data;
            progress.result(__terrane_shared_argument_0)
        };
    }
    pub async fn __terrane_shared_async_read_exact_async(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
        count: terrane_int_support::Int,
        options: Option<IoOperationOptions>,
    ) -> ReadResult {
        let mut progress: ExactReadProgress;
        let mut data: Vec<u8>;
        let mut part: ReadResult;
        if count < terrane_int_support::Int::from(0_i128) {
            return {
                let __terrane_shared_call_handle = __terrane_shared_handle.clone();
                let __terrane_shared_argument_0 = count.clone();
                let __terrane_shared_argument_1 = options;
                __terrane_await(
                        ByteReader::__terrane_shared_async_read_async(
                            __terrane_shared_call_handle,
                            __terrane_shared_argument_0,
                            __terrane_shared_argument_1,
                        ),
                    )
                    .await
            };
        }
        progress = ExactReadProgress::terrane_construct(count.clone());
        data = Vec::<u8>::from([]);
        while progress.pending() {
            part = {
                let __terrane_shared_call_handle = __terrane_shared_handle.clone();
                let __terrane_shared_argument_0 = progress.remaining();
                let __terrane_shared_argument_1 = options.clone();
                __terrane_await(
                        ByteReader::__terrane_shared_async_read_async(
                            __terrane_shared_call_handle,
                            __terrane_shared_argument_0,
                            __terrane_shared_argument_1,
                        ),
                    )
                    .await
            };
            data = {
                let mut bytes = data;
                let part_0: Vec<u8> = part.data;
                let additional = match [part_0.len()]
                    .into_iter()
                    .try_fold(0usize, usize::checked_add)
                {
                    Some(length) => length,
                    None => std::process::abort(),
                };
                if bytes.try_reserve(additional).is_err() {
                    std::process::abort();
                }
                bytes.extend(part_0);
                bytes
            };
            {
                let __terrane_shared_argument_0 = part.completed.clone();
                let __terrane_shared_argument_1 = part.end;
                let __terrane_shared_argument_2 = part.failed;
                let __terrane_shared_argument_3 = part.deadline_exceeded;
                let __terrane_shared_argument_4 = part.message.clone();
                progress
                    .advance(
                        __terrane_shared_argument_0,
                        __terrane_shared_argument_1,
                        __terrane_shared_argument_2,
                        __terrane_shared_argument_3,
                        __terrane_shared_argument_4,
                    )
            };
        }
        return {
            let __terrane_shared_argument_0 = data;
            progress.result(__terrane_shared_argument_0)
        };
    }
    pub async fn read_into_async(
        &self,
        buffer: OwnedReadBuffer,
        count: terrane_int_support::Int,
        options: Option<IoOperationOptions>,
    ) -> BufferedReadResult {
        let operation_timeout: terrane_int_support::Int;
        let operation_token: Option<TerranePlatformCapability>;
        let raw: TerranePlatformResult;
        let completed: terrane_int_support::Int;
        let end: bool;
        let failed: bool;
        let message: String;
        let deadline_exceeded: bool;
        operation_timeout = operation_deadline(options.clone());
        operation_token = operation_cancellation(options);
        raw = __terrane_await(
                terrane_platform_stream_read_into_async(
                    &self.handle.as_ref().expect("required field initialized"),
                    &buffer.handle.as_ref().expect("required field initialized"),
                    count.clone(),
                    operation_timeout.clone(),
                    operation_token.as_ref(),
                ),
            )
            .await;
        completed = terrane_platform_result_int(&raw);
        end = terrane_platform_result_bool(&raw);
        failed = terrane_platform_result_failed(&raw);
        message = terrane_platform_result_message(&raw);
        deadline_exceeded = terrane_platform_result_deadline_exceeded(&raw);
        return BufferedReadResult::terrane_construct(
            buffer,
            completed.clone(),
            end,
            failed,
            message,
            deadline_exceeded,
        );
    }
    pub async fn __terrane_shared_async_read_into_async(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
        buffer: OwnedReadBuffer,
        count: terrane_int_support::Int,
        options: Option<IoOperationOptions>,
    ) -> BufferedReadResult {
        let operation_timeout: terrane_int_support::Int;
        let operation_token: Option<TerranePlatformCapability>;
        let raw: TerranePlatformResult;
        let completed: terrane_int_support::Int;
        let end: bool;
        let failed: bool;
        let message: String;
        let deadline_exceeded: bool;
        operation_timeout = operation_deadline(options.clone());
        operation_token = operation_cancellation(options);
        raw = __terrane_await(
                terrane_platform_stream_read_into_async(
                    &{
                        let __terrane_snapshot = __terrane_shared_handle
                            .lock()
                            .expect("shared async receiver lock poisoned")
                            .handle
                            .as_ref()
                            .expect("required field initialized")
                            .clone();
                        __terrane_snapshot
                    },
                    &buffer.handle.as_ref().expect("required field initialized"),
                    count.clone(),
                    operation_timeout.clone(),
                    operation_token.as_ref(),
                ),
            )
            .await;
        completed = terrane_platform_result_int(&raw);
        end = terrane_platform_result_bool(&raw);
        failed = terrane_platform_result_failed(&raw);
        message = terrane_platform_result_message(&raw);
        deadline_exceeded = terrane_platform_result_deadline_exceeded(&raw);
        return BufferedReadResult::terrane_construct(
            buffer,
            completed.clone(),
            end,
            failed,
            message,
            deadline_exceeded,
        );
    }
    pub fn text(&self, codec: terrane_string_support::Encoding) -> TextReader {
        return TextReader::terrane_construct(
            self.handle.as_ref().expect("required field initialized").clone(),
            codec,
        );
    }
    pub fn close(self) -> StreamOperationResult {
        let raw: TerranePlatformUnitResult;
        raw = terrane_platform_close(
            &self.handle.as_ref().expect("required field initialized"),
        );
        return StreamOperationResult::terrane_construct(
            raw.failed,
            raw.message.clone(),
            false,
        );
    }
    pub fn destruct(&mut self) {
        terrane_platform_release(
            &self.handle.as_ref().expect("required field initialized"),
        );
    }
}
impl AsyncByteReaderProtocol for ByteReader {
    fn read_async(
        &self,
        count: terrane_int_support::Int,
        options: Option<IoOperationOptions>,
    ) -> std::pin::Pin<Box<dyn Future<Output = ReadResult> + Send + '_>> {
        Box::pin(async move { ByteReader::read_async(&*self, count, options).await })
    }
    fn read_exact_async(
        &self,
        count: terrane_int_support::Int,
        options: Option<IoOperationOptions>,
    ) -> std::pin::Pin<Box<dyn Future<Output = ReadResult> + Send + '_>> {
        Box::pin(async move {
            ByteReader::read_exact_async(&*self, count, options).await
        })
    }
    fn read_into_async(
        &self,
        buffer: OwnedReadBuffer,
        count: terrane_int_support::Int,
        options: Option<IoOperationOptions>,
    ) -> std::pin::Pin<Box<dyn Future<Output = BufferedReadResult> + Send + '_>> {
        Box::pin(async move {
            ByteReader::read_into_async(&*self, buffer, count, options).await
        })
    }
    fn close(self: Box<Self>) -> StreamOperationResult {
        ByteReader::close(*self)
    }
}
impl From<ByteReader> for AsyncByteReader {
    fn from(value: ByteReader) -> Self {
        Self(Box::new(value))
    }
}
impl Drop for ByteReader {
    fn drop(&mut self) {
        if !self.__terrane_constructed {
            return;
        }
        self.destruct();
    }
}
pub struct ByteWriter {
    __terrane_constructed: bool,
    pub handle: Option<TerranePlatformStreamHandle>,
}
impl ByteWriter {
    pub fn terrane_construct(handle: TerranePlatformStreamHandle) -> Self {
        let mut __terrane_constructed_value = Self {
            __terrane_constructed: false,
            handle: None,
        };
        __terrane_constructed_value.construct(handle);
        __terrane_constructed_value.__terrane_constructed = true;
        __terrane_constructed_value
    }
    pub fn construct(&mut self, handle: TerranePlatformStreamHandle) {
        {
            let __terrane_value: TerranePlatformStreamHandle = handle;
            self.handle = Some(__terrane_value);
        }
    }
    pub fn write(&self, data: Vec<u8>) -> WriteResult {
        let offset: i64;
        let raw: TerranePlatformWriteResult;
        offset = 0;
        raw = terrane_platform_write(
            &self.handle.as_ref().expect("required field initialized"),
            &data,
            terrane_int_support::Int::from(offset.clone()),
        );
        return WriteResult::terrane_construct(
            data,
            raw.completed.clone(),
            raw.failed,
            raw.message.clone(),
            false,
        );
    }
    pub fn write_all(&self, data: Vec<u8>) -> WriteResult {
        let mut completed: terrane_int_support::Int;
        let mut failed: bool;
        let mut message: String;
        let mut part: TerranePlatformWriteResult;
        completed = terrane_int_support::Int::from(0_i128);
        failed = false;
        message = String::from("");
        while completed < terrane_int_support::Int::from(data.len() as i128) && !failed {
            part = terrane_platform_write(
                &self.handle.as_ref().expect("required field initialized"),
                &data,
                terrane_int_support::Int::from(completed.clone()),
            );
            completed = completed.clone() + part.completed.clone();
            failed = part.failed;
            message = part.message.clone();
            if part.completed.clone() == terrane_int_support::Int::from(0_i128)
                && !part.failed
            {
                failed = true;
                message = String::from("stream write made no progress");
            }
        }
        return WriteResult::terrane_construct(
            data,
            completed.clone(),
            failed,
            message,
            false,
        );
    }
    pub fn resume(&self, prior: WriteResult) -> WriteResult {
        let raw: TerranePlatformWriteResult;
        if terrane_int_support::Int::from(prior.data.len() as i128)
            == terrane_int_support::Int::from(0_i128)
        {
            return prior;
        }
        raw = terrane_platform_write(
            &self.handle.as_ref().expect("required field initialized"),
            &prior.data,
            terrane_int_support::Int::from(prior.completed.clone()),
        );
        return WriteResult::terrane_construct(
            prior.data.clone(),
            prior.completed.clone() + raw.completed.clone(),
            raw.failed,
            raw.message.clone(),
            false,
        );
    }
    pub async fn write_async(
        &self,
        data: Vec<u8>,
        options: Option<IoOperationOptions>,
    ) -> WriteResult {
        let operation_timeout: terrane_int_support::Int;
        let operation_token: Option<TerranePlatformCapability>;
        let raw: TerranePlatformWriteResult;
        operation_timeout = operation_deadline(options.clone());
        operation_token = operation_cancellation(options);
        raw = __terrane_await(
                terrane_platform_write_async(
                    &self.handle.as_ref().expect("required field initialized"),
                    data,
                    terrane_int_support::Int::from(0_i128),
                    operation_timeout,
                    operation_token.as_ref(),
                ),
            )
            .await;
        return WriteResult::terrane_construct(
            raw.data.clone(),
            raw.completed.clone(),
            raw.failed,
            raw.message.clone(),
            raw.deadline_exceeded,
        );
    }
    pub async fn __terrane_shared_async_write_async(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
        data: Vec<u8>,
        options: Option<IoOperationOptions>,
    ) -> WriteResult {
        let operation_timeout: terrane_int_support::Int;
        let operation_token: Option<TerranePlatformCapability>;
        let raw: TerranePlatformWriteResult;
        operation_timeout = operation_deadline(options.clone());
        operation_token = operation_cancellation(options);
        raw = __terrane_await(
                terrane_platform_write_async(
                    &{
                        let __terrane_snapshot = __terrane_shared_handle
                            .lock()
                            .expect("shared async receiver lock poisoned")
                            .handle
                            .as_ref()
                            .expect("required field initialized")
                            .clone();
                        __terrane_snapshot
                    },
                    data,
                    terrane_int_support::Int::from(0_i128),
                    operation_timeout,
                    operation_token.as_ref(),
                ),
            )
            .await;
        return WriteResult::terrane_construct(
            raw.data.clone(),
            raw.completed.clone(),
            raw.failed,
            raw.message.clone(),
            raw.deadline_exceeded,
        );
    }
    pub async fn write_all_async(
        &self,
        mut data: Vec<u8>,
        options: Option<IoOperationOptions>,
    ) -> WriteResult {
        let mut progress: WriteProgress;
        let mut operation_timeout: terrane_int_support::Int;
        let mut operation_token: Option<TerranePlatformCapability>;
        let mut part: TerranePlatformWriteResult;
        progress = WriteProgress::terrane_construct();
        while {
            let __terrane_shared_argument_0 = terrane_int_support::Int::from(
                data.len() as i128,
            );
            progress.pending(__terrane_shared_argument_0)
        } {
            operation_timeout = operation_deadline(options.clone());
            operation_token = operation_cancellation(options.clone());
            part = __terrane_await(
                    terrane_platform_write_async(
                        &self.handle.as_ref().expect("required field initialized"),
                        data,
                        progress.completed.clone(),
                        operation_timeout,
                        operation_token.as_ref(),
                    ),
                )
                .await;
            {
                let __terrane_shared_argument_0 = part.completed.clone();
                let __terrane_shared_argument_1 = part.failed;
                let __terrane_shared_argument_2 = part.deadline_exceeded;
                let __terrane_shared_argument_3 = part.message.clone();
                progress
                    .advance(
                        __terrane_shared_argument_0,
                        __terrane_shared_argument_1,
                        __terrane_shared_argument_2,
                        __terrane_shared_argument_3,
                    )
            };
            data = part.data.clone();
        }
        return {
            let __terrane_shared_argument_0 = data;
            progress.result(__terrane_shared_argument_0)
        };
    }
    pub async fn __terrane_shared_async_write_all_async(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
        mut data: Vec<u8>,
        options: Option<IoOperationOptions>,
    ) -> WriteResult {
        let mut progress: WriteProgress;
        let mut operation_timeout: terrane_int_support::Int;
        let mut operation_token: Option<TerranePlatformCapability>;
        let mut part: TerranePlatformWriteResult;
        progress = WriteProgress::terrane_construct();
        while {
            let __terrane_shared_argument_0 = terrane_int_support::Int::from(
                data.len() as i128,
            );
            progress.pending(__terrane_shared_argument_0)
        } {
            operation_timeout = operation_deadline(options.clone());
            operation_token = operation_cancellation(options.clone());
            part = __terrane_await(
                    terrane_platform_write_async(
                        &{
                            let __terrane_snapshot = __terrane_shared_handle
                                .lock()
                                .expect("shared async receiver lock poisoned")
                                .handle
                                .as_ref()
                                .expect("required field initialized")
                                .clone();
                            __terrane_snapshot
                        },
                        data,
                        progress.completed.clone(),
                        operation_timeout,
                        operation_token.as_ref(),
                    ),
                )
                .await;
            {
                let __terrane_shared_argument_0 = part.completed.clone();
                let __terrane_shared_argument_1 = part.failed;
                let __terrane_shared_argument_2 = part.deadline_exceeded;
                let __terrane_shared_argument_3 = part.message.clone();
                progress
                    .advance(
                        __terrane_shared_argument_0,
                        __terrane_shared_argument_1,
                        __terrane_shared_argument_2,
                        __terrane_shared_argument_3,
                    )
            };
            data = part.data.clone();
        }
        return {
            let __terrane_shared_argument_0 = data;
            progress.result(__terrane_shared_argument_0)
        };
    }
    pub fn text(&self, codec: terrane_string_support::Encoding) -> TextWriter {
        return TextWriter::terrane_construct(
            self.handle.as_ref().expect("required field initialized").clone(),
            codec,
        );
    }
    pub fn flush(&self) -> StreamOperationResult {
        let raw: TerranePlatformUnitResult;
        raw = terrane_platform_flush(
            &self.handle.as_ref().expect("required field initialized"),
        );
        return StreamOperationResult::terrane_construct(
            raw.failed,
            raw.message.clone(),
            false,
        );
    }
    pub fn sync_data(&self) -> StreamOperationResult {
        let raw: TerranePlatformUnitResult;
        raw = terrane_platform_sync_data(
            &self.handle.as_ref().expect("required field initialized"),
        );
        return StreamOperationResult::terrane_construct(
            raw.failed,
            raw.message.clone(),
            false,
        );
    }
    pub fn sync_all(&self) -> StreamOperationResult {
        let raw: TerranePlatformUnitResult;
        raw = terrane_platform_sync_all(
            &self.handle.as_ref().expect("required field initialized"),
        );
        return StreamOperationResult::terrane_construct(
            raw.failed,
            raw.message.clone(),
            false,
        );
    }
    pub fn close(self) -> StreamOperationResult {
        let raw: TerranePlatformUnitResult;
        raw = terrane_platform_close(
            &self.handle.as_ref().expect("required field initialized"),
        );
        return StreamOperationResult::terrane_construct(
            raw.failed,
            raw.message.clone(),
            false,
        );
    }
    pub fn destruct(&mut self) {
        terrane_platform_release(
            &self.handle.as_ref().expect("required field initialized"),
        );
    }
}
impl AsyncByteWriterProtocol for ByteWriter {
    fn write_async(
        &self,
        data: Vec<u8>,
        options: Option<IoOperationOptions>,
    ) -> std::pin::Pin<Box<dyn Future<Output = WriteResult> + Send + '_>> {
        Box::pin(async move { ByteWriter::write_async(&*self, data, options).await })
    }
    fn write_all_async(
        &self,
        data: Vec<u8>,
        options: Option<IoOperationOptions>,
    ) -> std::pin::Pin<Box<dyn Future<Output = WriteResult> + Send + '_>> {
        Box::pin(async move { ByteWriter::write_all_async(&*self, data, options).await })
    }
    fn close(self: Box<Self>) -> StreamOperationResult {
        ByteWriter::close(*self)
    }
}
impl From<ByteWriter> for AsyncByteWriter {
    fn from(value: ByteWriter) -> Self {
        Self(Box::new(value))
    }
}
impl Drop for ByteWriter {
    fn drop(&mut self) {
        if !self.__terrane_constructed {
            return;
        }
        self.destruct();
    }
}
pub struct TextReader {
    __terrane_constructed: bool,
    pub handle: Option<TerranePlatformStreamHandle>,
    pub codec: terrane_string_support::Encoding,
}
impl TextReader {
    pub fn terrane_construct(
        handle: TerranePlatformStreamHandle,
        codec: terrane_string_support::Encoding,
    ) -> Self {
        let mut __terrane_constructed_value = Self {
            __terrane_constructed: false,
            handle: None,
            codec: terrane_string_support::Encoding::Utf8,
        };
        __terrane_constructed_value.construct(handle, codec);
        __terrane_constructed_value.__terrane_constructed = true;
        __terrane_constructed_value
    }
    pub fn construct(
        &mut self,
        handle: TerranePlatformStreamHandle,
        codec: terrane_string_support::Encoding,
    ) {
        {
            let __terrane_value: TerranePlatformStreamHandle = handle;
            self.handle = Some(__terrane_value);
        }
        {
            let __terrane_value: terrane_string_support::Encoding = codec;
            self.codec = __terrane_value;
        }
    }
    pub fn read(
        &self,
        count: terrane_int_support::Int,
    ) -> Result<TextReadResult, TerraneError> {
        let raw: TerranePlatformReadResult;
        let text: String;
        raw = terrane_platform_read(
            &self.handle.as_ref().expect("required field initialized"),
            count,
        );
        text = {
            let __terrane_string_argument_0 = self.codec;
            __terrane_raised_err(
                terrane_string_support::decode(&raw.data, __terrane_string_argument_0),
                174 /* terrane-site: core/streams.trn:381:23-381:50 */,
            )?
        };
        return Ok(
            TextReadResult::terrane_construct(
                text,
                raw.completed.clone(),
                raw.end,
                raw.failed,
                raw.message.clone(),
            ),
        );
    }
    pub fn read_exact(
        &self,
        count: terrane_int_support::Int,
    ) -> Result<TextReadResult, TerraneError> {
        let mut data: Vec<u8>;
        let mut completed: terrane_int_support::Int;
        let mut end: bool;
        let mut failed: bool;
        let mut message: String;
        let mut part: TerranePlatformReadResult;
        let text: String;
        data = Vec::<u8>::from([]);
        completed = terrane_int_support::Int::from(0_i128);
        end = false;
        failed = false;
        message = String::from("");
        while completed < count && !end && !failed {
            part = terrane_platform_read(
                &self.handle.as_ref().expect("required field initialized"),
                &count - &completed,
            );
            data = {
                let mut bytes = data;
                let part_0: Vec<u8> = part.data.clone();
                let additional = match [part_0.len()]
                    .into_iter()
                    .try_fold(0usize, usize::checked_add)
                {
                    Some(length) => length,
                    None => std::process::abort(),
                };
                if bytes.try_reserve(additional).is_err() {
                    std::process::abort();
                }
                bytes.extend(part_0);
                bytes
            };
            completed = completed.clone() + part.completed.clone();
            end = part.end;
            failed = part.failed;
            message = part.message.clone();
            if part.completed.clone() == terrane_int_support::Int::from(0_i128)
                && !part.end && !part.failed
            {
                failed = true;
                message = String::from("stream read made no progress");
            }
        }
        if end && completed < count && !failed {
            failed = true;
            message = String::from("stream ended before exact byte count");
        }
        text = {
            let __terrane_string_argument_0 = self.codec;
            __terrane_raised_err(
                terrane_string_support::decode(&data, __terrane_string_argument_0),
                175 /* terrane-site: core/streams.trn:403:23-403:46 */,
            )?
        };
        return Ok(
            TextReadResult::terrane_construct(
                text,
                completed.clone(),
                end,
                failed,
                message,
            ),
        );
    }
    pub fn read_all(
        &self,
        limit: terrane_int_support::Int,
    ) -> Result<TextReadResult, TerraneError> {
        let mut data: Vec<u8>;
        let mut completed: terrane_int_support::Int;
        let mut end: bool;
        let mut failed: bool;
        let mut message: String;
        let mut part: TerranePlatformReadResult;
        let text: String;
        data = Vec::<u8>::from([]);
        completed = terrane_int_support::Int::from(0_i128);
        end = false;
        failed = false;
        message = String::from("");
        while completed < limit && !end && !failed {
            part = terrane_platform_read(
                &self.handle.as_ref().expect("required field initialized"),
                &limit - &completed,
            );
            data = {
                let mut bytes = data;
                let part_0: Vec<u8> = part.data.clone();
                let additional = match [part_0.len()]
                    .into_iter()
                    .try_fold(0usize, usize::checked_add)
                {
                    Some(length) => length,
                    None => std::process::abort(),
                };
                if bytes.try_reserve(additional).is_err() {
                    std::process::abort();
                }
                bytes.extend(part_0);
                bytes
            };
            completed = completed.clone() + part.completed.clone();
            end = part.end;
            failed = part.failed;
            message = part.message.clone();
            if part.completed.clone() == terrane_int_support::Int::from(0_i128)
                && !part.end && !part.failed
            {
                failed = true;
                message = String::from("stream read made no progress");
            }
        }
        text = {
            let __terrane_string_argument_0 = self.codec;
            __terrane_raised_err(
                terrane_string_support::decode(&data, __terrane_string_argument_0),
                176 /* terrane-site: core/streams.trn:422:23-422:46 */,
            )?
        };
        return Ok(
            TextReadResult::terrane_construct(
                text,
                completed.clone(),
                end,
                failed,
                message,
            ),
        );
    }
    pub async fn read_async(
        &self,
        count: terrane_int_support::Int,
    ) -> Result<TextReadResult, TerraneError> {
        let raw: TerranePlatformReadResult;
        let text: String;
        raw = __terrane_await(
                terrane_platform_read_async(
                    &self.handle.as_ref().expect("required field initialized"),
                    count,
                    -terrane_int_support::Int::from(1_i128),
                    None.as_ref(),
                ),
            )
            .await;
        text = {
            let __terrane_string_argument_0 = self.codec;
            __terrane_raised_err(
                terrane_string_support::decode(&raw.data, __terrane_string_argument_0),
                177 /* terrane-site: core/streams.trn:427:23-427:50 */,
            )?
        };
        return Ok(
            TextReadResult::terrane_construct(
                text,
                raw.completed.clone(),
                raw.end,
                raw.failed,
                raw.message.clone(),
            ),
        );
    }
    pub async fn __terrane_shared_async_read_async(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
        count: terrane_int_support::Int,
    ) -> Result<TextReadResult, TerraneError> {
        let raw: TerranePlatformReadResult;
        let text: String;
        raw = __terrane_await(
                terrane_platform_read_async(
                    &{
                        let __terrane_snapshot = __terrane_shared_handle
                            .lock()
                            .expect("shared async receiver lock poisoned")
                            .handle
                            .as_ref()
                            .expect("required field initialized")
                            .clone();
                        __terrane_snapshot
                    },
                    count,
                    -terrane_int_support::Int::from(1_i128),
                    None.as_ref(),
                ),
            )
            .await;
        text = {
            let __terrane_string_argument_0 = {
                let __terrane_snapshot = __terrane_shared_handle
                    .lock()
                    .expect("shared async receiver lock poisoned")
                    .codec
                    .clone();
                __terrane_snapshot
            };
            __terrane_raised_err(
                terrane_string_support::decode(&raw.data, __terrane_string_argument_0),
                177 /* terrane-site: core/streams.trn:427:23-427:50 */,
            )?
        };
        return Ok(
            TextReadResult::terrane_construct(
                text,
                raw.completed.clone(),
                raw.end,
                raw.failed,
                raw.message.clone(),
            ),
        );
    }
    pub fn close(self) -> StreamOperationResult {
        let raw: TerranePlatformUnitResult;
        raw = terrane_platform_close(
            &self.handle.as_ref().expect("required field initialized"),
        );
        return StreamOperationResult::terrane_construct(
            raw.failed,
            raw.message.clone(),
            false,
        );
    }
    pub fn destruct(&mut self) {
        terrane_platform_release(
            &self.handle.as_ref().expect("required field initialized"),
        );
    }
}
impl Drop for TextReader {
    fn drop(&mut self) {
        if !self.__terrane_constructed {
            return;
        }
        self.destruct();
    }
}
pub struct TextWriter {
    __terrane_constructed: bool,
    pub handle: Option<TerranePlatformStreamHandle>,
    pub codec: terrane_string_support::Encoding,
}
impl TextWriter {
    pub fn terrane_construct(
        handle: TerranePlatformStreamHandle,
        codec: terrane_string_support::Encoding,
    ) -> Self {
        let mut __terrane_constructed_value = Self {
            __terrane_constructed: false,
            handle: None,
            codec: terrane_string_support::Encoding::Utf8,
        };
        __terrane_constructed_value.construct(handle, codec);
        __terrane_constructed_value.__terrane_constructed = true;
        __terrane_constructed_value
    }
    pub fn construct(
        &mut self,
        handle: TerranePlatformStreamHandle,
        codec: terrane_string_support::Encoding,
    ) {
        {
            let __terrane_value: TerranePlatformStreamHandle = handle;
            self.handle = Some(__terrane_value);
        }
        {
            let __terrane_value: terrane_string_support::Encoding = codec;
            self.codec = __terrane_value;
        }
    }
    pub fn write(&self, text: String) -> WriteResult {
        let data: Vec<u8>;
        let offset: i64;
        let raw: TerranePlatformWriteResult;
        data = {
            let __terrane_string_argument_0 = self.codec;
            terrane_string_support::encode(&text, __terrane_string_argument_0)
        };
        offset = 0;
        raw = terrane_platform_write(
            &self.handle.as_ref().expect("required field initialized"),
            &data,
            terrane_int_support::Int::from(offset.clone()),
        );
        return WriteResult::terrane_construct(
            data,
            raw.completed.clone(),
            raw.failed,
            raw.message.clone(),
            false,
        );
    }
    pub fn write_all(&self, text: String) -> WriteResult {
        let data: Vec<u8>;
        let mut completed: terrane_int_support::Int;
        let mut failed: bool;
        let mut message: String;
        let mut part: TerranePlatformWriteResult;
        data = {
            let __terrane_string_argument_0 = self.codec;
            terrane_string_support::encode(&text, __terrane_string_argument_0)
        };
        completed = terrane_int_support::Int::from(0_i128);
        failed = false;
        message = String::from("");
        while completed < terrane_int_support::Int::from(data.len() as i128) && !failed {
            part = terrane_platform_write(
                &self.handle.as_ref().expect("required field initialized"),
                &data,
                terrane_int_support::Int::from(completed.clone()),
            );
            completed = completed.clone() + part.completed.clone();
            failed = part.failed;
            message = part.message.clone();
            if part.completed.clone() == terrane_int_support::Int::from(0_i128)
                && !part.failed
            {
                failed = true;
                message = String::from("stream write made no progress");
            }
        }
        return WriteResult::terrane_construct(
            data,
            completed.clone(),
            failed,
            message,
            false,
        );
    }
    pub fn resume(&self, prior: WriteResult) -> WriteResult {
        let raw: TerranePlatformWriteResult;
        if terrane_int_support::Int::from(prior.data.len() as i128)
            == terrane_int_support::Int::from(0_i128)
        {
            return prior;
        }
        raw = terrane_platform_write(
            &self.handle.as_ref().expect("required field initialized"),
            &prior.data,
            terrane_int_support::Int::from(prior.completed.clone()),
        );
        return WriteResult::terrane_construct(
            prior.data.clone(),
            prior.completed.clone() + raw.completed.clone(),
            raw.failed,
            raw.message.clone(),
            false,
        );
    }
    pub fn line(&self, text: String) -> WriteResult {
        return {
            let __terrane_shared_argument_0 = {
                let mut __terrane_text = String::with_capacity(1);
                terrane_scalar_support::ScalarDisplay::write_scalar(
                    &text,
                    &mut __terrane_text,
                );
                __terrane_text.push_str("\n");
                __terrane_text
            };
            self.write_all(__terrane_shared_argument_0)
        };
    }
    pub async fn write_async(&self, text: String) -> WriteResult {
        return {
            let __terrane_shared_argument_0 = text;
            self.write(__terrane_shared_argument_0)
        };
    }
    pub async fn __terrane_shared_async_write_async(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
        text: String,
    ) -> WriteResult {
        return {
            let __terrane_shared_argument_0 = text;
            let __terrane_call_result = __terrane_shared_handle
                .lock()
                .expect("shared async receiver lock poisoned")
                .write(__terrane_shared_argument_0);
            __terrane_call_result
        };
    }
    pub fn flush(&self) -> StreamOperationResult {
        let raw: TerranePlatformUnitResult;
        raw = terrane_platform_flush(
            &self.handle.as_ref().expect("required field initialized"),
        );
        return StreamOperationResult::terrane_construct(
            raw.failed,
            raw.message.clone(),
            false,
        );
    }
    pub fn sync_data(&self) -> StreamOperationResult {
        let raw: TerranePlatformUnitResult;
        raw = terrane_platform_sync_data(
            &self.handle.as_ref().expect("required field initialized"),
        );
        return StreamOperationResult::terrane_construct(
            raw.failed,
            raw.message.clone(),
            false,
        );
    }
    pub fn sync_all(&self) -> StreamOperationResult {
        let raw: TerranePlatformUnitResult;
        raw = terrane_platform_sync_all(
            &self.handle.as_ref().expect("required field initialized"),
        );
        return StreamOperationResult::terrane_construct(
            raw.failed,
            raw.message.clone(),
            false,
        );
    }
    pub fn close(self) -> StreamOperationResult {
        let raw: TerranePlatformUnitResult;
        raw = terrane_platform_close(
            &self.handle.as_ref().expect("required field initialized"),
        );
        return StreamOperationResult::terrane_construct(
            raw.failed,
            raw.message.clone(),
            false,
        );
    }
    pub fn destruct(&mut self) {
        terrane_platform_release(
            &self.handle.as_ref().expect("required field initialized"),
        );
    }
}
impl Drop for TextWriter {
    fn drop(&mut self) {
        if !self.__terrane_constructed {
            return;
        }
        self.destruct();
    }
}
pub fn stdin() -> ByteReader {
    return ByteReader::terrane_construct(terrane_platform_acquire_stdin());
}
pub fn stdout() -> ByteWriter {
    return ByteWriter::terrane_construct(terrane_platform_acquire_stdout());
}
pub fn stderr() -> ByteWriter {
    return ByteWriter::terrane_construct(terrane_platform_acquire_stderr());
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
                    TerraneErrorKind::Custom(DescriptorId(3)),
                    message,
                    rendered,
                    178 /* terrane-site: core/time.trn:62:13-62:45 */,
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
                    TerraneErrorKind::Custom(DescriptorId(3)),
                    message,
                    rendered,
                    179 /* terrane-site: core/time.trn:38:13-38:45 */,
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
                    TerraneErrorKind::Custom(DescriptorId(3)),
                    message,
                    rendered,
                    180 /* terrane-site: core/time.trn:43:13-43:45 */,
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
                    TerraneErrorKind::Custom(DescriptorId(3)),
                    message,
                    rendered,
                    181 /* terrane-site: core/time.trn:48:13-48:45 */,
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
                    TerraneErrorKind::Custom(DescriptorId(3)),
                    message,
                    rendered,
                    182 /* terrane-site: core/time.trn:53:13-53:45 */,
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
                    TerraneErrorKind::Custom(DescriptorId(3)),
                    message,
                    rendered,
                    183 /* terrane-site: core/time.trn:76:13-76:45 */,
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
                    TerraneErrorKind::Custom(DescriptorId(3)),
                    message,
                    rendered,
                    184 /* terrane-site: core/time.trn:105:13-105:45 */,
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
                    TerraneErrorKind::Custom(DescriptorId(3)),
                    message,
                    rendered,
                    185 /* terrane-site: core/time.trn:161:13-161:45 */,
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
                    TerraneErrorKind::Custom(DescriptorId(3)),
                    message,
                    rendered,
                    186 /* terrane-site: core/time.trn:172:13-172:45 */,
                )
            });
        }
        return Ok(Ticker::terrane_construct(period));
    }
}
// Source: core/io.trn
// Namespace: core/io
#[derive(Clone)]
pub struct CancellationToken {
    pub handle: TerranePlatformCapability,
}
impl CancellationToken {
    pub fn terrane_construct() -> Self {
        Self {
            handle: terrane_platform_cancellation_token(),
        }
    }
}
#[derive(Clone)]
pub struct IoOperationResult {
    pub failed: bool,
    pub deadline_exceeded: bool,
    pub message: String,
}
impl IoOperationResult {
    pub fn terrane_construct(
        failed: bool,
        deadline_exceeded: bool,
        message: String,
    ) -> Self {
        let mut __terrane_constructed_value = Self {
            failed: false,
            deadline_exceeded: false,
            message: String::from(""),
        };
        __terrane_constructed_value.construct(failed, deadline_exceeded, message);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, failed: bool, deadline_exceeded: bool, message: String) {
        {
            let __terrane_value: bool = failed;
            self.failed = __terrane_value;
        }
        {
            let __terrane_value: bool = deadline_exceeded;
            self.deadline_exceeded = __terrane_value;
        }
        {
            let __terrane_value: String = message;
            self.message = __terrane_value;
        }
    }
}
pub fn cancel_operation(cancellation: CancellationToken) -> IoOperationResult {
    let raw: TerranePlatformResult;
    raw = terrane_platform_cancel(&cancellation.handle);
    return IoOperationResult::terrane_construct(
        terrane_platform_result_failed(&raw),
        terrane_platform_result_deadline_exceeded(&raw),
        terrane_platform_result_message(&raw),
    );
}
#[derive(Clone)]
pub struct IoOperationOptions {
    pub deadline: Option<Deadline>,
    pub cancellation: Option<CancellationToken>,
}
impl IoOperationOptions {
    pub fn terrane_construct(
        requested: Option<Deadline>,
        cancellation: Option<CancellationToken>,
    ) -> Self {
        let mut __terrane_constructed_value = Self {
            deadline: None,
            cancellation: None,
        };
        __terrane_constructed_value.construct(requested, cancellation);
        __terrane_constructed_value
    }
    pub fn construct(
        &mut self,
        requested: Option<Deadline>,
        cancellation: Option<CancellationToken>,
    ) {
        {
            let __terrane_value: Option<Deadline> = requested;
            self.deadline = __terrane_value;
        }
        {
            let __terrane_value: Option<CancellationToken> = cancellation;
            self.cancellation = __terrane_value;
        }
    }
}
pub fn operation_cancellation(
    options: Option<IoOperationOptions>,
) -> Option<TerranePlatformCapability> {
    let selected: Option<CancellationToken>;
    if (&options).is_some() {
        selected = match &options {
            Some(value) => value,
            _ => unreachable!("flow-proven storage refinement"),
        }
            .cancellation
            .clone();
        if (&selected).is_some() {
            return Some(
                match &selected {
                    Some(value) => value,
                    _ => unreachable!("flow-proven storage refinement"),
                }
                    .handle
                    .clone(),
            );
        }
    }
    return None;
}
pub fn operation_deadline(
    options: Option<IoOperationOptions>,
) -> terrane_int_support::Int {
    let selected: Option<Deadline>;
    let remaining: Option<Duration>;
    if (&options).is_some() {
        selected = match &options {
            Some(value) => value,
            _ => unreachable!("flow-proven storage refinement"),
        }
            .deadline
            .clone();
        if (&selected).is_some() {
            remaining = match &selected {
                Some(value) => value,
                _ => unreachable!("flow-proven storage refinement"),
            }
                .remaining();
            if (&remaining).is_some() {
                return match &remaining {
                    Some(value) => value,
                    _ => unreachable!("flow-proven storage refinement"),
                }
                    .total_nanoseconds
                    .clone();
            }
            return terrane_int_support::Int::from(0_i128);
        }
    }
    return terrane_int_support::Int::from(-1_i128);
}
