use super::prelude::*;

pub(super) fn find_node(
    node: &SyntaxNode,
    kind: SyntaxKind,
    span: crate::Span,
) -> Option<&SyntaxNode> {
    if node.kind == kind && node.span == span {
        return Some(node);
    }
    node.children
        .iter()
        .find_map(|child| find_node(child, kind, span))
}

pub(super) fn literal_or_text(source: &SourceFile, node: &SyntaxNode) -> String {
    let text = &source.text()[node.span.start..node.span.end];
    if node.kind == SyntaxKind::Literal {
        literal(text)
    } else {
        text.trim().to_owned()
    }
}

pub(super) fn literal(text: &str) -> String {
    let trimmed = text.trim();
    if trimmed == "true" || trimmed == "false" {
        return trimmed.to_owned();
    }
    if trimmed.starts_with("b'") && trimmed.ends_with('\'') {
        let value = terrane_lexer::unescape_bytes(&trimmed[2..trimmed.len() - 1])
            .expect("lexer rejects malformed byte escapes before lowering");
        return format!("Vec::<u8>::from({value:?})");
    }
    let compact = trimmed.replace('_', "");
    if let Some(value) = integer_literal(&compact) {
        return value.to_string();
    }
    if compact.parse::<f64>().is_ok() {
        return compact;
    }
    let value = if let Some(value) = trimmed.strip_prefix('>') {
        if let Some(block) = value.strip_prefix('>') {
            terrane_lexer::block_string(block)
        } else {
            value.to_owned()
        }
    } else if trimmed.len() >= 2
        && ((trimmed.starts_with('\'') && trimmed.ends_with('\''))
            || (trimmed.starts_with('"') && trimmed.ends_with('"')))
    {
        terrane_lexer::string_literal_value(trimmed)
    } else {
        trimmed.to_owned()
    };
    format!("String::from({value:?})")
}

/// Preserve a source literal as a native macro token rather than a Terrane value expression.
pub(crate) fn native_macro_literal(text: &str) -> String {
    let rust = literal(text);
    if let Some(string) = rust
        .strip_prefix("String::from(")
        .and_then(|value| value.strip_suffix(')'))
    {
        string.to_owned()
    } else {
        rust
    }
}

pub(super) fn adaptive_literal(text: &str) -> String {
    let compact = text.trim().replace('_', "");
    let value = integer_literal(&compact)
        .expect("semantic analysis accepted a non-integer adaptive literal");
    let decimal = value.to_string();
    if decimal.parse::<i128>().is_ok() {
        format!("terrane_int_support::Int::from({decimal}_i128)")
    } else {
        format!("terrane_int_support::Int::from_decimal({decimal:?})")
    }
}

pub(super) fn lower_contextual_constant(
    constant: ContextualConstant,
    destination: ScalarType,
) -> String {
    match constant {
        ContextualConstant::Integer(value) if destination == ScalarType::Int => {
            adaptive_literal(&value.to_string())
        }
        ContextualConstant::Integer(value) => value.to_string(),
        ContextualConstant::Float32(value) => float32_literal(value),
        ContextualConstant::Float64(value) => float64_literal(value),
    }
}

pub(super) fn float32_literal(value: f32) -> String {
    if value.is_nan() {
        "f32::NAN".to_owned()
    } else if value == f32::INFINITY {
        "f32::INFINITY".to_owned()
    } else if value == f32::NEG_INFINITY {
        "f32::NEG_INFINITY".to_owned()
    } else {
        format!("{value:?}_f32")
    }
}

pub(super) fn float64_literal(value: f64) -> String {
    if value.is_nan() {
        "f64::NAN".to_owned()
    } else if value == f64::INFINITY {
        "f64::INFINITY".to_owned()
    } else if value == f64::NEG_INFINITY {
        "f64::NEG_INFINITY".to_owned()
    } else {
        format!("{value:?}_f64")
    }
}

pub(super) fn integer_literal(text: &str) -> Option<BigInt> {
    let (radix, digits) =
        if let Some(digits) = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
            (16, digits)
        } else if let Some(digits) = text.strip_prefix("0o").or_else(|| text.strip_prefix("0O")) {
            (8, digits)
        } else if let Some(digits) = text.strip_prefix("0b").or_else(|| text.strip_prefix("0B")) {
            (2, digits)
        } else {
            (10, text)
        };
    BigInt::parse_bytes(digits.as_bytes(), radix)
}

pub(super) fn object_descendants<'a>(
    unit: &'a SemanticUnit,
    object: &DescriptorContract,
) -> Vec<&'a DescriptorContract> {
    let mut descendants = unit
        .descriptors
        .iter()
        .filter(|candidate| {
            let mut base = candidate.base.as_ref();
            while let Some(identity) = base {
                if identity == &object.identity {
                    return true;
                }
                base = unit
                    .descriptors
                    .iter()
                    .find(|candidate| candidate.identity == *identity)
                    .and_then(|candidate| candidate.base.as_ref());
            }
            false
        })
        .collect::<Vec<_>>();
    // Imports may expose the same class under several names. Runtime variants
    // represent canonical classes, not those lexical aliases.
    descendants.sort_unstable_by(|left, right| left.identity.cmp(&right.identity));
    descendants.dedup_by(|left, right| left.identity == right.identity);
    descendants
}

