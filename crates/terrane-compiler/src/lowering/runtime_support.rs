use super::prelude::*;
use crate::checked_program::walk::global_binding;

pub(super) fn descriptor_runtime_module() -> GeneratedModule {
    GeneratedModule {
        name: "reflection",
        source_files: Vec::new(),
        items: vec![Item::generated(
            "#[allow(dead_code)]\n\
             #[derive(Clone, Copy)]\n\
             struct TerraneFieldMetadata {\n\
                 name: &'static str,\n\
                 external_name: &'static str,\n\
                 defaulted: bool,\n\
                 optional: bool,\n\
                 secret: bool,\n\
             }\n\
             #[allow(dead_code)]\n\
             #[derive(Clone, Copy)]\n\
             struct TerraneDescriptor {\n\
                 identity: &'static str,\n\
                 name: &'static str,\n\
                 kind: &'static str,\n\
                 inherently_identity_bearing: bool,\n\
                 fields: &'static [TerraneFieldMetadata],\n\
             }\n",
        )],
    }
}

pub(super) fn builtin_error_types_module() -> GeneratedModule {
    // Concrete built-ins are nominal effect descriptors, not separately
    // constructible payloads. Raised errors still use the TerraneError envelope.
    let mut types = String::from("pub mod __terrane_builtin_errors {\n");
    for name in crate::semantics::BUILTIN_ERROR_NAMES {
        writeln!(
            types,
            "    #[derive(Clone)]\n    pub enum {} {{}}",
            rust_object_name(name)
        )
        .unwrap();
    }
    types.push_str("}\n");
    GeneratedModule {
        name: "builtin-error-types",
        source_files: Vec::new(),
        items: vec![Item::generated(&types)],
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "the generated error runtime remains directly reviewable as one canonical Rust template"
)]
pub(super) fn emit_error_support(
    output: &mut String,
    has_custom_throwable: bool,
    has_dependency: bool,
    uses_float_coercion_error: bool,
    registry: &LoweringRegistry,
) {
    output.push_str(indoc! {r#"
        type TerraneSite = u32;
        const TERRANE_NO_SITE: TerraneSite = u32::MAX;
        #[allow(
            dead_code,
            reason = "custom descriptors are absent from some lowered programs"
        )]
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
    "#});
    if has_custom_throwable {
        output.push_str("    Custom(DescriptorId),\n");
    }
    output.push_str(indoc! {r#"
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
    "#});
    if has_custom_throwable {
        output.push_str(
            "                Self::Custom(descriptor) => __terrane_error_registry::DESCRIPTORS[usize::from(descriptor.0)],\n",
        );
    }
    output.push_str(indoc! {r#"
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
                    Self::ReplaceError => "replacement search and replacement lists have different lengths",
                    Self::IndexError => "collection index is out of range",
                    Self::MissingKey => "collection key is absent",
                    Self::ResourceError => {
                        "integer shift count cannot be represented on this target"
                    }
                    Self::SourceError => "source error",
    "#});
    if has_custom_throwable {
        output.push_str("            Self::Custom(_) => \"source error\",\n");
    }
    output.push_str(indoc! {r#"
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
        const _: () = assert!(std::mem::size_of::<TerraneError>() == 16);
        #[cfg(target_pointer_width = "64")]
        const _: () = assert!(std::mem::size_of::<Result<i64, TerraneError>>() == 16);
        #[allow(
            dead_code,
            reason = "one canonical runtime implementation serves every lowered error shape"
        )]
        impl TerraneError {
            #[cold]
            #[inline(never)]
            fn raised(kind: TerraneErrorKind, origin: TerraneSite) -> Self {
                Self {
                    kind,
                    origin,
                    detail: None,
                }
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
                    detail: Some(std::boxed::Box::new(TerraneErrorDetail {
                        message: Some(message.into()),
                        rendered_message: None,
                        cause: None,
                        frames: Vec::new(),
                        structured: Vec::new(),
                    })),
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
                    detail: Some(std::boxed::Box::new(TerraneErrorDetail {
                        message: Some(message.into()),
                        rendered_message,
                        cause: None,
                        frames: Vec::new(),
                        structured: Vec::new(),
                    })),
                }
            }
    "#});
    if has_custom_throwable {
        output.push_str(indoc! {r"
            #[cold]
            #[inline(never)]
            fn custom_raised(
                descriptor: DescriptorId,
                message: impl Into<String>,
                origin: TerraneSite,
            ) -> Self {
                Self::raised_with_message(TerraneErrorKind::Custom(descriptor), message, origin)
            }
        "});
    }
    output.push_str(indoc! {r#"
            #[cold]
            #[inline(never)]
            fn with_cause(mut self, cause: TerraneError) -> Self {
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
                    frames.extend(
                        detail
                            .frames
                            .iter()
                            .map(|frame| __terrane_trace::render(*frame)),
                    );
                }
                frames
            }
            fn with_structured_details(mut self, structured: Vec<String>) -> Self {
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
                    .structured = structured;
                self
            }
            fn structured_details(&self) -> &[String] {
                self.detail
                    .as_deref()
                    .map_or(&[], |detail| detail.structured.as_slice())
            }
            #[cold]
            #[inline(never)]
            fn render(&self) -> String {
                let mut rendered = format!("{}: {}", self.kind.display_name(), self.rendered_message());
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
    "#});
    if uses_float_coercion_error {
        output.push_str(indoc! {r"
        impl TerraneRaised for terrane_int_support::CoercionError {
            fn raised(self, origin: TerraneSite) -> TerraneError {
                TerraneError::raised_with_message(
                    TerraneErrorKind::CoercionError,
                    self.to_string(),
                    origin,
                )
            }
        }
        "});
    }
    output.push_str(indoc! {r#"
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
                match $result {
                    Ok(value) => value,
                    Err(error) => {
                        return TerraneCompletion::Error(__terrane_fresh_error(error, $origin));
                    }
                }
            };
        }
        #[allow(
            dead_code,
            reason = "terminating propagation is absent from some lowered programs"
        )]
        #[inline]
        fn __terrane_traced<T>(
            result: Result<T, TerraneError>,
            frame: TerraneSite,
        ) -> T {
            result.unwrap_or_else(|error| __terrane_uncaught(__terrane_trace_error(error, frame)))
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
                match $result {
                    Ok(value) => value,
                    Err(error) => {
                        return TerraneCompletion::Error(__terrane_trace_error(error, $frame));
                    }
                }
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
    "#});
    // Source operands already have an origin and any intervening trace frames.
    // Raw ABI conversions and panics still need the macro invocation's site.
    if registry.uses_macro_operand_errors.get() {
        output.push_str(indoc! {r"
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
        "});
    }
    if has_dependency {
        let error_descriptor =
            registry.register_descriptor("/core/errors::dependency-error", "dependency-error");
        let panic_descriptor =
            registry.register_descriptor("/core/errors::dependency-panic", "dependency-panic");
        writeln!(
            output,
            "#[allow(dead_code, reason = \"a projected dependency may expose no Result members\")]\nconst TERRANE_DEPENDENCY_ERROR: DescriptorId = DescriptorId({error_descriptor});\n#[allow(dead_code, reason = \"panic catching may be disabled or not crossed\")]\nconst TERRANE_DEPENDENCY_PANIC: DescriptorId = DescriptorId({panic_descriptor});"
        )
        .expect("writing to a String cannot fail");
        output.push_str(indoc! {r#"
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
                TerraneForeignError(TerraneError::custom_raised(
                    TERRANE_DEPENDENCY_PANIC,
                    format!("Rust dependency `{crate_name}` member `{member}` panicked: {detail}"),
                    TERRANE_NO_SITE,
                ))
            }
        "#});
    }
    emit_site_tables(output, registry);
}

pub(super) fn emit_site_tables(output: &mut String, registry: &LoweringRegistry) {
    let files = registry.files.borrow();
    let functions = registry.functions.borrow();
    let sites = registry.sites.borrow();
    let descriptors = registry.descriptors.borrow();
    output.push_str(indoc! {r#"
        mod __terrane_error_registry {
            #[allow(dead_code, reason = "custom descriptors are absent from some programs")]
    "#});
    writeln!(
        output,
        "    pub static DESCRIPTORS: [&str; {}] = [",
        descriptors.len()
    )
    .expect("writing to a String cannot fail");
    for (identity, _) in descriptors.iter() {
        writeln!(output, "        {identity:?},").expect("writing to a String cannot fail");
    }
    output.push_str("    ];\n}\n");
    output.push_str(indoc! {r"
        mod __terrane_trace {
            pub struct Site {
                pub function: u32,
                pub file: u32,
                pub line: u32,
                pub column: u32,
                pub end_line: u32,
                pub end_column: u32,
            }
    "});
    writeln!(output, "    pub static FILES: [&str; {}] = [", files.len())
        .expect("writing to a String cannot fail");
    for file in files.iter() {
        writeln!(output, "        {file:?},").expect("writing to a String cannot fail");
    }
    output.push_str("    ];\n");
    writeln!(
        output,
        "    pub static FUNCTIONS: [&str; {}] = [",
        functions.len()
    )
    .expect("writing to a String cannot fail");
    for function in functions.iter() {
        writeln!(output, "        {function:?},").expect("writing to a String cannot fail");
    }
    output.push_str("    ];\n");
    writeln!(output, "    pub static SITES: [Site; {}] = [", sites.len())
        .expect("writing to a String cannot fail");
    for (id, site) in sites.iter().enumerate() {
        let function = &functions[usize::try_from(site.function).expect("u32 must fit usize")];
        let file = &files[usize::try_from(site.file).expect("u32 must fit usize")];
        writeln!(
            output,
            "        __terrane_site_row!({:?}; {:?}),",
            format!("site {id}: {function} ({file}:{}:{}-{}:{})", site.line, site.column, site.end_line, site.end_column),
            format!(
                "Site {{ function: {}, file: {}, line: {}, column: {}, end_line: {}, end_column: {} }}",
                site.function,
                site.file,
                site.line,
                site.column,
                site.end_line,
                site.end_column,
            ),
        )
        .expect("writing to a String cannot fail");
    }
    output.push_str(indoc! {r#"
            ];
            #[cold]
            #[inline(never)]
            pub fn render(site: u32) -> String {
                let site = &SITES[usize::try_from(site).expect("site id must fit usize")];
                format!(
                    "{} ({}:{}:{}-{}:{})",
                    FUNCTIONS[usize::try_from(site.function).expect("function id must fit usize")],
                    FILES[usize::try_from(site.file).expect("file id must fit usize")],
                    site.line,
                    site.column,
                    site.end_line,
                    site.end_column,
                )
            }
        }
    "#});
}

pub(super) fn emit_global_storage(
    package: &SemanticPackage,
    registry: &LoweringRegistry,
    output: &mut String,
) {
    for (name, symbol) in &package.globals {
        if symbol.kind != SymbolKind::Binding {
            continue;
        }
        let Some(span) = symbol.declaration_span else {
            continue;
        };
        let Some(unit) = package
            .units
            .iter()
            .find(|unit| unit.source.id() == span.file)
        else {
            continue;
        };
        let Some(binding) = global_binding(unit, span) else {
            continue;
        };
        let mut emitter = Emitter::new(registry, package, unit, false);
        let scalar = match unit
            .typed_bindings
            .iter()
            .find(|binding| binding.span == span)
            .map(|binding| &binding.value_type)
        {
            Some(ValueType::Scalar(scalar)) => *scalar,
            Some(_) => continue,
            None => {
                let Some(ValueType::Scalar(scalar)) = emitter.value_type(binding.name) else {
                    continue;
                };
                scalar
            }
        };
        let initial = binding
            .initializer
            .map(|initializer| emitter.expression_as(initializer, ValueType::Scalar(scalar)));
        let initial = initial.map_or_else(|| "None".to_owned(), |value| format!("Some({value})"));
        writeln!(
            output,
            "static {}: std::sync::LazyLock<std::sync::Mutex<Option<{}>>> = std::sync::LazyLock::new(|| std::sync::Mutex::new({initial}));",
            global_binding_name(name),
            rust_type(scalar)
        )
        .unwrap();
    }
    if package
        .globals
        .values()
        .any(|symbol| symbol.kind == SymbolKind::Binding)
        || package.units.iter().any(|unit| {
            unit.flow_availability.values().any(|availability| {
                *availability == crate::semantics::FlowAvailability::MayBeUnassigned
            })
        })
    {
        output.push_str(
            "fn __terrane_uninitialized_binding(name: &str, path: &str, line: usize, column: usize) -> ! {\n    eprintln!(\"{path}:{line}:{column}: error[T0007]: `{name}` may be read before it is assigned\");\n    std::process::exit(1);\n}\n",
        );
    }
}
