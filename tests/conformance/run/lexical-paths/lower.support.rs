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
    pub static FILES: [&str; 1] = ["core/paths.trn"];
    pub static FUNCTIONS: [&str; 6] = [
        "/core/filesystem/paths::path-components",
        "/core/filesystem/paths::normalise-path",
        "/core/filesystem/paths::path-name",
        "/core/filesystem/paths::path-parent",
        "/core/filesystem/paths::path-stem",
        "/core/filesystem/paths::path-extension",
    ];
    pub static SITES: [Site; 22] = [
        /* terrane-site-row: site 0: /core/filesystem/paths::path-components (core/paths.trn:16:22-16:27) */
        { Site { function: 0, file: 0, line: 16, column: 22, end_line: 16, end_column: 27 } },
        /* terrane-site-row: site 1: /core/filesystem/paths::path-components (core/paths.trn:16:16-16:28) */
        { Site { function: 0, file: 0, line: 16, column: 16, end_line: 16, end_column: 28 } },
        /* terrane-site-row: site 2: /core/filesystem/paths::normalise-path (core/paths.trn:32:22-32:32) */
        { Site { function: 1, file: 0, line: 32, column: 22, end_line: 32, end_column: 32 } },
        /* terrane-site-row: site 3: /core/filesystem/paths::normalise-path (core/paths.trn:32:16-32:33) */
        { Site { function: 1, file: 0, line: 32, column: 16, end_line: 32, end_column: 33 } },
        /* terrane-site-row: site 4: /core/filesystem/paths::normalise-path (core/paths.trn:35:39-35:48) */
        { Site { function: 1, file: 0, line: 35, column: 39, end_line: 35, end_column: 48 } },
        /* terrane-site-row: site 5: /core/filesystem/paths::normalise-path (core/paths.trn:35:34-35:49) */
        { Site { function: 1, file: 0, line: 35, column: 34, end_line: 35, end_column: 49 } },
        /* terrane-site-row: site 6: /core/filesystem/paths::normalise-path (core/paths.trn:40:29-40:50) */
        { Site { function: 1, file: 0, line: 40, column: 29, end_line: 40, end_column: 50 } },
        /* terrane-site-row: site 7: /core/filesystem/paths::normalise-path (core/paths.trn:46:21-46:42) */
        { Site { function: 1, file: 0, line: 46, column: 21, end_line: 46, end_column: 42 } },
        /* terrane-site-row: site 8: /core/filesystem/paths::normalise-path (core/paths.trn:56:38-56:43) */
        { Site { function: 1, file: 0, line: 56, column: 38, end_line: 56, end_column: 43 } },
        /* terrane-site-row: site 9: /core/filesystem/paths::normalise-path (core/paths.trn:56:33-56:44) */
        { Site { function: 1, file: 0, line: 56, column: 33, end_line: 56, end_column: 44 } },
        /* terrane-site-row: site 10: /core/filesystem/paths::path-name (core/paths.trn:69:18-69:34) */
        { Site { function: 2, file: 0, line: 69, column: 18, end_line: 69, end_column: 34 } },
        /* terrane-site-row: site 11: /core/filesystem/paths::path-name (core/paths.trn:69:12-69:35) */
        { Site { function: 2, file: 0, line: 69, column: 12, end_line: 69, end_column: 35 } },
        /* terrane-site-row: site 12: /core/filesystem/paths::path-parent (core/paths.trn:83:39-83:44) */
        { Site { function: 3, file: 0, line: 83, column: 39, end_line: 83, end_column: 44 } },
        /* terrane-site-row: site 13: /core/filesystem/paths::path-parent (core/paths.trn:83:33-83:45) */
        { Site { function: 3, file: 0, line: 83, column: 33, end_line: 83, end_column: 45 } },
        /* terrane-site-row: site 14: /core/filesystem/paths::path-stem (core/paths.trn:95:38-95:39) */
        { Site { function: 4, file: 0, line: 95, column: 38, end_line: 95, end_column: 39 } },
        /* terrane-site-row: site 15: /core/filesystem/paths::path-stem (core/paths.trn:95:31-95:40) */
        { Site { function: 4, file: 0, line: 95, column: 31, end_line: 95, end_column: 40 } },
        /* terrane-site-row: site 16: /core/filesystem/paths::path-stem (core/paths.trn:102:40-102:45) */
        { Site { function: 4, file: 0, line: 102, column: 40, end_line: 102, end_column: 45 } },
        /* terrane-site-row: site 17: /core/filesystem/paths::path-stem (core/paths.trn:102:33-102:46) */
        { Site { function: 4, file: 0, line: 102, column: 33, end_line: 102, end_column: 46 } },
        /* terrane-site-row: site 18: /core/filesystem/paths::path-extension (core/paths.trn:111:38-111:39) */
        { Site { function: 5, file: 0, line: 111, column: 38, end_line: 111, end_column: 39 } },
        /* terrane-site-row: site 19: /core/filesystem/paths::path-extension (core/paths.trn:111:31-111:40) */
        { Site { function: 5, file: 0, line: 111, column: 31, end_line: 111, end_column: 40 } },
        /* terrane-site-row: site 20: /core/filesystem/paths::path-extension (core/paths.trn:113:19-113:36) */
        { Site { function: 5, file: 0, line: 113, column: 19, end_line: 113, end_column: 36 } },
        /* terrane-site-row: site 21: /core/filesystem/paths::path-extension (core/paths.trn:113:12-113:37) */
        { Site { function: 5, file: 0, line: 113, column: 12, end_line: 113, end_column: 37 } },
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
// Source: core/paths.trn
// Namespace: core/filesystem/paths
#[derive(Clone)]
pub struct Path {
    pub text: String,
}
impl Path {
    pub fn terrane_construct(input: String) -> Self {
        let mut __terrane_constructed_value = Self { text: String::from("") };
        __terrane_constructed_value.construct(input);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, input: String) {
        {
            let __terrane_value: String = input;
            self.text = __terrane_value;
        }
    }
}
pub fn path_components(subject: Path) -> terrane_collection_support::List<String> {
    let parts: Vec<String>;
    let mut result: terrane_collection_support::List<String>;
    let mut index: terrane_int_support::Int;
    let mut part: String;
    parts = {
        let __terrane_string_argument_0 = "/";
        terrane_string_support::split(
            &subject.text,
            &std::convert::AsRef::<str>::as_ref(&__terrane_string_argument_0),
        )
    };
    result = terrane_collection_support::List::<String>::new(vec![]);
    index = terrane_int_support::Int::from(0_i128);
    {
        let __terrane_list_append_0 = result.make_unique();
        while index < terrane_int_support::Int::from(parts.len() as i128) {
            part = __terrane_raised(
                {
                    let __terrane_index = __terrane_raised(
                        terrane_collection_support::index_from_int(&index.clone()),
                        0 /* terrane-site: core/paths.trn:16:22-16:27 */,
                    );
                    parts
                        .get(__terrane_index)
                        .cloned()
                        .ok_or_else(|| terrane_collection_support::IndexError::from_usize(
                            __terrane_index,
                        ))
                },
                1 /* terrane-site: core/paths.trn:16:16-16:28 */,
            );
            if part.as_str() != "" {
                {
                    let __terrane_collection_argument_0 = part;
                    __terrane_list_append_0.push(__terrane_collection_argument_0);
                };
            }
            index = &index + &terrane_int_support::Int::from(1_i128);
        }
    }
    return result;
}
pub fn path_is_absolute(subject: Path) -> bool {
    return {
        let __terrane_string_argument_0 = "/";
        subject
            .text
            .starts_with(
                std::convert::AsRef::<str>::as_ref(&__terrane_string_argument_0),
            )
    };
}
pub fn normalise_path(subject: Path) -> Path {
    let parts: Vec<String>;
    let absolute: bool;
    let mut kept: terrane_collection_support::List<String>;
    let mut count: terrane_int_support::Int;
    let mut part_index: terrane_int_support::Int;
    let mut part: String;
    let mut result: String;
    let mut index: terrane_int_support::Int;
    parts = {
        let __terrane_string_argument_0 = "/";
        terrane_string_support::split(
            &subject.text,
            &std::convert::AsRef::<str>::as_ref(&__terrane_string_argument_0),
        )
    };
    absolute = path_is_absolute(subject);
    kept = terrane_collection_support::List::<String>::new(vec![]);
    count = terrane_int_support::Int::from(0_i128);
    part_index = terrane_int_support::Int::from(0_i128);
    while part_index < terrane_int_support::Int::from(parts.len() as i128) {
        part = __terrane_raised(
            {
                let __terrane_index = __terrane_raised(
                    terrane_collection_support::index_from_int(&part_index.clone()),
                    2 /* terrane-site: core/paths.trn:32:22-32:32 */,
                );
                parts
                    .get(__terrane_index)
                    .cloned()
                    .ok_or_else(|| terrane_collection_support::IndexError::from_usize(
                        __terrane_index,
                    ))
            },
            3 /* terrane-site: core/paths.trn:32:16-32:33 */,
        );
        if part.as_str() != "" && part.as_str() != "." {
            if part.as_str() == ".." {
                if count > terrane_int_support::Int::from(0_i128)
                    && {
                        let __terrane_index = __terrane_raised(
                            terrane_collection_support::index_from_int(
                                &(&count - &terrane_int_support::Int::from(1_i128)),
                            ),
                            4 /* terrane-site: core/paths.trn:35:39-35:48 */,
                        );
                        __terrane_raised(
                            kept.get_or_error(__terrane_index),
                            5 /* terrane-site: core/paths.trn:35:34-35:49 */,
                        )
                    }
                        .as_str() != ".."
                {
                    count = &count - &terrane_int_support::Int::from(1_i128);
                } else {
                    if !absolute {
                        if count < terrane_int_support::Int::from(kept.length()) {
                            {
                                let __terrane_collection_argument_0 = __terrane_raised(
                                    terrane_collection_support::index_from_int(&count.clone()),
                                    6 /* terrane-site: core/paths.trn:40:29-40:50 */,
                                );
                                let __terrane_collection_argument_1 = part;
                                __terrane_raised(
                                    kept
                                        .set(
                                            __terrane_collection_argument_0,
                                            __terrane_collection_argument_1,
                                        ),
                                    6 /* terrane-site: core/paths.trn:40:29-40:50 */,
                                );
                            };
                        } else {
                            {
                                let __terrane_collection_argument_0 = part;
                                kept.append(__terrane_collection_argument_0);
                            };
                        }
                        count = &count + &terrane_int_support::Int::from(1_i128);
                    }
                }
            } else {
                if count < terrane_int_support::Int::from(kept.length()) {
                    {
                        let __terrane_collection_argument_0 = __terrane_raised(
                            terrane_collection_support::index_from_int(&count.clone()),
                            7 /* terrane-site: core/paths.trn:46:21-46:42 */,
                        );
                        let __terrane_collection_argument_1 = part;
                        __terrane_raised(
                            kept
                                .set(
                                    __terrane_collection_argument_0,
                                    __terrane_collection_argument_1,
                                ),
                            7 /* terrane-site: core/paths.trn:46:21-46:42 */,
                        );
                    };
                } else {
                    {
                        let __terrane_collection_argument_0 = part;
                        kept.append(__terrane_collection_argument_0);
                    };
                }
                count = &count + &terrane_int_support::Int::from(1_i128);
            }
        }
        part_index = &part_index + &terrane_int_support::Int::from(1_i128);
    }
    result = String::from("");
    index = terrane_int_support::Int::from(0_i128);
    while index < count {
        if result.as_str() != "" {
            result = {
                let mut __terrane_text = String::with_capacity(1);
                terrane_scalar_support::ScalarDisplay::write_scalar(
                    &result,
                    &mut __terrane_text,
                );
                __terrane_text.push_str("/");
                __terrane_text
            };
        }
        result = {
            let mut __terrane_text = String::with_capacity(0);
            terrane_scalar_support::ScalarDisplay::write_scalar(
                &result,
                &mut __terrane_text,
            );
            terrane_scalar_support::ScalarDisplay::write_scalar(
                &{
                    let __terrane_index = __terrane_raised(
                        terrane_collection_support::index_from_int(&index.clone()),
                        8 /* terrane-site: core/paths.trn:56:38-56:43 */,
                    );
                    __terrane_raised(
                        kept.get_or_error(__terrane_index),
                        9 /* terrane-site: core/paths.trn:56:33-56:44 */,
                    )
                },
                &mut __terrane_text,
            );
            __terrane_text
        };
        index = &index + &terrane_int_support::Int::from(1_i128);
    }
    if absolute {
        result = {
            let mut __terrane_text = String::with_capacity(1);
            __terrane_text.push_str("/");
            terrane_scalar_support::ScalarDisplay::write_scalar(
                &result,
                &mut __terrane_text,
            );
            __terrane_text
        };
    }
    if result.as_str() == "" && absolute {
        result = String::from("/");
    }
    return Path::terrane_construct(result);
}
pub fn path_name(subject: Path) -> String {
    let normal: Path;
    let parts: terrane_collection_support::List<String>;
    normal = normalise_path(subject);
    parts = path_components(normal);
    if terrane_int_support::Int::from(parts.length())
        == terrane_int_support::Int::from(0_i128)
    {
        return String::from("");
    }
    return {
        let __terrane_index = __terrane_raised(
            terrane_collection_support::index_from_int(
                &(terrane_int_support::Int::from(parts.length())
                    - terrane_int_support::Int::from(1_i128)),
            ),
            10 /* terrane-site: core/paths.trn:69:18-69:34 */,
        );
        __terrane_raised(
            parts.get_or_error(__terrane_index),
            11 /* terrane-site: core/paths.trn:69:12-69:35 */,
        )
    };
}
pub fn path_parent(subject: Path) -> Path {
    let normal: Path;
    let parts: terrane_collection_support::List<String>;
    let mut result: String;
    let mut index: terrane_int_support::Int;
    let absolute: bool;
    normal = normalise_path(subject);
    parts = path_components(normal.clone());
    if terrane_int_support::Int::from(parts.length())
        == terrane_int_support::Int::from(0_i128)
    {
        return normal;
    }
    if terrane_int_support::Int::from(parts.length())
        == terrane_int_support::Int::from(1_i128) && !path_is_absolute(normal.clone())
    {
        return Path::terrane_construct(String::from("."));
    }
    result = String::from("");
    index = terrane_int_support::Int::from(0_i128);
    while index
        < terrane_int_support::Int::from(parts.length())
            - terrane_int_support::Int::from(1_i128)
    {
        if result.as_str() != "" {
            result = {
                let mut __terrane_text = String::with_capacity(1);
                terrane_scalar_support::ScalarDisplay::write_scalar(
                    &result,
                    &mut __terrane_text,
                );
                __terrane_text.push_str("/");
                __terrane_text
            };
        }
        result = {
            let mut __terrane_text = String::with_capacity(0);
            terrane_scalar_support::ScalarDisplay::write_scalar(
                &result,
                &mut __terrane_text,
            );
            terrane_scalar_support::ScalarDisplay::write_scalar(
                &{
                    let __terrane_index = __terrane_raised(
                        terrane_collection_support::index_from_int(&index.clone()),
                        12 /* terrane-site: core/paths.trn:83:39-83:44 */,
                    );
                    __terrane_raised(
                        parts.get_or_error(__terrane_index),
                        13 /* terrane-site: core/paths.trn:83:33-83:45 */,
                    )
                },
                &mut __terrane_text,
            );
            __terrane_text
        };
        index = &index + &terrane_int_support::Int::from(1_i128);
    }
    absolute = path_is_absolute(normal);
    if absolute {
        result = {
            let mut __terrane_text = String::with_capacity(1);
            __terrane_text.push_str("/");
            terrane_scalar_support::ScalarDisplay::write_scalar(
                &result,
                &mut __terrane_text,
            );
            __terrane_text
        };
    }
    return Path::terrane_construct(result);
}
pub fn path_stem(subject: Path) -> String {
    let current: String;
    let pieces: Vec<String>;
    let mut result: String;
    let mut index: terrane_int_support::Int;
    current = path_name(subject);
    pieces = {
        let __terrane_string_argument_0 = ".";
        terrane_string_support::split(
            &current,
            &std::convert::AsRef::<str>::as_ref(&__terrane_string_argument_0),
        )
    };
    if terrane_int_support::Int::from(pieces.len() as i128)
        <= terrane_int_support::Int::from(1_i128)
    {
        return current;
    }
    if terrane_int_support::Int::from(pieces.len() as i128)
        == terrane_int_support::Int::from(2_i128)
        && __terrane_raised(
                {
                    let __terrane_index = __terrane_raised(
                        terrane_collection_support::index_from_int(
                            &terrane_int_support::Int::from(0_i128),
                        ),
                        14 /* terrane-site: core/paths.trn:95:38-95:39 */,
                    );
                    pieces
                        .get(__terrane_index)
                        .cloned()
                        .ok_or_else(|| terrane_collection_support::IndexError::from_usize(
                            __terrane_index,
                        ))
                },
                15 /* terrane-site: core/paths.trn:95:31-95:40 */,
            )
            .as_str() == ""
    {
        return current;
    }
    result = String::from("");
    index = terrane_int_support::Int::from(0_i128);
    while index
        < terrane_int_support::Int::from(pieces.len() as i128)
            - terrane_int_support::Int::from(1_i128)
    {
        if index > terrane_int_support::Int::from(0_i128) {
            result = {
                let mut __terrane_text = String::with_capacity(1);
                terrane_scalar_support::ScalarDisplay::write_scalar(
                    &result,
                    &mut __terrane_text,
                );
                __terrane_text.push_str(".");
                __terrane_text
            };
        }
        result = {
            let mut __terrane_text = String::with_capacity(0);
            terrane_scalar_support::ScalarDisplay::write_scalar(
                &result,
                &mut __terrane_text,
            );
            terrane_scalar_support::ScalarDisplay::write_scalar(
                &__terrane_raised(
                    {
                        let __terrane_index = __terrane_raised(
                            terrane_collection_support::index_from_int(&index.clone()),
                            16 /* terrane-site: core/paths.trn:102:40-102:45 */,
                        );
                        pieces
                            .get(__terrane_index)
                            .cloned()
                            .ok_or_else(|| terrane_collection_support::IndexError::from_usize(
                                __terrane_index,
                            ))
                    },
                    17 /* terrane-site: core/paths.trn:102:33-102:46 */,
                ),
                &mut __terrane_text,
            );
            __terrane_text
        };
        index = &index + &terrane_int_support::Int::from(1_i128);
    }
    return result;
}
pub fn path_extension(subject: Path) -> String {
    let current: String;
    let pieces: Vec<String>;
    current = path_name(subject);
    pieces = {
        let __terrane_string_argument_0 = ".";
        terrane_string_support::split(
            &current,
            &std::convert::AsRef::<str>::as_ref(&__terrane_string_argument_0),
        )
    };
    if terrane_int_support::Int::from(pieces.len() as i128)
        <= terrane_int_support::Int::from(1_i128)
    {
        return String::from("");
    }
    if terrane_int_support::Int::from(pieces.len() as i128)
        == terrane_int_support::Int::from(2_i128)
        && __terrane_raised(
                {
                    let __terrane_index = __terrane_raised(
                        terrane_collection_support::index_from_int(
                            &terrane_int_support::Int::from(0_i128),
                        ),
                        18 /* terrane-site: core/paths.trn:111:38-111:39 */,
                    );
                    pieces
                        .get(__terrane_index)
                        .cloned()
                        .ok_or_else(|| terrane_collection_support::IndexError::from_usize(
                            __terrane_index,
                        ))
                },
                19 /* terrane-site: core/paths.trn:111:31-111:40 */,
            )
            .as_str() == ""
    {
        return String::from("");
    }
    return __terrane_raised(
        {
            let __terrane_index = __terrane_raised(
                terrane_collection_support::index_from_int(
                    &(terrane_int_support::Int::from(pieces.len() as i128)
                        - terrane_int_support::Int::from(1_i128)),
                ),
                20 /* terrane-site: core/paths.trn:113:19-113:36 */,
            );
            pieces
                .get(__terrane_index)
                .cloned()
                .ok_or_else(|| terrane_collection_support::IndexError::from_usize(
                    __terrane_index,
                ))
        },
        21 /* terrane-site: core/paths.trn:113:12-113:37 */,
    );
}
pub fn join_path(base: Path, child: Path) -> Path {
    let absolute: bool;
    let mut joined: String;
    let combined: Path;
    absolute = path_is_absolute(child.clone());
    if absolute {
        return normalise_path(child);
    }
    joined = base.text.clone();
    if joined.as_str() != ""
        && !{
            let __terrane_string_argument_0 = "/";
            joined
                .ends_with(
                    std::convert::AsRef::<str>::as_ref(&__terrane_string_argument_0),
                )
        }
    {
        joined = {
            let mut __terrane_text = String::with_capacity(1);
            terrane_scalar_support::ScalarDisplay::write_scalar(
                &joined,
                &mut __terrane_text,
            );
            __terrane_text.push_str("/");
            __terrane_text
        };
    }
    joined = {
        let mut __terrane_text = String::with_capacity(0);
        terrane_scalar_support::ScalarDisplay::write_scalar(
            &joined,
            &mut __terrane_text,
        );
        terrane_scalar_support::ScalarDisplay::write_scalar(
            &child.text,
            &mut __terrane_text,
        );
        __terrane_text
    };
    combined = Path::terrane_construct(joined);
    return normalise_path(combined);
}