pub(super) fn object_destructor_chain<'a>(
    unit: &'a SemanticUnit,
    object: &'a DescriptorContract,
) -> Vec<&'a FunctionContract> {
    let mut destructors = object
        .base
        .as_ref()
        .and_then(|identity| {
            unit.descriptors
                .iter()
                .find(|candidate| candidate.identity == *identity)
        })
        .map_or_else(Vec::new, |base| object_destructor_chain(unit, base));
    if let Some(destructor) = unit.functions.iter().find(|method| {
        method.owner_identity.as_ref() == Some(&object.identity) && method.name == "destruct"
    }) {
        destructors.push(destructor);
    }
    destructors
}

pub(super) fn effective_object_methods<'a>(
    unit: &'a SemanticUnit,
    object: &'a DescriptorContract,
) -> Vec<&'a FunctionContract> {
    fn collect<'a>(
        unit: &'a SemanticUnit,
        object: &'a DescriptorContract,
        methods: &mut Vec<&'a FunctionContract>,
    ) {
        if let Some(base) = object.base.as_ref().and_then(|identity| {
            unit.descriptors
                .iter()
                .find(|object| object.identity == *identity)
        }) {
            collect(unit, base, methods);
        }
        for reused in &object.traits {
            if let Some(reused) = unit
                .descriptors
                .iter()
                .find(|candidate| candidate.identity == *reused)
            {
                collect(unit, reused, methods);
            }
        }
        for method in unit
            .functions
            .iter()
            .filter(|method| method.owner_identity.as_ref() == Some(&object.identity))
        {
            if let Some(index) = methods.iter().position(|existing| {
                existing.name == method.name
                    && existing.is_static == method.is_static
                    && existing.is_unsafe == method.is_unsafe
            }) {
                methods[index] = method;
            } else {
                methods.push(method);
            }
        }
    }
    let mut methods = Vec::new();
    collect(unit, object, &mut methods);
    methods
}

pub(super) fn union_type_name(binding: &TypedBinding) -> String {
    format!("TerraneUnionF{}S{}", binding.span.file, binding.span.start)
}
pub(super) fn union_type_name_for_span(span: crate::Span) -> String {
    format!("TerraneUnionF{}S{}", span.file, span.start)
}

pub(super) fn rust_type(ty: ScalarType) -> &'static str {
    ty.lowering_type()
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "element lowering owns the recursively described value type"
)]
pub(super) fn rust_element_type(package: &SemanticPackage, ty: ElementType) -> String {
    rust_value_type(package, ty.value_type())
}
pub(super) fn rust_reference_element_type(package: &SemanticPackage, ty: &ElementType) -> String {
    rust_reference_element_type_with_lifetime(package, ty, None)
}

fn rust_reference_element_type_with_lifetime(
    package: &SemanticPackage,
    ty: &ElementType,
    lifetime: Option<&str>,
) -> String {
    match ty.value_type() {
        ValueType::Scalar(ScalarType::Int) => "terrane_int_support::Int".to_owned(),
        value_type => render_rust_value_type(package, value_type, lifetime),
    }
}

pub(super) fn rust_empty_collection(
    package: &SemanticPackage,
    value_type: &ValueType,
) -> Option<String> {
    match value_type {
        ValueType::List(item) => Some(format!(
            "terrane_collection_support::List::<{}>::new(Vec::new())",
            rust_element_type(package, item.clone())
        )),
        ValueType::Tuple(item, _) => Some(format!(
            "terrane_collection_support::Tuple::<{}>::new(Vec::new())",
            rust_element_type(package, item.clone())
        )),
        ValueType::Set(item) => Some(format!(
            "terrane_collection_support::Set::<{}>::new(Vec::new())",
            rust_element_type(package, item.clone())
        )),
        ValueType::UnorderedSet(item) => Some(format!(
            "terrane_collection_support::UnorderedSet::<{}>::new(Vec::new())",
            rust_element_type(package, item.clone())
        )),
        ValueType::Map(key, value) => Some(format!(
            "terrane_collection_support::Map::<{}, {}>::new(Vec::new())",
            rust_element_type(package, key.clone()),
            rust_element_type(package, value.clone())
        )),
        ValueType::UnorderedMap(key, value) => Some(format!(
            "terrane_collection_support::UnorderedMap::<{}, {}>::new(Vec::new())",
            rust_element_type(package, key.clone()),
            rust_element_type(package, value.clone())
        )),
        _ => None,
    }
}

pub(super) fn rust_callable_parameter_type(
    package: &SemanticPackage,
    parameter: &CallableParameterType,
) -> String {
    if parameter.is_variadic() {
        rust_value_type(package, ValueType::List(parameter.element_type()))
    } else if parameter.requires_mutable_reference() {
        let (ValueType::Reference(item) | ValueType::MutableReference(item)) =
            parameter.value_type_ref()
        else {
            unreachable!("mutable native callback parameter must be a reference");
        };
        format!("&mut {}", rust_element_type(package, item.clone()))
    } else {
        rust_element_type(package, parameter.element_type())
    }
}

fn rust_callable_arguments(
    package: &SemanticPackage,
    parameters: &[CallableParameterType],
) -> String {
    let parameters = parameters
        .iter()
        .map(|parameter| rust_callable_parameter_type(package, parameter))
        .collect::<Vec<_>>();
    match parameters.as_slice() {
        [] => "()".to_owned(),
        [parameter] => format!("({parameter},)"),
        _ => format!("({})", parameters.join(", ")),
    }
}

pub(super) fn rust_value_type(package: &SemanticPackage, ty: ValueType) -> String {
    render_rust_value_type(package, ty, None)
}

pub(super) fn rust_value_type_named_loans(
    package: &SemanticPackage,
    ty: ValueType,
    lifetime: &str,
) -> String {
    render_rust_value_type(package, ty, Some(lifetime))
}

#[expect(
    clippy::too_many_lines,
    reason = "the closed semantic value-type enum has one exhaustive Rust representation mapping"
)]
fn render_rust_value_type(
    package: &SemanticPackage,
    ty: ValueType,
    lifetime: Option<&str>,
) -> String {
    let loan_element =
        |item: ElementType| render_rust_value_type(package, item.value_type(), lifetime);
    match ty {
        ValueType::Union(_) => {
            unreachable!("control-flow union storage is keyed by its canonical binding")
        }
        ValueType::TypeParameter(name) => rust_type_parameter_name(&name),
        ValueType::Scalar(scalar) => rust_type(scalar).to_owned(),
        ValueType::Optional(inner) => {
            format!(
                "Option<{}>",
                render_rust_value_type(package, *inner, lifetime)
            )
        }
        ValueType::OverflowResult(scalar) => {
            format!("terrane_int_support::OverflowResult<{}>", rust_type(scalar))
        }
        ValueType::DivRemResult(scalar) => {
            format!("terrane_int_support::DivRemResult<{}>", rust_type(scalar))
        }
        ValueType::FloatDecomposition(scalar) => {
            format!(
                "terrane_scalar_support::FloatDecomposition<{}>",
                rust_type(scalar)
            )
        }
        ValueType::StringView(crate::semantics::TextUnit::Bytes) => "Vec<u8>".to_owned(),
        ValueType::StringView(_) | ValueType::TextRangeView(_) => "String".to_owned(),
        ValueType::StringList => "Vec<String>".to_owned(),
        ValueType::Encoding => "terrane_string_support::Encoding".to_owned(),
        ValueType::TextRange => "terrane_string_support::TextRange".to_owned(),
        ValueType::Iterator(item) => {
            format!(
                "terrane_collection_support::Iterator<{}>",
                rust_element_type(package, item)
            )
        }
        ValueType::IterationStep(item) => {
            format!(
                "terrane_collection_support::IterationStep<{}>",
                rust_element_type(package, item)
            )
        }
        ValueType::IterationEnd => {
            unreachable!("iteration-step.end is contextual and has no standalone Rust type")
        }
        ValueType::AsyncIterationStep(item) => {
            format!(
                "terrane_collection_support::AsyncIterationStep<{}>",
                rust_element_type(package, item)
            )
        }
        ValueType::AsyncSinkOutcome => "terrane_collection_support::AsyncSinkOutcome".to_owned(),
        ValueType::ChannelPair(item) => {
            format!("TerraneChannelPair<{}>", rust_element_type(package, item))
        }
        ValueType::ChannelSender(item) => {
            format!("TerraneChannelSender<{}>", rust_element_type(package, item))
        }
        ValueType::ChannelReceiver(item) => {
            format!(
                "TerraneChannelReceiver<{}>",
                rust_element_type(package, item)
            )
        }
        ValueType::ChannelSendOutcome(item) => {
            format!(
                "TerraneChannelSendOutcome<{}>",
                rust_element_type(package, item)
            )
        }
        ValueType::ChannelReceiveOutcome(item) => {
            format!(
                "TerraneChannelReceiveOutcome<{}>",
                rust_element_type(package, item)
            )
        }
        ValueType::ChannelOverflowPolicy => "TerraneChannelOverflow".to_owned(),
        ValueType::DocumentDecodeOutcome(value) => format!(
            "TerraneDocumentDecodeOutcome<{}>",
            rust_element_type(package, value)
        ),
        ValueType::DocumentDiagnostic => "TerraneDocumentDiagnostic".to_owned(),
        ValueType::List(item) => {
            format!("terrane_collection_support::List<{}>", loan_element(item))
        }
        ValueType::Map(key, value) => format!(
            "terrane_collection_support::Map<{}, {}>",
            loan_element(key),
            loan_element(value)
        ),
        ValueType::Set(item) => {
            format!("terrane_collection_support::Set<{}>", loan_element(item))
        }
        ValueType::Tuple(item, _) => {
            format!("terrane_collection_support::Tuple<{}>", loan_element(item))
        }
        ValueType::Range => "terrane_collection_support::Range".to_owned(),
        ValueType::Entry(key, value) => format!(
            "terrane_collection_support::Entry<{}, {}>",
            loan_element(key),
            loan_element(value)
        ),
        ValueType::UnorderedMap(key, value) => format!(
            "terrane_collection_support::UnorderedMap<{}, {}>",
            loan_element(key),
            loan_element(value)
        ),
        ValueType::UnorderedSet(item) => {
            format!(
                "terrane_collection_support::UnorderedSet<{}>",
                loan_element(item)
            )
        }
        ValueType::TextRangeList => "Vec<terrane_string_support::TextRange>".to_owned(),
        ValueType::Function(parameters, result, effects) => {
            let result = rust_element_type(package, result);
            let output = if effects.requires_throwing_abi() {
                format!("Result<{result}, TerraneError>")
            } else {
                result
            };
            if let Some(shape) = super::borrowed_input_callable::Shape::new(
                &parameters,
                effects.modes.written,
                effects.borrowed_environment,
            ) {
                return shape.rust_type(package, &parameters, &output);
            }
            if effects.borrowed_environment {
                if effects.modes.written == InvocationMode::Shared {
                    return format!(
                        "std::boxed::Box<dyn Fn({}) -> {output} + '_>",
                        parameters
                            .iter()
                            .map(|parameter| rust_callable_parameter_type(package, parameter))
                            .collect::<Vec<_>>()
                            .join(", "),
                    );
                }
                let callable = match effects.modes.written {
                    InvocationMode::Shared => {
                        unreachable!("shared borrowed callable handled above")
                    }
                    InvocationMode::Mutable => "TerraneBorrowedMutableCallable",
                    InvocationMode::Consuming => "TerraneBorrowedConsumingCallable",
                };
                return format!(
                    "{callable}<'_, {}, {output}>",
                    rust_callable_arguments(package, &parameters)
                );
            }
            match effects.modes.written {
                InvocationMode::Shared => format!(
                    "std::sync::Arc<dyn Fn({}) -> {} + Send + Sync>",
                    parameters
                        .iter()
                        .map(|parameter| rust_callable_parameter_type(package, parameter))
                        .collect::<Vec<_>>()
                        .join(", "),
                    output
                ),
                InvocationMode::Mutable => format!(
                    "TerraneMutableCallable<{}, {output}>",
                    rust_callable_arguments(package, &parameters)
                ),
                InvocationMode::Consuming => format!(
                    "TerraneConsumingCallable<{}, {output}>",
                    rust_callable_arguments(package, &parameters)
                ),
            }
        }
        ValueType::AsyncFunction(parameters, result, transferability, effects) => {
            let result = rust_element_type(package, result);
            let output = if effects.requires_throwing_abi() {
                format!("Result<{result}, TerraneError>")
            } else {
                result
            };
            let future = format!(
                "std::pin::Pin<Box<dyn Future<Output = {output}>{}{}>>",
                if transferability == TaskTransferability::Local {
                    ""
                } else {
                    " + Send"
                },
                if effects.borrowed_environment {
                    " + '_"
                } else {
                    ""
                }
            );
            if effects.borrowed_environment {
                return format!(
                    "TerraneBorrowedConsumingCallable<'_, {}, {future}>",
                    rust_callable_arguments(package, &parameters),
                );
            }
            match effects.modes.written {
                InvocationMode::Shared => format!(
                    "std::sync::Arc<dyn Fn({}) -> {future} + Send + Sync>",
                    parameters
                        .iter()
                        .map(|parameter| rust_callable_parameter_type(package, parameter))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
                InvocationMode::Mutable => format!(
                    "TerraneMutableCallable<{}, {future}>",
                    rust_callable_arguments(package, &parameters)
                ),
                InvocationMode::Consuming => format!(
                    "TerraneConsumingCallable<{}, {future}>",
                    rust_callable_arguments(package, &parameters)
                ),
            }
        }
        ValueType::Task(result, transferability) => {
            format!(
                "std::pin::Pin<Box<dyn Future<Output = {}>{}>>",
                rust_element_type(package, result),
                if transferability == TaskTransferability::Local {
                    ""
                } else {
                    " + Send"
                }
            )
        }
        ValueType::ScopedTask(result, _) => {
            format!("TerraneScopedTask<{}>", rust_element_type(package, result))
        }
        ValueType::TaskGroup(result) => {
            format!("TerraneTaskGroup<{}>", rust_element_type(package, result))
        }
        ValueType::TaskScope => "TerraneTaskScope".to_owned(),
        ValueType::TaskOutcome(result) => {
            format!("TerraneTaskOutcome<{}>", rust_element_type(package, result))
        }
        ValueType::PlatformStreamHandle => "TerranePlatformStreamHandle".to_owned(),
        ValueType::FilesystemAuthority => "TerraneFilesystemAuthority".to_owned(),
        ValueType::PlatformFilesystemResult => "TerraneFilesystemResult".to_owned(),
        ValueType::PlatformTemporaryPath => "TerraneTemporaryPath".to_owned(),
        ValueType::PlatformOpenResult => "TerranePlatformOpenResult".to_owned(),
        ValueType::PlatformReadResult => "TerranePlatformReadResult".to_owned(),
        ValueType::PlatformWriteResult => "TerranePlatformWriteResult".to_owned(),
        ValueType::PlatformUnitResult => "TerranePlatformUnitResult".to_owned(),
        ValueType::PlatformDataResult => "terrane_document_support::DataResult".to_owned(),
        ValueType::PlatformUrlResult => "terrane_document_support::UrlResult".to_owned(),
        ValueType::Descriptor(_) => "TerraneDescriptor".to_owned(),
        ValueType::PlatformCapability | ValueType::PlatformResourceHandle => {
            "TerranePlatformCapability".to_owned()
        }
        ValueType::PlatformResult => "TerranePlatformResult".to_owned(),
        ValueType::RegexPattern => "terrane_regex_support::Pattern".to_owned(),
        ValueType::RegexOutcome(value) => format!(
            "terrane_regex_support::Outcome<{}>",
            rust_value_type(package, value.value_type())
        ),
        ValueType::RegexCaptures => "terrane_regex_support::Captures".to_owned(),
        ValueType::Object(identity)
            if identity.namespace == "/core/errors" && identity.name == "throwable" =>
        {
            "TerraneError".to_owned()
        }
        ValueType::Object(identity) => {
            if let Some(carrier) = crate::semantics::native_alias_storage_type(package, &identity) {
                return carrier;
            }
            let native = identity.native_projection.as_deref().or_else(|| {
                let item = package
                    .projection
                    .item(&identity.namespace, &identity.name)?;
                let crate::rust_interop::projection::ProjectedKind::ForeignType {
                    generic_parameters,
                    ..
                } = &item.kind
                else {
                    return None;
                };
                // A synthesized opaque nominal can own a closed native
                // application without exposing any source type parameters.
                // Its constructor alone would erase that concrete storage.
                (generic_parameters.is_empty() && item.rust_path.contains('<'))
                    .then_some(item.rust_path.as_str())
            });
            native.map_or_else(
                || {
                    let field_lifetime =
                        crate::semantics::class_has_concrete_field_loans(package, &identity)
                            .then_some(lifetime.unwrap_or("'_"));
                    rust_object_type_name_with_lifetime(
                        package,
                        &identity,
                        lifetime,
                        field_lifetime,
                    )
                },
                |native| {
                    package
                        .projection
                        .canonical_native_type(native)
                        .into_owned()
                },
            )
        }
        ValueType::SharedReference(item) => {
            format!("std::sync::Arc<TerraneSharedCell<{}>>", loan_element(item))
        }
        ValueType::Reference(item) => {
            let reference = rust_reference_element_type_with_lifetime(package, &item, lifetime);
            lifetime.map_or_else(
                || format!("&{reference}"),
                |name| format!("&{name} {reference}"),
            )
        }
        ValueType::MutableReference(item) => {
            let reference = rust_reference_element_type_with_lifetime(package, &item, lifetime);
            lifetime.map_or_else(
                || format!("&mut {reference}"),
                |name| format!("&{name} mut {reference}"),
            )
        }
        ValueType::InvocationScopedNative {
            concrete: false, ..
        } => "_".to_owned(),
        ValueType::InvocationScopedNative { rust_type, .. } => {
            crate::rust_interop::projection::source_storage_rust_type(rust_type)
        }
        ValueType::InlineRust => unreachable!("inline Rust values require a source destination"),
        ValueType::ProjectedGeneric(name) => name.clone(),
        ValueType::ProjectedAssociated => "TerraneAssociated".to_owned(),
    }
}

pub(super) fn integer_range_contains(destination: ScalarType, source: ScalarType) -> bool {
    let Some((destination_signed, destination_bits)) = fixed_integer_shape(destination) else {
        return false;
    };
    let Some((source_signed, source_bits)) = fixed_integer_shape(source) else {
        return false;
    };
    match (destination_signed, source_signed) {
        (true, true) | (false, false) => destination_bits >= source_bits,
        (true, false) => destination_bits > source_bits,
        (false, true) => false,
    }
}

pub(super) fn exact_integer_float_widening(source: ScalarType, destination: ScalarType) -> bool {
    let Some((_, bits)) = fixed_integer_shape(source) else {
        return false;
    };
    match destination {
        ScalarType::Float32 => bits <= 16,
        ScalarType::Float64 => bits <= 32,
        _ => false,
    }
}

pub(super) const fn fixed_integer_shape(ty: ScalarType) -> Option<(bool, u16)> {
    match ty {
        ScalarType::Int8 => Some((true, 8)),
        ScalarType::Int16 => Some((true, 16)),
        ScalarType::Int32 => Some((true, 32)),
        ScalarType::Int64 => Some((true, 64)),
        ScalarType::Int128 => Some((true, 128)),
        ScalarType::Uint8 => Some((false, 8)),
        ScalarType::Uint16 => Some((false, 16)),
        ScalarType::Uint32 => Some((false, 32)),
        ScalarType::Uint64 => Some((false, 64)),
        ScalarType::Uint128 => Some((false, 128)),
        _ => None,
    }
}

pub(super) fn rust_builtin_error_kind(identity: &str) -> Option<&'static str> {
    match identity.strip_prefix("/core/errors::")? {
        "arithmetic-overflow" => Some("ArithmeticOverflow"),
        "division-by-zero" => Some("DivisionByZero"),
        "integer-conversion-overflow" => Some("IntegerConversionOverflow"),
        "negative-shift-count" => Some("NegativeShiftCount"),
        "coercion-error" => Some("CoercionError"),
        "decode-error" => Some("DecodeError"),
        "replace-error" => Some("ReplaceError"),
        "index-error" => Some("IndexError"),
        "missing-key" => Some("MissingKey"),
        _ => None,
    }
}

pub(super) fn function_namespace_suffix(
    package: &SemanticPackage,
    contract: &FunctionContract,
) -> String {
    package
        .units
        .iter()
        .find(|unit| unit.source.id() == contract.span.file)
        .expect("function contract source must belong to a semantic unit")
        .namespace
        .trim_start_matches('/')
        .split('/')
        .map(rust_name)
        .collect::<Vec<_>>()
        .join("_")
}

pub(super) fn function_name(package: &SemanticPackage, contract: &FunctionContract) -> String {
    let duplicates = package
        .units
        .iter()
        .flat_map(|unit| &unit.functions)
        .filter(|candidate| {
            candidate.name == contract.name
                && candidate.span != contract.span
                && candidate.owner.is_none()
                && contract.owner.is_none()
        })
        .collect::<Vec<_>>();
    if contract.owner.is_some() {
        if contract.is_unsafe {
            let mut name = String::from("_terrane_unsafe_");
            for byte in contract.name.bytes() {
                write!(name, "{byte:02x}").expect("writing to a String cannot fail");
            }
            return name;
        }
        return rust_name(&contract.name);
    }
    if !duplicates.is_empty() && contract.owner.is_none() {
        let namespace = function_namespace_suffix(package, contract);
        let mut name = format!("{}_terrane_{namespace}", rust_name(&contract.name));
        if duplicates.iter().any(|candidate| {
            function_namespace_suffix(package, candidate) == namespace
                && candidate.is_unsafe != contract.is_unsafe
        }) {
            name.push_str(if contract.is_unsafe {
                "_unsafe"
            } else {
                "_safe"
            });
        }
        let first_normalized_namespace = duplicates
            .iter()
            .filter(|candidate| function_namespace_suffix(package, candidate) == namespace)
            .map(|candidate| candidate.span.file)
            .chain(std::iter::once(contract.span.file))
            .min()
            .expect("the declaring function supplies a normalized namespace");
        if contract.span.file != first_normalized_namespace {
            write!(name, "_f{}", contract.span.file).unwrap();
        }
        name
    } else if contract.name == "main" {
        "main".to_owned()
    } else {
        rust_name(&contract.name)
    }
}

pub(super) fn namespace_binding_name(file: u32, name: &str) -> String {
    format!("__TERRANE_F{file}_{}", rust_name(name).to_uppercase())
}

pub(super) fn global_binding_name(name: &str) -> String {
    format!("__TERRANE_GLOBAL_{}", rust_name(name).to_uppercase())
}

pub(super) fn rust_object_name(name: &str) -> String {
    rust_object_name_characters(name).collect()
}

fn rust_object_name_characters(name: &str) -> impl Iterator<Item = char> + Clone + '_ {
    let mut uppercase = true;
    name.chars().filter_map(move |character| {
        if character == '-' {
            uppercase = true;
            None
        } else if uppercase {
            uppercase = false;
            Some(character.to_ascii_uppercase())
        } else {
            Some(character)
        }
    })
}

fn rust_rendered_object_name(identity: &ObjectIdentity) -> String {
    let mut rendered = rust_object_name(&identity.name);
    if identity.is_unsafe {
        rendered.push_str("UnsafeContract");
    }
    rendered
}

#[derive(Clone, Debug)]
pub(crate) struct ObjectNames {
    // None means multiple distinct nominal identities render to this spelling.
    exact: std::collections::BTreeMap<String, Option<ObjectIdentity>>,
    protocol_stems: std::collections::BTreeSet<String>,
}

impl ObjectNames {
    pub(crate) fn new(package: &SemanticPackage) -> Self {
        let mut exact = std::collections::BTreeMap::new();
        let mut protocol_stems = std::collections::BTreeSet::new();
        for object in package.units.iter().flat_map(|unit| &unit.descriptors) {
            let rendered = rust_rendered_object_name(&object.identity);
            if let Some(stem) = rendered.strip_suffix("Protocol") {
                protocol_stems.insert(stem.to_owned());
            }
            let first = exact
                .entry(rendered)
                .or_insert_with(|| Some(object.identity.clone()));
            if first
                .as_ref()
                .is_some_and(|identity| identity.nominal_key() != object.identity.nominal_key())
            {
                *first = None;
            }
        }
        Self {
            exact,
            protocol_stems,
        }
    }

    fn collides(&self, rendered: &str, identity: &ObjectIdentity) -> bool {
        self.exact.get(rendered).is_some_and(|first| {
            first
                .as_ref()
                .is_none_or(|first| first.nominal_key() != identity.nominal_key())
        }) || rendered
            .strip_suffix("Protocol")
            .is_some_and(|stem| self.exact.contains_key(stem))
            || self.protocol_stems.contains(rendered)
    }
}

/// Qualifies rendered-name collisions with a readable canonical stem and exact-byte suffix.
pub(crate) fn rust_object_type_base_name(
    package: &SemanticPackage,
    identity: &ObjectIdentity,
) -> String {
    let rendered = rust_rendered_object_name(identity);
    let collides = rust_prelude_type_name(&rendered)
        || rendered.starts_with("Terrane")
        || package.rust_object_names().map_or_else(
            || ObjectNames::new(package).collides(&rendered, identity),
            |names| names.collides(&rendered, identity),
        );
    if collides {
        let mut qualified =
            String::with_capacity(18 + identity.namespace.len() * 3 + identity.name.len() * 3);
        qualified.push_str("TerraneNs");
        qualified.extend(
            identity
                .namespace
                .split('/')
                .flat_map(rust_object_name_characters),
        );
        qualified.extend(rust_object_name_characters(&identity.name));
        // The non-hex marker makes the exact identity suffix unambiguous without
        // introducing underscores that trigger Rust's type-name style warnings.
        qualified.push_str("Identity");
        for byte in identity
            .namespace
            .bytes()
            .chain([0])
            .chain(identity.name.bytes())
        {
            write!(qualified, "{byte:02X}").expect("writing to a string cannot fail");
        }
        if identity.is_unsafe {
            qualified.push_str("UnsafeContract");
        }
        qualified
    } else {
        rendered
    }
}

pub(crate) fn rust_object_type_name(
    package: &SemanticPackage,
    identity: &ObjectIdentity,
) -> String {
    rust_object_type_name_with_lifetime(package, identity, None, None)
}

fn rust_object_type_name_with_lifetime(
    package: &SemanticPackage,
    identity: &ObjectIdentity,
    lifetime: Option<&str>,
    field_lifetime: Option<&str>,
) -> String {
    let base = rust_object_type_base_name(package, identity);
    if let Some(native_projection) = &identity.native_projection
        && let Some((_, arguments)) = native_projection.split_once('<')
    {
        return format!("{base}<{arguments}");
    }
    let mut arguments = field_lifetime
        .map(str::to_owned)
        .into_iter()
        .chain(
            identity
                .type_arguments
                .iter()
                .map(|argument| render_rust_value_type(package, argument.clone(), lifetime)),
        )
        .collect::<Vec<_>>();
    if let Some(application) = identity.application.as_deref() {
        arguments.push(render_rust_value_type(
            package,
            application.clone(),
            lifetime,
        ));
    }
    if arguments.is_empty() {
        base
    } else {
        format!("{base}<{}>", arguments.join(", "))
    }
}

// Mirrors the edition-2024 std prelude, plus names used by generated runtime support.
fn rust_prelude_type_name(name: &str) -> bool {
    [
        "AsMut",
        "AsRef",
        "Box",
        "Clone",
        "Copy",
        "Default",
        "DoubleEndedIterator",
        "Drop",
        "Eq",
        "ExactSizeIterator",
        "Extend",
        "Fn",
        "FnMut",
        "FnOnce",
        "From",
        "FromIterator",
        "Future",
        "Hash",
        "Hasher",
        "Into",
        "IntoIterator",
        "IntoFuture",
        "Iterator",
        "None",
        "Option",
        "Ord",
        "PartialEq",
        "PartialOrd",
        "RefUnwindSafe",
        "Result",
        "Send",
        "Sized",
        "String",
        "Sync",
        "ToOwned",
        "ToString",
        "TryFrom",
        "TryInto",
        "Unpin",
        "UnwindSafe",
        "Vec",
    ]
    .contains(&name)
}

pub(super) fn rust_source_type_application(
    package: &SemanticPackage,
    identity: &ObjectIdentity,
) -> String {
    rust_object_type_name(package, identity)
}

pub(super) fn rust_type_parameter_name(name: &str) -> String {
    use std::fmt::Write as _;
    let mut rendered = String::with_capacity(11 + name.len() * 2);
    rendered.push_str("TerraneType");
    for byte in name.bytes() {
        write!(rendered, "{byte:02X}").expect("writing cannot fail");
    }
    rendered
}

pub(super) fn rust_generic_parameter_declarations(
    package: &SemanticPackage,
    parameters: &[GenericParameterContract],
) -> Vec<String> {
    parameters
        .iter()
        .map(|parameter| {
            let name = rust_type_parameter_name(&parameter.name);
            parameter.bound.as_ref().map_or(name.clone(), |bound| {
                format!(
                    "{name}: {}Protocol",
                    rust_object_type_name(package, &bound.base())
                )
            })
        })
        .collect()
}

pub(super) fn rust_generic_parameters(
    package: &SemanticPackage,
    parameters: &[GenericParameterContract],
) -> (String, String) {
    if parameters.is_empty() {
        return (String::new(), String::new());
    }
    let declarations = rust_generic_parameter_declarations(package, parameters);
    let use_arguments = parameters
        .iter()
        .map(|parameter| rust_type_parameter_name(&parameter.name))
        .collect::<Vec<_>>();
    (
        format!("<{}>", declarations.join(", ")),
        format!("<{}>", use_arguments.join(", ")),
    )
}

pub(super) const OBJECT_FIELD_LOAN_LIFETIME: &str = "'loan_fields";

pub(super) fn rust_class_generic_parameters(
    package: &SemanticPackage,
    parameters: &[GenericParameterContract],
    field_lifetime: Option<&str>,
) -> (String, String) {
    let Some(lifetime) = field_lifetime else {
        return rust_generic_parameters(package, parameters);
    };
    let mut declarations = vec![lifetime.to_owned()];
    declarations.extend(rust_generic_parameter_declarations(package, parameters));
    let arguments = std::iter::once(lifetime.to_owned())
        .chain(
            parameters
                .iter()
                .map(|parameter| rust_type_parameter_name(&parameter.name)),
        )
        .collect::<Vec<_>>();
    (
        format!("<{}>", declarations.join(", ")),
        format!("<{}>", arguments.join(", ")),
    )
}

pub(super) fn source_field_is_required(
    package: &SemanticPackage,
    identity: &ObjectIdentity,
    name: &str,
) -> bool {
    if package
        .projection
        .item(&identity.namespace, &identity.name)
        .is_some()
    {
        return false;
    }
    package
        .units
        .iter()
        .flat_map(|unit| &unit.descriptors)
        .find(|object| object.identity.base() == identity.base())
        .is_some_and(|object| {
            effective_object_fields(package, object)
                .iter()
                .any(|field| field.name == name && field.field.required)
        })
}

pub(super) fn rust_static_field_name(
    package: &SemanticPackage,
    identity: &ObjectIdentity,
    field: &str,
) -> String {
    format!(
        "TERRANE_STATIC_{}_{}",
        rust_object_type_name(package, identity).to_ascii_uppercase(),
        rust_name(field).to_ascii_uppercase()
    )
}

pub(super) fn rust_name(name: &str) -> String {
    let readable_identifier = name.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_');
    let keyword = crate::rust_ir::is_rust_keyword(name);
    if readable_identifier && !keyword {
        return name.replace('-', "_");
    }
    let mut output = String::from("__trn_");
    for byte in name.bytes() {
        write!(output, "{byte:02x}").expect("writing to a String cannot fail");
    }
    output
}

pub(super) fn display_path(path: &std::path::Path) -> String {
    path.file_name()
        .and_then(std::ffi::OsStr::to_str)
        .unwrap_or("<memory>")
        .to_owned()
}

/// Preserve source tuple arity through homogeneous native collection carriers.
pub(super) fn rust_document_shape(value_type: &ValueType) -> String {
    let nested = match value_type {
        ValueType::Optional(inner) => Some(inner.as_ref()),
        ValueType::List(item) | ValueType::Map(_, item) | ValueType::UnorderedMap(_, item) => {
            Some(item.value_type_ref())
        }
        ValueType::Tuple(item, length) => {
            let item = rust_document_shape(item.value_type_ref());
            return format!(
                "&TerraneDocumentShape {{ tuple_length: {length:?}, inner: Some({item}) }}"
            );
        }
        _ => None,
    };
    nested.map_or_else(
        || "&TerraneDocumentShape { tuple_length: None, inner: None }".to_owned(),
        |inner| {
            format!(
                "&TerraneDocumentShape {{ tuple_length: None, inner: Some({}) }}",
                rust_document_shape(inner),
            )
        },
    )
}
