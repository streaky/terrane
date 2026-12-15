use std::{collections::BTreeSet, fmt::Write as _};

use crate::{
    ScalarType,
    checked_program::{CheckedFunction, walk::find_node_by_span},
    lowering::{
        dependencies::{
            native_callback_result, projected_callback_input_expression,
            projected_callback_output_expression,
        },
        emitter::Emitter,
        helpers::{
            OBJECT_FIELD_LOAN_LIFETIME, effective_object_methods, find_node, function_name,
            object_destructor_chain, object_has_destructor, rust_class_generic_parameters,
            rust_empty_collection, rust_generic_parameter_declarations, rust_generic_parameters,
            rust_name, rust_object_type_base_name, rust_object_type_name,
            rust_source_type_application, rust_static_field_name, rust_type_parameter_name,
            rust_value_type, rust_value_type_named_loans,
        },
        required_init::constructor_proves_fields,
    },
    semantics::{
        CanonicalDefault, DescriptorContract, EffectiveObjectField, FunctionContract,
        InvocationMode, ObjectIdentity, ObjectKind, SemanticPackage, SemanticUnit, ValueType,
        canonical_default, class_has_concrete_field_loans, effective_object_fields,
        has_explicit_loans,
    },
    syntax::SyntaxKind,
};

use super::functions::LoanSignature;

fn protocol_transfer_bounds(
    object: &DescriptorContract,
    native_traits: Option<(bool, bool)>,
    has_async_method: bool,
) -> &'static str {
    match crate::semantics::protocol_transfer_capabilities(object, native_traits, has_async_method)
    {
        (true, true) => "Send + Sync",
        (true, false) => "Send",
        (false, true) => "Sync",
        (false, false) => "",
    }
}

fn effective_source_interface_methods(
    package: &SemanticPackage,
    object: &DescriptorContract,
) -> Vec<FunctionContract> {
    fn collect(
        package: &SemanticPackage,
        object: &DescriptorContract,
        identity: &crate::semantics::ObjectIdentity,
        methods: &mut Vec<FunctionContract>,
        visited: &mut BTreeSet<crate::semantics::ObjectIdentity>,
    ) {
        if !visited.insert(identity.clone()) {
            return;
        }
        let substitutions = object
            .generic_parameters
            .iter()
            .zip(&identity.type_arguments)
            .map(|(parameter, argument)| (parameter.name.clone(), argument.clone()))
            .collect();
        for inherited in &object.interfaces {
            let Some(parent) = package
                .units
                .iter()
                .flat_map(|unit| &unit.descriptors)
                .find(|candidate| {
                    candidate.kind == ObjectKind::Interface
                        && candidate.identity.base() == inherited.base()
                })
            else {
                continue;
            };
            let ValueType::Object(applied) = crate::semantics::substitute_value_type(
                &ValueType::Object(inherited.clone()),
                &substitutions,
            ) else {
                unreachable!("interface substitution retains nominal identity")
            };
            collect(package, parent, &applied, methods, visited);
        }
        for method in package
            .units
            .iter()
            .flat_map(|unit| &unit.functions)
            .filter(|method| method.owner_identity.as_ref() == Some(&object.identity))
        {
            let mut method = method.clone();
            method.substitute_source_signature(&substitutions);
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
    let identity = object.identity.clone().with_type_arguments(
        object
            .generic_parameters
            .iter()
            .map(|parameter| ValueType::TypeParameter(parameter.name.clone()))
            .collect(),
    );
    let mut methods = Vec::new();
    collect(
        package,
        object,
        &identity,
        &mut methods,
        &mut BTreeSet::new(),
    );
    methods
}
fn canonical_field_default(package: &SemanticPackage, value_type: &ValueType) -> Option<String> {
    match canonical_default(value_type)? {
        CanonicalDefault::BoolFalse => Some("false".to_owned()),
        CanonicalDefault::AdaptiveIntegerZero => {
            Some("terrane_int_support::Int::from(0_i128)".to_owned())
        }
        CanonicalDefault::FixedIntegerZero => Some("0".to_owned()),
        CanonicalDefault::Float32Zero => Some("0.0_f32".to_owned()),
        CanonicalDefault::Float64Zero => Some("0.0_f64".to_owned()),
        CanonicalDefault::EmptyString => Some("String::new()".to_owned()),
        CanonicalDefault::EmptyBytes => Some("Vec::new()".to_owned()),
        CanonicalDefault::AbsentOptional => Some("None".to_owned()),
        CanonicalDefault::EmptyList
        | CanonicalDefault::EmptyMap
        | CanonicalDefault::EmptySet
        | CanonicalDefault::EmptyUnorderedMap
        | CanonicalDefault::EmptyUnorderedSet => rust_empty_collection(package, value_type),
    }
}

fn source_method_declaration<'a>(
    package: &'a SemanticPackage,
    object: &DescriptorContract,
    method: &FunctionContract,
) -> (&'a SemanticUnit, CheckedFunction<'a>) {
    let source_owner = method.owner_identity.as_ref().unwrap_or(&object.identity);
    let same_owner = |identity: &crate::semantics::ObjectIdentity| {
        identity.namespace == source_owner.namespace
            && identity.name == source_owner.name
            && identity.is_unsafe == source_owner.is_unsafe
    };
    package
        .units
        .iter()
        .find_map(|unit| {
            if !unit
                .descriptors
                .iter()
                .any(|descriptor| same_owner(&descriptor.identity))
            {
                return None;
            }
            let contract = unit.functions.iter().find(|contract| {
                contract.span == method.span
                    && contract.is_static == method.is_static
                    && contract.owner_identity.as_ref().is_some_and(same_owner)
            })?;
            let node = find_node(
                &unit.tree.root,
                SyntaxKind::FunctionDeclaration,
                method.span,
            )?;
            Some((unit, CheckedFunction::with_contract(node, contract, unit)))
        })
        .expect("object method contract must retain syntax in its canonical owner unit")
}

impl<'a> Emitter<'a> {
    fn emit_effective_static_method(
        &mut self,
        object: &DescriptorContract,
        method: &FunctionContract,
    ) {
        let (method_unit, function) = source_method_declaration(self.package, object, method);
        self.with_source_unit(method_unit, |emitter| {
            emitter.object_static_method(function);
        });
    }

    /// `self::` calls select on the emitted class, but their consumers were
    /// checked against the lexical signature. Preserve that signature when
    /// an effective factory result is carried as its nominal base.
    pub(in crate::lowering::emitter) fn self_static_method_target(
        &self,
        receiver: &crate::syntax::SyntaxNode,
        member: &crate::syntax::SyntaxNode,
        is_unsafe: bool,
        type_arguments: &[String],
    ) -> Option<String> {
        let head = receiver.type_designator_head()?;
        if head.kind != SyntaxKind::Name || self.text(head) != "self" {
            return None;
        }
        let effective = self.current_object.as_ref()?;
        let member = self.text(member);
        let mut path = format!(
            "{}::terrane_static_{}",
            rust_source_type_application(self.package, effective).replacen('<', "::<", 1),
            rust_name(member)
        );
        if !type_arguments.is_empty() {
            write!(path, "::<{}>", type_arguments.join(", ")).expect("String output");
        }
        let lexical = crate::semantics::class_designator_identity(self.unit, receiver)?;
        if lexical == *effective {
            return Some(path);
        }
        let method = |owner| {
            crate::semantics::method_contract_with_safety(
                self.package,
                owner,
                member,
                true,
                is_unsafe,
            )
        };
        let (Some(written), Some(selected)) = (method(&lexical), method(effective)) else {
            return Some(path);
        };
        let expected = written
            .effective_static_result(&lexical)
            .or_else(|| written.return_type.clone());
        let (Some(ValueType::Object(expected)), Some(ValueType::Object(actual))) =
            (expected, selected.effective_static_result(effective))
        else {
            return Some(path);
        };
        if expected == actual {
            return Some(path);
        }
        let upcast = format!(
            "{}::{}",
            rust_object_type_base_name(self.package, &expected),
            rust_object_type_base_name(self.package, &actual),
        );
        let arguments = (0..selected.parameters.len())
            .map(|index| format!("__terrane_factory_arg_{index}"))
            .collect::<Vec<_>>()
            .join(", ");
        let convert = |call| {
            if selected.throws {
                format!("({call}).map({upcast})")
            } else if written.throws {
                format!("Ok({upcast}({call}))")
            } else {
                format!("{upcast}({call})")
            }
        };
        if selected.is_async {
            let result = convert("__terrane_factory_task.await");
            Some(format!(
                "(|{arguments}| {{ let __terrane_factory_task = {path}({arguments}); async move {{ {result} }} }})"
            ))
        } else {
            let call = format!("{path}({arguments})");
            let result = convert(&call);
            Some(format!("(|{arguments}| {result})"))
        }
    }

    fn constructor_signature(&mut self, owner: &ObjectIdentity, construct: &FunctionContract) {
        let loans = LoanSignature::new(self.package, Some(owner), construct, None, None);
        let generics = loans.generics(false);
        self.line_start();
        self.output.push_str("pub fn terrane_construct");
        if !generics.is_empty() {
            write!(self.output, "<{}>", generics.join(", ")).unwrap();
        }
        self.output.push('(');
        for (index, parameter) in construct.parameters.iter().enumerate() {
            if index != 0 {
                self.output.push_str(", ");
            }
            let binding_type = parameter.binding_value_type();
            let ty = binding_type
                .as_ref()
                .and_then(|ty| loans.parameter_type(self.package, ty, index, ""))
                .unwrap_or_else(|| {
                    binding_type
                        .map_or_else(|| "i128".to_owned(), |ty| rust_value_type(self.package, ty))
                });
            let name = self.parameter_source_name(&parameter.name, parameter.span);
            write!(self.output, "{name}: {ty}").unwrap();
        }
        self.output.push_str(if construct.throws {
            ") -> Result<Self, TerraneError>"
        } else {
            ") -> Self"
        });
        if let Some(bound) = loans.receiver_contents_bound() {
            write!(self.output, " where {bound}").unwrap();
        }
        self.output.push_str(" {\n");
    }

    // The public forwarding signature and each dynamic arm must agree on
    // the slot's lenders, even when a concrete body retains fewer inputs.
    fn dispatch_signature(
        &mut self,
        method: &FunctionContract,
        receiver: &str,
        class: Option<&ObjectIdentity>,
    ) -> (Option<String>, LoanSignature) {
        let loans = class.map_or_else(
            || {
                LoanSignature::new_interface(
                    self.package,
                    method.owner_identity.as_ref().expect("method owner"),
                    method,
                )
            },
            |owner| {
                LoanSignature::new_dispatch(
                    self.package,
                    owner,
                    method,
                    method.return_type.as_ref(),
                    None,
                )
            },
        );
        if method.is_unsafe {
            self.output.push_str("unsafe ");
        }
        write!(self.output, "fn {}", function_name(self.package, method)).unwrap();
        self.dispatch_parameters(method, receiver, &loans, class.is_none());
        let throws = method.throws
            || class.is_some_and(|class| self.unit.trait_slot_errors(class, method).is_some());
        let result = method
            .return_type
            .as_ref()
            .filter(|ty| throws || **ty != ValueType::Scalar(ScalarType::None))
            .map(|ty| {
                loans
                    .result_type(self.package, ty)
                    .unwrap_or_else(|| rust_value_type(self.package, ty.clone()))
            });
        let result = if throws {
            Some(format!(
                "Result<{}, TerraneError>",
                result.as_deref().unwrap_or("()")
            ))
        } else {
            result
        };
        (result, loans)
    }

    fn interface_method_future(
        &mut self,
        method: &FunctionContract,
        loans: &LoanSignature,
        result: Option<&str>,
    ) {
        let send = crate::lowering::helpers::future_send_bound(method.task_transferability);
        let lifetime = loans.boxed_future_lifetime(method.written_invocation_mode);
        let output = result.unwrap_or("()");
        write!(
            self.output,
            " -> std::pin::Pin<Box<dyn Future<Output = {output}>{send} + {lifetime}>>",
        )
        .unwrap();
    }

    fn dispatch_parameters(
        &mut self,
        method: &FunctionContract,
        receiver: &str,
        loans: &LoanSignature,
        interface: bool,
    ) {
        let mut generics = loans.generics(false);
        generics.extend(rust_generic_parameter_declarations(
            self.package,
            &method.generic_parameters,
        ));
        if !generics.is_empty() {
            write!(self.output, "<{}>", generics.join(", ")).unwrap();
        }
        write!(self.output, "({}", loans.receiver(receiver)).unwrap();
        for (index, parameter) in method.parameters.iter().enumerate() {
            let binding_type = parameter.binding_value_type();
            let ty = binding_type
                .as_ref()
                .and_then(|ty| loans.parameter_type(self.package, ty, index, ""))
                .unwrap_or_else(|| {
                    if interface {
                        self.forwarded_parameter_type(method, index)
                    } else {
                        binding_type.map_or_else(
                            || "i128".to_owned(),
                            |ty| rust_value_type(self.package, ty),
                        )
                    }
                });
            let name = self.parameter_source_name(&parameter.name, parameter.span);
            write!(self.output, ", {name}: {ty}").unwrap();
        }
        self.output.push(')');
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one decoder emission pass keeps field ordering and diagnostic accumulation auditable"
    )]
    fn object_document_decoder(
        &mut self,
        object: &DescriptorContract,
        class_type: &str,
        generic_declaration: &str,
        fields: &[EffectiveObjectField<'_>],
    ) {
        let (class_line, class_column) = self.source.line_column(object.span.start);
        let class_source = format!("{}:{class_line}:{class_column}", self.unit.source_path);
        let declared_fields = fields
            .iter()
            .map(|field| format!("{:?}", field.metadata.external_name))
            .collect::<Vec<_>>()
            .join(", ");
        self.line(&format!(
            "impl{generic_declaration} TerraneDocumentDecode for {class_type} {{"
        ));
        self.indent += 1;
        self.line("fn terrane_decode_document(");
        self.indent += 1;
        self.line("input: &mut terrane_document_support::Document,");
        self.line("path: &TerraneDocumentPath<'_>,");
        self.line("allow_unknown: bool,");
        self.line("source: &str,");
        self.line("_field_source: &str,");
        self.line("_shape: &TerraneDocumentShape,");
        self.indent -= 1;
        self.line(") -> Result<Self, Vec<TerraneDocumentDiagnostic>> {");
        self.indent += 1;
        self.line("let terrane_document_support::Document::Map(input_map) = input else {");
        self.indent += 1;
        self.line(&format!(
            "return __terrane_document_type_error(input, path, {:?}, source, {:?});",
            object.name, class_source
        ));
        self.indent -= 1;
        self.line("};");
        self.line("let mut value = Self::terrane_construct();");
        self.line("let mut diagnostics = Vec::new();");
        self.line(&format!(
            "let declared_fields: &[&str] = &[{declared_fields}];"
        ));
        self.line("if !allow_unknown {");
        self.indent += 1;
        self.line("for key in input_map.keys() {");
        self.indent += 1;
        self.line("if !declared_fields.contains(&key.as_str()) {");
        self.indent += 1;
        self.line(&format!(
            "diagnostics.push(__terrane_document_diagnostic(&__terrane_document_child_path(path, key), {:?}, \"present\", \"unknown-field\", format!(\"unknown field `{{key}}`\"), source, {:?}));",
            object.name, class_source
        ));
        self.indent -= 1;
        self.line("}");
        self.indent -= 1;
        self.line("}");
        self.indent -= 1;
        self.line("}");
        for field in fields {
            let rust_field = rust_name(&field.name);
            let rust_type = rust_value_type(self.package, field.value_type.clone());
            let external = &field.metadata.external_name;
            let (field_line, field_column) = field.unit.source.line_column(field.span.start);
            let field_source = format!("{}:{field_line}:{field_column}", field.unit.source_path);
            self.line("{");
            self.indent += 1;
            self.line(&format!("let field = input_map.get_mut({external:?});"));
            self.line(&format!(
                "let field_path = __terrane_document_child_path(path, {external:?});"
            ));
            self.line("if field.is_none() {");
            self.indent += 1;
            if field.metadata.defaulted || field.metadata.optional {
                self.line("// The field initializer supplies the absent default.");
            } else {
                self.line(&format!(
                    "diagnostics.push(__terrane_document_diagnostic(&field_path, {:?}, \"missing\", \"missing-required\", \"required field is missing\", source, {:?}));",
                    field.value_type.to_string(), field_source
                ));
            }
            self.indent -= 1;
            self.line("} else {");
            self.indent += 1;
            self.line("let field = field.expect(\"field presence checked\");");
            self.line(&format!(
                "match <{rust_type} as TerraneDocumentDecode>::terrane_decode_document(field, &field_path, allow_unknown, source, {field_source:?}, {}) {{",
                crate::lowering::helpers::rust_document_shape(&field.value_type),
            ));
            self.indent += 1;
            self.line(&format!("Ok(decoded) => value.{rust_field} = decoded,"));
            self.line("Err(mut field_diagnostics) => diagnostics.append(&mut field_diagnostics),");
            self.indent -= 1;
            self.line("}");
            self.indent -= 1;
            self.line("}");
            self.indent -= 1;
            self.line("}");
        }
        if object.interfaces.iter().any(|interface| {
            interface.namespace == "/core/documents" && interface.name == "document-validatable"
        }) {
            self.line("if diagnostics.is_empty() {");
            self.indent += 1;
            self.line("if let Some(message) = value.validate_document() {");
            self.indent += 1;
            self.line(&format!(
                "diagnostics.push(__terrane_document_diagnostic(path, {:?}, \"map\", \"validation\", message, source, {:?}));",
                object.name, class_source
            ));
            self.indent -= 1;
            self.line("}");
            self.indent -= 1;
            self.line("}");
        }
        self.line("if diagnostics.is_empty() {");
        self.indent += 1;
        self.line("Ok(value)");
        self.indent -= 1;
        self.line("} else {");
        self.indent += 1;
        self.line("Err(diagnostics)");
        self.indent -= 1;
        self.line("}");
        self.indent -= 1;
        self.line("}");
        self.indent -= 1;
        self.line("}");
    }

    fn object_document_encoder(
        &mut self,
        class_type: &str,
        generic_declaration: &str,
        fields: &[EffectiveObjectField<'_>],
        custom: bool,
    ) {
        self.line(&format!(
            "impl{generic_declaration} TerraneDocumentEncode for {class_type} {{"
        ));
        self.indent += 1;
        self.line("fn terrane_encode_document(&self, writer: &mut terrane_document_support::JsonWriter) -> Result<(), terrane_document_support::DocumentError> {");
        self.indent += 1;
        if custom {
            self.line(
                "terrane_document_support::write_document_value(writer, &self.to_document().raw)",
            );
            self.indent -= 1;
            self.line("}");
            self.indent -= 1;
            self.line("}");
            return;
        }
        self.line("writer.begin_object()?;");
        for field in fields {
            self.line(&format!("writer.key({:?})?;", field.metadata.external_name));
            self.line(&format!(
                "TerraneDocumentEncode::terrane_encode_document(&self.{}, writer)?;",
                rust_name(&field.name)
            ));
        }
        self.line("writer.end_object()");
        self.indent -= 1;
        self.line("}");
        self.indent -= 1;
        self.line("}");
    }

    fn omit_advanced_stream_object(
        advanced_streams: bool,
        unit: &crate::semantics::SemanticUnit,
        object: &crate::semantics::DescriptorContract,
    ) -> bool {
        unit.bundled
            && unit.namespace == "/core/streams"
            && !advanced_streams
            && match object.kind {
                crate::semantics::ObjectKind::Interface => matches!(
                    object.identity.name.as_str(),
                    "async-byte-reader" | "async-byte-writer"
                ),
                crate::semantics::ObjectKind::Class => matches!(
                    object.identity.name.as_str(),
                    "owned-read-buffer"
                        | "read-buffer-result"
                        | "buffered-read-result"
                        | "buffer-bytes-result"
                        | "buffer-text-result"
                        | "exact-read-progress"
                        | "write-progress"
                ),
                _ => false,
            }
    }

    fn omit_advanced_stream_method(
        advanced_streams: bool,
        unit: &crate::semantics::SemanticUnit,
        method: &crate::semantics::FunctionContract,
    ) -> bool {
        unit.bundled && unit.namespace == "/core/streams" && !advanced_streams && method.is_async
    }

    #[expect(
        clippy::too_many_lines,
        reason = "object lowering emits one complete, ordered Rust object contract"
    )]
    pub(in crate::lowering::emitter) fn object_contract(&mut self, object: &'a DescriptorContract) {
        if let Some(native) = crate::rust_interop::projection::core_native::rust_type(
            &object.identity.namespace,
            &object.identity.name,
        ) {
            let name = rust_object_type_name(self.package, &object.identity);
            let native = self.package.projection.canonical_native_type(native);
            self.line(&format!("pub type {name} = {native};"));
            return;
        }
        let advanced_streams = !self.registry.simple_standard_streams;
        if Self::omit_advanced_stream_object(advanced_streams, self.unit, object) {
            return;
        }
        match object.kind {
            ObjectKind::Interface => {
                let name = rust_object_type_name(self.package, &object.identity);
                let protocol = format!("{name}Protocol");
                let methods = effective_source_interface_methods(self.package, object)
                    .into_iter()
                    .filter(|method| {
                        !Self::omit_advanced_stream_method(advanced_streams, self.unit, method)
                    })
                    .collect::<Vec<_>>();
                let projected_requirements = self
                    .package
                    .projection
                    .item(&object.identity.namespace, &object.identity.name)
                    .and_then(|item| match &item.kind {
                        crate::rust_interop::projection::ProjectedKind::Interface(interface) => {
                            Some(interface)
                        }
                        _ => None,
                    });
                let associated_bounds = projected_requirements
                    .and_then(|interface| interface.associated_type.as_ref())
                    .map(|associated| {
                        let bounds = associated.bounds.join(" + ");
                        if bounds.is_empty() {
                            "'static".to_owned()
                        } else {
                            format!("'static + {bounds}")
                        }
                    });
                let (source_declaration, source_use) =
                    rust_generic_parameters(self.package, &object.generic_parameters);
                let associated_declaration = associated_bounds
                    .as_ref()
                    .map_or_else(String::new, |bounds| format!("TerraneAssociated: {bounds}"));
                let source_declaration = source_declaration
                    .trim_start_matches('<')
                    .trim_end_matches('>')
                    .to_owned();
                let source_use = source_use
                    .trim_start_matches('<')
                    .trim_end_matches('>')
                    .to_owned();
                let generic_declaration = match (
                    associated_declaration.is_empty(),
                    source_declaration.is_empty(),
                ) {
                    (true, true) => String::new(),
                    (true, false) => format!("<{source_declaration}>"),
                    (false, true) => format!("<{associated_declaration}>"),
                    (false, false) => format!("<{associated_declaration}, {source_declaration}>"),
                };
                let generic_use = match (associated_bounds.is_none(), source_use.is_empty()) {
                    (true, true) => String::new(),
                    (true, false) => format!("<{source_use}>"),
                    (false, true) => "<TerraneAssociated>".to_owned(),
                    (false, false) => format!("<TerraneAssociated, {source_use}>"),
                };
                let protocol_use = format!("{protocol}{generic_use}");
                let transfer_bounds = protocol_transfer_bounds(
                    object,
                    projected_requirements.map(|item| (item.send, item.sync)),
                    methods.iter().any(|method| method.is_async),
                );
                let mut trait_bounds = transfer_bounds.to_owned();
                if projected_requirements.is_none() {
                    for inherited in &object.interfaces {
                        let inherited_base = rust_object_type_name(self.package, &inherited.base());
                        let inherited_use = rust_source_type_application(self.package, inherited);
                        if !trait_bounds.is_empty() {
                            trait_bounds.push_str(" + ");
                        }
                        write!(
                            trait_bounds,
                            "{inherited_base}Protocol{}",
                            inherited_use
                                .strip_prefix(&inherited_base)
                                .expect("source type application retains its nominal head"),
                        )
                        .unwrap();
                    }
                }
                let transfer_separator = if trait_bounds.is_empty() { "" } else { " : " };
                let has_unsafe_methods = methods.iter().any(|method| method.is_unsafe);
                if object.is_unsafe || has_unsafe_methods {
                    self.line("#[allow(unsafe_code)]");
                }
                self.line(&format!(
                    "pub {}trait {protocol}{generic_declaration}{transfer_separator}{trait_bounds} {{",
                    if object.is_unsafe { "unsafe " } else { "" }
                ));
                self.indent += 1;
                if !object.resource_owning {
                    self.line(&format!("fn clone_box(&self) -> Box<dyn {protocol_use}>;"));
                    self.line(&format!(
                        "fn separate_box(&self) -> Box<dyn {protocol_use}>;"
                    ));
                }
                if object.resource_owning
                    && self.requires_projected_callback_snapshot(&object.identity)
                {
                    // Foreign cancellation shielding needs an owned callback receiver,
                    // not a public Clone operation on the owning erased value.
                    self.line(&format!(
                        "fn __terrane_callback_snapshot(&self) -> Box<dyn {protocol_use}>;"
                    ));
                }
                for method in methods.iter().filter(|method| {
                    method
                        .owner_identity
                        .as_ref()
                        .is_some_and(|owner| owner.base() == object.identity.base())
                }) {
                    self.line_start();
                    let receiver = match method.written_invocation_mode {
                        InvocationMode::Consuming => "self: Box<Self>",
                        InvocationMode::Mutable => "&mut self",
                        InvocationMode::Shared => "&self",
                    };
                    let (result, loans) = self.dispatch_signature(method, receiver, None);
                    if method.is_async {
                        self.interface_method_future(method, &loans, result.as_deref());
                    } else if let Some(result) = result {
                        write!(self.output, " -> {result}").unwrap();
                    }
                    self.output.push_str(";\n");
                }
                if crate::semantics::interpolatable::is_protocol(&object.identity) {
                    self.emit_interpolation_writer_default(&methods);
                }
                self.indent -= 1;
                self.line("}");
                if !object.resource_owning {
                    self.line(&format!(
                    "impl{generic_declaration} Clone for Box<dyn {protocol_use}> {{ fn clone(&self) -> Self {{ {protocol}::clone_box(&**self) }} }}"
                ));
                }
                if crate::semantics::interpolatable::is_protocol(&object.identity) {
                    self.emit_scalar_interpolation_implementations(&protocol, &methods);
                }
                if methods.is_empty() {
                    self.line(
                        "#[allow(dead_code, reason = \"marker interface storage is materialized only when a value is erased to that marker\")]",
                    );
                }
                self.line(&format!(
                    "pub struct {name}{generic_declaration}(Box<dyn {protocol_use}>);"
                ));
                for ancestor in crate::semantics::effective_object_interfaces(self.package, object)
                {
                    let ancestor_use = rust_source_type_application(self.package, &ancestor);
                    let child_use = format!("{name}{generic_use}");
                    self.line(&format!(
                        "impl{generic_declaration} From<{child_use}> for {ancestor_use} {{ fn from(value: {child_use}) -> Self {{ Self(value.0) }} }}"
                    ));
                }
                if !object.resource_owning {
                    self.line(&format!(
                    "impl{generic_declaration} Clone for {name}{generic_use} {{ fn clone(&self) -> Self {{ Self(self.0.clone()) }} }}"
                ));
                }
                if object.resource_owning
                    && self.requires_projected_callback_snapshot(&object.identity)
                {
                    self.line(&format!(
                        "impl{generic_declaration} {name}{generic_use} {{ fn __terrane_callback_snapshot(&self) -> Self {{ Self({protocol}::__terrane_callback_snapshot(&*self.0)) }} }}"
                    ));
                }
                if projected_requirements.is_some_and(|item| item.requires_drop) {
                    self.line(&format!(
                        "impl{generic_declaration} Drop for {name}{generic_use} {{ fn drop(&mut self) {{}} }}"
                    ));
                }
                if has_unsafe_methods {
                    self.line("#[allow(unsafe_code)]");
                }
                self.line(&format!("impl{generic_declaration} {name}{generic_use} {{"));
                self.indent += 1;
                for method in &methods {
                    self.line_start();
                    let receiver = match method.written_invocation_mode {
                        InvocationMode::Consuming => "self",
                        InvocationMode::Mutable => "&mut self",
                        InvocationMode::Shared => "&self",
                    };
                    self.output.push_str(if method.is_async {
                        "pub async "
                    } else {
                        "pub "
                    });
                    let (result, _) = self.dispatch_signature(method, receiver, None);
                    if let Some(result) = result {
                        write!(self.output, " -> {result}").unwrap();
                    }
                    self.output.push_str(" {\n");
                    self.indent += 1;
                    let arguments = method
                        .parameters
                        .iter()
                        .map(|parameter| {
                            self.parameter_source_name(&parameter.name, parameter.span)
                        })
                        .collect::<Vec<_>>()
                        .join(", ");
                    let forwarded = format!(
                        "self.0.{}({arguments}){}",
                        function_name(self.package, method),
                        if method.is_async { ".await" } else { "" }
                    );
                    self.line(&if method.is_unsafe {
                        format!("unsafe {{ {forwarded} }}")
                    } else {
                        forwarded
                    });
                    self.indent -= 1;
                    self.line("}");
                }
                if self.object_requires_separation(&object.identity) {
                    self.line(&format!("fn terrane_separate(&self) -> Self {{ Self({protocol}::separate_box(&*self.0)) }}"));
                }
                self.indent -= 1;
                self.line("}");
                if let Some(projected_item) = self
                    .package
                    .projection
                    .item(&object.identity.namespace, &object.identity.name)
                    && let crate::rust_interop::projection::ProjectedKind::Interface(interface) =
                        &projected_item.kind
                {
                    if interface.associated_type.is_some() {
                        let applications = self
                            .unit
                            .descriptors
                            .iter()
                            .filter(|candidate| {
                                candidate.kind == ObjectKind::Interface
                                    && candidate.identity.base() == object.identity
                                    && candidate.identity.application.is_some()
                            })
                            .cloned()
                            .collect::<Vec<_>>();
                        for applied in applications {
                            self.projected_interface_implementation(&applied, &applied.identity);
                        }
                    } else {
                        self.projected_interface_implementation(object, &object.identity);
                    }
                }
            }
            ObjectKind::Enum => unreachable!("source enums use their own checked contract"),
            ObjectKind::Trait => {}
            ObjectKind::Type => {
                unreachable!("compiler-owned descriptor templates have no source declaration")
            }
            ObjectKind::Class => {
                let fields = effective_object_fields(self.package, object);
                let instance_fields = fields
                    .iter()
                    .copied()
                    .filter(|field| !field.field.is_static)
                    .collect::<Vec<_>>();
                let static_fields = fields
                    .iter()
                    .copied()
                    .filter(|field| field.field.is_static)
                    .collect::<Vec<_>>();
                // Rust requires a non-recursive use even when a parameter occurs
                // through mutually recursive fields. A zero-sized marker keeps
                // every declared parameter represented without a second layout walk.
                let phantom_parameters = object.generic_parameters.iter().collect::<Vec<_>>();
                let phantom_type = (!phantom_parameters.is_empty()).then(|| {
                    format!(
                        "std::marker::PhantomData<fn({})>",
                        phantom_parameters
                            .iter()
                            .map(|parameter| rust_type_parameter_name(&parameter.name))
                            .collect::<Vec<_>>()
                            .join(", ")
                    )
                });
                let descendants = self.package.class_dispatch_descendants(&object.identity);
                let class_name = rust_object_type_base_name(self.package, &object.identity);
                let field_lifetime = class_has_concrete_field_loans(self.package, &object.identity)
                    .then_some(OBJECT_FIELD_LOAN_LIFETIME);
                // A variant can carry a loan even if this class's own
                // storage has no field using the hierarchy lifetime.
                let phantom_loan = field_lifetime.filter(|_| {
                    !instance_fields.iter().any(|field| {
                        has_explicit_loans(&field.field.value_type, &|identity| {
                            class_has_concrete_field_loans(self.package, identity)
                        })
                    })
                });
                let (generic_declaration, generic_use) = rust_class_generic_parameters(
                    self.package,
                    &object.generic_parameters,
                    field_lifetime,
                );
                let class_type = format!("{class_name}{generic_use}");
                let storage_name = if descendants.is_empty() {
                    class_name.clone()
                } else {
                    format!("{class_name}Storage")
                };
                let storage_type = format!("{storage_name}{generic_use}");
                let all_methods = effective_object_methods(self.unit, object);
                let methods = all_methods
                    .iter()
                    .copied()
                    .filter(|method| !method.is_static)
                    .filter(|method| {
                        !Self::omit_advanced_stream_method(advanced_streams, self.unit, method)
                    })
                    .collect::<Vec<_>>();
                let static_methods = all_methods
                    .iter()
                    .copied()
                    .filter(|method| method.is_static)
                    .filter(|method| {
                        !Self::omit_advanced_stream_method(advanced_streams, self.unit, method)
                    })
                    .collect::<Vec<_>>();
                let descendant_throwing_methods = if methods.iter().any(|method| {
                    method.throws
                        || self
                            .unit
                            .trait_slot_errors(&object.identity, method)
                            .is_some()
                }) {
                    descendants
                        .iter()
                        .map(|descendant| {
                            let unit = self
                                .package
                                .units
                                .iter()
                                .find(|unit| unit.source.id() == descendant.span.file)
                                .expect("class dispatch variant retains its source");
                            effective_object_methods(unit, descendant)
                                .into_iter()
                                .filter(|method| {
                                    !method.is_static
                                        && (method.throws
                                            || unit
                                                .trait_slot_errors(&descendant.identity, method)
                                                .is_some()
                                                && self.package.class_has_dispatch_variants(
                                                    &descendant.identity,
                                                ))
                                })
                                .map(|method| (method.name.as_str(), method.is_unsafe))
                                .collect::<BTreeSet<_>>()
                        })
                        .collect::<Vec<_>>()
                } else {
                    Vec::new()
                };
                let has_destructor = methods.iter().any(|method| method.name == "destruct");
                let constructor = methods.iter().find(|method| method.name == "construct");
                // A fully defaulted field set is not a completed constructor.
                let tracks_construction = has_destructor && constructor.is_some();
                let fields_cloneable = instance_fields.iter().all(|field| {
                    crate::semantics::value_type_is_cloneable(
                        self.package,
                        self.unit,
                        &field.field.value_type,
                    )
                });
                let conditional_generic_clone = !has_destructor
                    && !object.resource_owning
                    && !object.generic_parameters.is_empty()
                    && instance_fields.iter().all(|field| {
                        crate::semantics::value_type_is_cloneable_assuming_parameters(
                            self.package,
                            &field.field.value_type,
                            &object.generic_parameters,
                        )
                    });
                let can_clone = if conditional_generic_clone {
                    true
                } else {
                    !object.resource_owning && fields_cloneable
                };

                let previous_object = self.current_object.replace(object.identity.clone());
                for field in &static_fields {
                    let initializer = self.field_initial_value(*field);
                    let storage = if matches!(field.field.value_type, ValueType::Object(_)) {
                        "TerraneStaticObject"
                    } else {
                        "TerraneSharedCell"
                    };
                    self.line(&format!(
                        "pub static {}: std::sync::LazyLock<{storage}<{}>> = std::sync::LazyLock::new(|| {storage}::new({initializer}));",
                        rust_static_field_name(self.package, &object.identity, &field.field.name),
                        rust_value_type(self.package, field.field.value_type.clone())
                    ));
                }
                self.current_object = previous_object;
                if !static_fields.is_empty() {
                    self.output.push('\n');
                }

                if can_clone {
                    if !object.resource_owning
                        && (object.identity.namespace == "/core/time"
                            && matches!(
                                object.identity.name.as_str(),
                                "duration"
                                    | "duration-subtraction"
                                    | "instant"
                                    | "monotonic-instant"
                                    | "deadline"
                            )
                            || object.identity.namespace == "/core/process-signals"
                                && object.identity.name == "process-signal")
                    {
                        if object.identity.namespace == "/core/process-signals" {
                            self.line("#[derive(Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]");
                        } else {
                            self.line("#[derive(Clone, Eq, PartialEq, Ord, PartialOrd)]");
                        }
                    } else {
                        self.line("#[derive(Clone)]");
                    }
                }
                self.line(&format!(
                    "pub struct {storage_name}{generic_declaration} {{"
                ));
                self.indent += 1;
                if tracks_construction {
                    self.line("__terrane_constructed: bool,");
                }
                if has_destructor && !object.resource_owning {
                    self.line("__terrane_lifetime: std::sync::Arc<()>,");
                }
                if let Some(phantom_type) = &phantom_type {
                    self.line(&format!("__terrane_phantom: {phantom_type},"));
                }
                if let Some(lifetime) = phantom_loan {
                    self.line(&format!(
                        "__terrane_loan: std::marker::PhantomData<&{lifetime} ()>,"
                    ));
                }
                for field in &instance_fields {
                    let field_type = if let Some(lifetime) = field_lifetime {
                        rust_value_type_named_loans(
                            self.package,
                            field.field.value_type.clone(),
                            lifetime,
                        )
                    } else {
                        rust_value_type(self.package, field.field.value_type.clone())
                    };
                    let field_type = if field.field.required {
                        format!("Option<{field_type}>")
                    } else {
                        field_type
                    };
                    self.line(&format!(
                        "pub {}: {field_type},",
                        rust_name(&field.field.name)
                    ));
                }
                self.indent -= 1;
                self.line("}");
                self.line(&format!("impl{generic_declaration} {storage_type} {{"));
                self.indent += 1;
                if let Some(construct) = constructor {
                    let required_fields = instance_fields
                        .iter()
                        .filter(|field| field.field.required)
                        .map(|field| field.field.name.as_str())
                        .collect::<BTreeSet<_>>();
                    if !required_fields.is_empty()
                        && !constructor_proves_fields(self.unit, construct, &required_fields)
                    {
                        unreachable!("semantic analysis must prove required field initialization");
                    }
                    self.constructor_signature(&object.identity, construct);
                    self.indent += 1;
                    let parameter_names = construct
                        .parameters
                        .iter()
                        .map(|parameter| {
                            self.parameter_source_name(&parameter.name, parameter.span)
                        })
                        .collect::<BTreeSet<_>>();
                    let mut value_name = "__terrane_constructed_value".to_owned();
                    while parameter_names.contains(&value_name) {
                        value_name.push('_');
                    }
                    self.line(&format!("let mut {value_name} = Self {{"));
                    self.indent += 1;
                    if tracks_construction {
                        self.line("__terrane_constructed: false,");
                    }
                    if phantom_type.is_some() {
                        self.line("__terrane_phantom: std::marker::PhantomData,");
                    }
                    if phantom_loan.is_some() {
                        self.line("__terrane_loan: std::marker::PhantomData,");
                    }
                    for field in &instance_fields {
                        let value = self.field_initial_value(*field);
                        self.line(&format!("{}: {value},", rust_name(&field.field.name)));
                    }
                    if has_destructor && !object.resource_owning {
                        self.line("__terrane_lifetime: std::sync::Arc::new(()),");
                    }
                    self.indent -= 1;
                    self.line("};");
                    let arguments = construct
                        .parameters
                        .iter()
                        .map(|parameter| {
                            self.parameter_source_name(&parameter.name, parameter.span)
                        })
                        .collect::<Vec<_>>()
                        .join(", ");
                    self.line(&format!(
                        "{value_name}.construct({arguments}){};",
                        if construct.throws { "?" } else { "" }
                    ));
                    if tracks_construction {
                        self.line(&format!("{value_name}.__terrane_constructed = true;"));
                    }
                    self.line(&if construct.throws {
                        format!("Ok({value_name})")
                    } else {
                        value_name
                    });
                    self.indent -= 1;
                    self.line("}");
                } else {
                    self.line("pub fn terrane_construct() -> Self {");
                    self.indent += 1;
                    self.line("Self {");
                    self.indent += 1;
                    if phantom_type.is_some() {
                        self.line("__terrane_phantom: std::marker::PhantomData,");
                    }
                    if phantom_loan.is_some() {
                        self.line("__terrane_loan: std::marker::PhantomData,");
                    }
                    for field in &instance_fields {
                        let value = self.field_initial_value(*field);
                        self.line(&format!("{}: {value},", rust_name(&field.field.name)));
                    }
                    if has_destructor && !object.resource_owning {
                        self.line("__terrane_lifetime: std::sync::Arc::new(()),");
                    }
                    self.indent -= 1;
                    self.line("}");
                    self.indent -= 1;
                    self.line("}");
                }
                if has_destructor && !object.resource_owning {
                    self.line("pub fn terrane_separate(&self) -> Self {");
                    self.indent += 1;
                    self.line("let mut value = self.clone();");
                    self.line("value.__terrane_lifetime = std::sync::Arc::new(());");
                    self.line("value");
                    self.indent -= 1;
                    self.line("}");
                }
                let previous_object = self.current_object.replace(object.identity.clone());
                for method in &methods {
                    let (method_unit, function) =
                        source_method_declaration(self.package, object, method);
                    self.with_source_unit(method_unit, |emitter| {
                        emitter.object_method(function, None);
                        if method.is_async
                            && !emitter
                                .unit
                                .field_observations
                                .shared_async
                                .unavailable
                                .contains(&method.span)
                            && matches!(
                                method.written_invocation_mode,
                                InvocationMode::Shared | InvocationMode::Mutable
                            )
                        {
                            emitter.object_shared_async_method(function);
                        }
                    });
                }
                if descendants.is_empty() {
                    for method in &static_methods {
                        self.emit_effective_static_method(object, method);
                    }
                }
                let destructors = object_destructor_chain(self.unit, object);
                for (index, destructor) in destructors
                    .iter()
                    .take(destructors.len().saturating_sub(1))
                    .enumerate()
                {
                    let (method_unit, function) =
                        source_method_declaration(self.package, object, destructor);
                    self.with_source_unit(method_unit, |emitter| {
                        emitter.object_method(function, Some(&format!("terrane_destruct_{index}")));
                    });
                }
                self.current_object = previous_object;
                self.indent -= 1;
                self.line("}");
                if self.registry.typed_documents.decode
                    && object.interfaces.iter().any(|interface| {
                        interface.namespace == "/core/documents"
                            && interface.name == "document-decodable"
                    })
                    && object.base.is_none()
                    && descendants.is_empty()
                    && !crate::semantics::documents::polymorphic_document_type(
                        self.package,
                        &ValueType::Object(object.identity.clone()),
                        &mut BTreeSet::new(),
                        false,
                    )
                    && !object.resource_owning
                    && !methods.iter().any(|method| method.name == "construct")
                    && instance_fields.iter().all(|field| {
                        crate::semantics::documents::supported_document_field(
                            self.unit,
                            &field.field.value_type,
                            &mut BTreeSet::new(),
                        )
                    })
                {
                    self.object_document_decoder(
                        object,
                        &class_type,
                        &generic_declaration,
                        &instance_fields,
                    );
                }
                if self.registry.typed_documents.encode
                    && object.interfaces.iter().any(|interface| {
                        interface.namespace == "/core/documents"
                            && matches!(
                                interface.name.as_str(),
                                "document-encodable" | "serializable"
                            )
                    })
                    && object.base.is_none()
                    && descendants.is_empty()
                    && !crate::semantics::documents::polymorphic_document_type(
                        self.package,
                        &ValueType::Object(object.identity.clone()),
                        &mut BTreeSet::new(),
                        true,
                    )
                    && !object.resource_owning
                    && (object.interfaces.iter().any(|interface| {
                        interface.namespace == "/core/documents" && interface.name == "serializable"
                    }) || !instance_fields.iter().any(|field| {
                        field.metadata.secret
                            || field.metadata.visibility != "public"
                            || !crate::semantics::documents::supported_document_encodable_field(
                                self.unit,
                                &field.field.value_type,
                                &mut BTreeSet::new(),
                            )
                    }))
                {
                    let custom = object.interfaces.iter().any(|interface| {
                        interface.namespace == "/core/documents" && interface.name == "serializable"
                    });
                    self.object_document_encoder(
                        &class_type,
                        &generic_declaration,
                        &instance_fields,
                        custom,
                    );
                }
                if !descendants.is_empty() {
                    if can_clone {
                        self.line("#[derive(Clone)]");
                    }
                    self.line(&format!("pub enum {class_name}{generic_declaration} {{"));
                    self.indent += 1;
                    self.line(&format!("Own({storage_type}),"));
                    for descendant in &descendants {
                        let descendant_type =
                            rust_object_type_name(self.package, &descendant.identity);
                        let ty = field_lifetime.map_or_else(
                            || descendant_type.clone(),
                            |lifetime| {
                                rust_value_type_named_loans(
                                    self.package,
                                    ValueType::Object(descendant.identity.clone()),
                                    lifetime,
                                )
                            },
                        );
                        self.line(&format!("{descendant_type}({ty}),"));
                    }
                    self.indent -= 1;
                    self.line("}");
                    self.line(&format!("impl{generic_declaration} {class_type} {{"));
                    self.indent += 1;
                    if let Some(construct) =
                        methods.iter().find(|method| method.name == "construct")
                    {
                        self.constructor_signature(&object.identity, construct);
                        self.indent += 1;
                        let arguments = construct
                            .parameters
                            .iter()
                            .map(|parameter| {
                                self.parameter_source_name(&parameter.name, parameter.span)
                            })
                            .collect::<Vec<_>>()
                            .join(", ");
                        if construct.throws {
                            self.line(&format!(
                                "Ok(Self::Own({storage_name}::terrane_construct({arguments})?))"
                            ));
                        } else {
                            self.line(&format!(
                                "Self::Own({storage_name}::terrane_construct({arguments}))"
                            ));
                        }
                        self.indent -= 1;
                        self.line("}");
                    } else {
                        self.line(&format!(
                            "pub fn terrane_construct() -> Self {{ Self::Own({storage_name}::terrane_construct()) }}"
                        ));
                    }
                    let previous_object = self.current_object.replace(object.identity.clone());
                    for method in &static_methods {
                        self.emit_effective_static_method(object, method);
                    }
                    self.current_object = previous_object;
                    let hierarchy_has_destructor = has_destructor
                        || descendants.iter().any(|descendant| {
                            object_has_destructor(self.package, &descendant.identity)
                        });
                    if hierarchy_has_destructor {
                        self.line("pub fn terrane_separate(&self) -> Self {");
                        self.indent += 1;
                        self.line("match self {");
                        self.indent += 1;
                        let own_copy = if has_destructor {
                            "value.terrane_separate()"
                        } else {
                            "value.clone()"
                        };
                        self.line(&format!("Self::Own(value) => Self::Own({own_copy}),"));
                        for descendant in &descendants {
                            let descendant_type =
                                rust_object_type_name(self.package, &descendant.identity);
                            let descendant_has_destructor =
                                object_has_destructor(self.package, &descendant.identity);
                            let copy = if descendant_has_destructor {
                                "value.terrane_separate()"
                            } else {
                                "value.clone()"
                            };
                            self.line(&format!(
                                "Self::{descendant_type}(value) => Self::{descendant_type}({copy}),"
                            ));
                        }
                        self.indent -= 1;
                        self.line("}");
                        self.indent -= 1;
                        self.line("}");
                    }
                    for method in methods
                        .iter()
                        .filter(|method| !matches!(method.name.as_str(), "construct" | "destruct"))
                    {
                        if method.is_unsafe {
                            self.line("#[allow(unsafe_code)]");
                        }
                        self.line_start();
                        let receiver = match method.written_invocation_mode {
                            InvocationMode::Consuming => "self",
                            InvocationMode::Mutable => "&mut self",
                            InvocationMode::Shared => "&self",
                        };
                        self.output.push_str(if method.is_async {
                            "pub async "
                        } else {
                            "pub "
                        });
                        let (result, loans) =
                            self.dispatch_signature(method, receiver, Some(&object.identity));
                        if let Some(result) = &result {
                            write!(self.output, " -> {result}").unwrap();
                        }
                        if let Some(bound) = loans.receiver_contents_bound() {
                            write!(self.output, " where {bound}").unwrap();
                        }
                        self.output.push_str(" {\n");
                        self.indent += 1;
                        self.line("match self {");
                        self.indent += 1;
                        let arguments = method
                            .parameters
                            .iter()
                            .map(|parameter| {
                                self.parameter_source_name(&parameter.name, parameter.span)
                            })
                            .collect::<Vec<_>>()
                            .join(", ");
                        let mut receiver_binding = "value".to_owned();
                        while method.parameters.iter().any(|parameter| {
                            self.parameter_source_name(&parameter.name, parameter.span)
                                == receiver_binding
                        }) {
                            receiver_binding.push('_');
                        }
                        let method_name = function_name(self.package, method);
                        let throws = method.throws
                            || self
                                .unit
                                .trait_slot_errors(&object.identity, method)
                                .is_some();
                        let forward = |target: String, variant: usize| {
                            let target_throws = if variant == 0 {
                                method.throws
                            } else {
                                throws
                                    && descendant_throwing_methods[variant - 1]
                                        .contains(&(method.name.as_str(), method.is_unsafe))
                            };
                            let target = if method.is_async {
                                format!("{target}.await")
                            } else {
                                target
                            };
                            let target = if method.is_unsafe {
                                format!("unsafe {{ {target} }}")
                            } else {
                                target
                            };
                            if throws && !target_throws {
                                format!("Ok({target})")
                            } else {
                                target
                            }
                        };
                        self.line(&format!(
                            "Self::Own({receiver_binding}) => {},",
                            forward(format!("{receiver_binding}.{method_name}({arguments})"), 0)
                        ));
                        for (index, descendant) in descendants.iter().enumerate() {
                            let descendant_type =
                                rust_object_type_name(self.package, &descendant.identity);
                            self.line(&format!(
                                "Self::{descendant_type}({receiver_binding}) => {},",
                                forward(
                                    format!("{receiver_binding}.{method_name}({arguments})"),
                                    index + 1
                                )
                            ));
                        }
                        self.indent -= 1;
                        self.line("}");
                        self.indent -= 1;
                        self.line("}");
                        if method.is_async
                            && self
                                .package
                                .shared_async_slot_available(&object.identity, method)
                            && matches!(
                                method.written_invocation_mode,
                                InvocationMode::Shared | InvocationMode::Mutable
                            )
                        {
                            self.line_start();
                            write!(
                                self.output,
                                "pub async fn __terrane_shared_async_{method_name}"
                            )
                            .unwrap();
                            self.dispatch_parameters(
                                method,
                                "__terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone",
                                &loans,
                                false,
                            );
                            if let Some(result) = result {
                                write!(self.output, " -> {result}").unwrap();
                            }
                            if let Some(bound) = loans.receiver_contents_bound() {
                                write!(self.output, " where {bound}").unwrap();
                            }
                            self.output.push_str(" {\n");
                            self.indent += 1;
                            self.line("let __terrane_variant = {");
                            self.indent += 1;
                            self.line("let value = __terrane_shared_handle.lock().expect(\"shared async receiver lock poisoned\");");
                            self.line("match &*value {");
                            self.indent += 1;
                            self.line("Self::Own(_) => 0,");
                            for (index, descendant) in descendants.iter().enumerate() {
                                let variant =
                                    rust_object_type_name(self.package, &descendant.identity);
                                self.line(&format!("Self::{variant}(_) => {},", index + 1));
                            }
                            self.indent -= 1;
                            self.line("}");
                            self.indent -= 1;
                            self.line("};");
                            self.line("match __terrane_variant {");
                            self.indent += 1;
                            for (index, (variant, target)) in
                                std::iter::once(("Own".to_owned(), storage_type.clone()))
                                    .chain(descendants.iter().map(|descendant| {
                                        let ty = rust_object_type_name(
                                            self.package,
                                            &descendant.identity,
                                        );
                                        (ty.clone(), ty)
                                    }))
                                    .enumerate()
                            {
                                let target = target.replacen('<', "::<", 1);
                                let call = format!(
                                    "{target}::__terrane_shared_async_{method_name}(TerraneSharedProjection::new(__terrane_shared_handle, |value: &Self| match value {{ Self::{variant}(value) => value, _ => unreachable!(\"shared receiver variant changed\") }}, |value: &mut Self| match value {{ Self::{variant}(value) => value, _ => unreachable!(\"shared receiver variant changed\") }}){}{arguments})",
                                    if arguments.is_empty() { "" } else { ", " }
                                );
                                self.line(&format!("{index} => {},", forward(call, index)));
                            }
                            self.line("_ => unreachable!(\"invalid shared receiver variant\"),");
                            self.indent -= 1;
                            self.line("}");
                            self.indent -= 1;
                            self.line("}");
                        }
                    }
                    for field in &instance_fields {
                        let field_name = rust_name(&field.name);
                        let field_type = field_lifetime.map_or_else(
                            || rust_value_type(self.package, field.value_type.clone()),
                            |lifetime| {
                                rust_value_type_named_loans(
                                    self.package,
                                    field.value_type.clone(),
                                    lifetime,
                                )
                            },
                        );
                        self.line(&format!(
                            "pub fn terrane_field_{field_name}(&self) -> &{field_type} {{"
                        ));
                        self.indent += 1;
                        self.line("match self {");
                        self.indent += 1;
                        let own_access = if field.field.required {
                            format!(
                                "value.{field_name}.as_ref().expect(\"required field initialized\")"
                            )
                        } else {
                            format!("&value.{field_name}")
                        };
                        self.line(&format!("Self::Own(value) => {own_access},"));
                        for descendant in &descendants {
                            let descendant_type =
                                rust_object_type_name(self.package, &descendant.identity);
                            if self
                                .package
                                .class_has_dispatch_variants(&descendant.identity)
                            {
                                self.line(&format!(
                                    "Self::{descendant_type}(value) => value.terrane_field_{field_name}(),"
                                ));
                            } else if field.field.required {
                                self.line(&format!(
                                    "Self::{descendant_type}(value) => value.{field_name}.as_ref().expect(\"required field initialized\"),"
                                ));
                            } else {
                                self.line(&format!(
                                    "Self::{descendant_type}(value) => &value.{field_name},"
                                ));
                            }
                        }
                        self.indent -= 1;
                        self.line("}");
                        self.indent -= 1;
                        self.line("}");
                        self.line(&format!(
                            "pub fn terrane_field_{field_name}_mut(&mut self) -> &mut {field_type} {{"
                        ));
                        self.indent += 1;
                        self.line("match self {");
                        self.indent += 1;
                        let own_mut_access = if field.field.required {
                            format!(
                                "value.{field_name}.as_mut().expect(\"required field initialized\")"
                            )
                        } else {
                            format!("&mut value.{field_name}")
                        };
                        self.line(&format!("Self::Own(value) => {own_mut_access},"));
                        for descendant in &descendants {
                            let descendant_type =
                                rust_object_type_name(self.package, &descendant.identity);
                            if self
                                .package
                                .class_has_dispatch_variants(&descendant.identity)
                            {
                                self.line(&format!(
                                    "Self::{descendant_type}(value) => value.terrane_field_{field_name}_mut(),"
                                ));
                            } else if field.field.required {
                                self.line(&format!(
                                    "Self::{descendant_type}(value) => value.{field_name}.as_mut().expect(\"required field initialized\"),"
                                ));
                            } else {
                                self.line(&format!(
                                    "Self::{descendant_type}(value) => &mut value.{field_name},"
                                ));
                            }
                        }
                        self.indent -= 1;
                        self.line("}");
                        self.indent -= 1;
                        self.line("}");
                        if field.field.required {
                            self.line(&format!(
                                "pub fn terrane_field_{field_name}_slot_mut(&mut self) -> &mut Option<{field_type}> {{"
                            ));
                            self.indent += 1;
                            self.line("match self {");
                            self.indent += 1;
                            self.line(&format!("Self::Own(value) => &mut value.{field_name},"));
                            for descendant in &descendants {
                                let descendant_type =
                                    rust_object_type_name(self.package, &descendant.identity);
                                if self
                                    .package
                                    .class_has_dispatch_variants(&descendant.identity)
                                {
                                    self.line(&format!(
                                        "Self::{descendant_type}(value) => value.terrane_field_{field_name}_slot_mut(),"
                                    ));
                                } else {
                                    self.line(&format!(
                                        "Self::{descendant_type}(value) => &mut value.{field_name},"
                                    ));
                                }
                            }
                            self.indent -= 1;
                            self.line("}");
                            self.indent -= 1;
                            self.line("}");
                        }
                    }
                    self.indent -= 1;
                    self.line("}");
                }
                for interface_identity in
                    &crate::semantics::effective_object_interfaces(self.package, object)
                {
                    if !advanced_streams
                        && interface_identity.namespace == "/core/streams"
                        && matches!(
                            interface_identity.name.as_str(),
                            "async-byte-reader" | "async-byte-writer"
                        )
                    {
                        continue;
                    }
                    if interface_identity.namespace == "/core/errors"
                        && interface_identity.name == "throwable"
                    {
                        continue;
                    }
                    let projected_interface = self
                        .package
                        .projection
                        .item(&interface_identity.namespace, &interface_identity.name)
                        .is_some_and(|item| {
                            matches!(
                                item.kind,
                                crate::rust_interop::projection::ProjectedKind::Interface(_)
                            )
                        });
                    if object.resource_owning && projected_interface {
                        self.projected_interface_implementation(object, interface_identity);
                        continue;
                    }
                    let (interface_unit, interface) = self
                        .package
                        .units
                        .iter()
                        .find_map(|unit| {
                            unit.descriptors
                                .iter()
                                .find(|candidate| {
                                    candidate.span.file == unit.source.id()
                                        && candidate.identity.base() == interface_identity.base()
                                })
                                .map(|interface| (unit, interface))
                        })
                        .expect("validated interface declaration");
                    let interface_type =
                        rust_source_type_application(self.package, interface_identity);
                    let interface_base =
                        rust_object_type_name(self.package, &interface.identity.base());
                    let protocol = format!(
                        "{interface_base}Protocol{}",
                        interface_type
                            .strip_prefix(&interface_base)
                            .expect("source type application retains its nominal head"),
                    );
                    let native_traits = self
                        .package
                        .projection
                        .item(&interface.identity.namespace, &interface.identity.name)
                        .and_then(|item| match &item.kind {
                            crate::rust_interop::projection::ProjectedKind::Interface(
                                interface,
                            ) => Some((interface.send, interface.sync)),
                            _ => None,
                        });
                    let transfer_bounds = protocol_transfer_bounds(
                        interface,
                        native_traits,
                        effective_object_methods(interface_unit, interface)
                            .iter()
                            .any(|method| method.is_async),
                    );
                    let implementation_bounds = if object.generic_parameters.is_empty() {
                        String::new()
                    } else {
                        format!(
                            " where {class_type}: {}{}{}'static",
                            if interface.resource_owning {
                                ""
                            } else {
                                "Clone + "
                            },
                            transfer_bounds,
                            if transfer_bounds.is_empty() {
                                ""
                            } else {
                                " + "
                            },
                        )
                    };
                    if interface.is_unsafe
                        || effective_object_methods(interface_unit, interface)
                            .iter()
                            .any(|method| method.is_unsafe)
                    {
                        self.line("#[allow(unsafe_code)]");
                    }
                    self.line(&format!(
                        "{}impl{generic_declaration} {protocol} for {class_type}{implementation_bounds} {{",
                        if interface.is_unsafe { "unsafe " } else { "" }
                    ));
                    self.indent += 1;
                    if !interface.resource_owning {
                        self.line(&format!(
                        "fn clone_box(&self) -> Box<dyn {protocol}> {{ Box::new(self.clone()) }}"
                    ));
                        if self.object_requires_separation(&object.identity) {
                            self.line(&format!(
                            "fn separate_box(&self) -> Box<dyn {protocol}> {{ Box::new(self.terrane_separate()) }}"
                        ));
                        } else {
                            self.line(&format!(
                            "fn separate_box(&self) -> Box<dyn {protocol}> {{ Box::new(self.clone()) }}"
                        ));
                        }
                    }
                    if interface.resource_owning
                        && self.requires_projected_callback_snapshot(interface_identity)
                    {
                        self.line(&format!(
                            "fn __terrane_callback_snapshot(&self) -> Box<dyn {protocol}> {{ Box::new(self.clone()) }}"
                        ));
                    }
                    let substitutions = interface
                        .generic_parameters
                        .iter()
                        .zip(&interface_identity.type_arguments)
                        .map(|(parameter, argument)| (parameter.name.clone(), argument.clone()))
                        .collect();
                    let interface_methods =
                        effective_source_interface_methods(self.package, interface)
                            .into_iter()
                            .map(|method| {
                                let mut method = crate::semantics::bind_projected_requirement(
                                    &method,
                                    interface_identity.application.as_deref(),
                                );
                                method.substitute_source_signature(&substitutions);
                                method
                            })
                            .collect::<Vec<_>>();
                    for method in interface_methods.iter().filter(|method| {
                        method
                            .owner_identity
                            .as_ref()
                            .is_some_and(|owner| owner.base() == interface.identity.base())
                    }) {
                        let implementation = effective_object_methods(self.unit, object)
                            .into_iter()
                            .find(|candidate| {
                                candidate.name == method.name
                                    && !candidate.is_static
                                    && candidate.is_unsafe == method.is_unsafe
                            });
                        self.line_start();
                        let implementation_mode = implementation
                            .map_or(method.written_invocation_mode, |implementation| {
                                implementation.written_invocation_mode
                            });
                        let receiver = match (method.written_invocation_mode, implementation_mode) {
                            (InvocationMode::Consuming, InvocationMode::Mutable) => {
                                "mut self: Box<Self>"
                            }
                            (InvocationMode::Consuming, _) => "self: Box<Self>",
                            (InvocationMode::Mutable, _) => "&mut self",
                            (InvocationMode::Shared, _) => "&self",
                        };
                        let (result, loans) = self.dispatch_signature(method, receiver, None);
                        if method.is_async {
                            self.interface_method_future(method, &loans, result.as_deref());
                        } else if let Some(result) = result {
                            write!(self.output, " -> {result}").unwrap();
                        }
                        self.output.push_str(" {\n");
                        self.indent += 1;
                        let mut arguments = method
                            .parameters
                            .iter()
                            .map(|parameter| {
                                self.parameter_source_name(&parameter.name, parameter.span)
                            })
                            .collect::<Vec<_>>()
                            .join(", ");
                        if method.is_async {
                            self.line_start();
                            self.output.push_str("Box::pin(async move { ");
                        }
                        if let Some(implementation) = implementation {
                            if crate::semantics::interpolatable::borrows_key(self.unit, method)
                                && !crate::semantics::interpolatable::borrows_key(
                                    self.unit,
                                    implementation,
                                )
                            {
                                arguments.push_str(".to_owned()");
                            }
                            let receiver = match implementation.written_invocation_mode {
                                InvocationMode::Shared => "&*self",
                                InvocationMode::Mutable => "&mut *self",
                                InvocationMode::Consuming => {
                                    debug_assert_eq!(
                                        method.written_invocation_mode,
                                        InvocationMode::Consuming
                                    );
                                    "*self"
                                }
                            };
                            let call = format!(
                                "{class_name}::{}({receiver}, {arguments})",
                                function_name(self.package, implementation),
                            );
                            let call = if implementation.is_unsafe {
                                format!("unsafe {{ {call} }}")
                            } else {
                                call
                            };
                            let call = if method.is_async {
                                format!("{call}.await")
                            } else {
                                call
                            };
                            let implementation_throws = implementation.throws
                                || !descendants.is_empty()
                                    && self
                                        .unit
                                        .trait_slot_errors(&object.identity, implementation)
                                        .is_some();
                            let call = if method.throws && !implementation_throws {
                                format!("Ok({call})")
                            } else {
                                call
                            };
                            write!(self.output, "{call}").unwrap();
                        } else {
                            let binding = self
                                .package
                                .projection
                                .bind_native_method(
                                    &interface.identity.namespace,
                                    &interface.identity.name,
                                    None,
                                    &method.name,
                                    method.is_static,
                                    method.is_unsafe,
                                )
                                .expect("validated default binding")
                                .expect("projected default method");
                            let (owner_rust_path, native_name) = binding
                                .target_path()
                                .and_then(|path| path.rsplit_once("::"))
                                .expect("qualified default method target");
                            let mut projected_method = binding
                                .operation()
                                .expect("default method")
                                .invocation
                                .as_ref()
                                .clone();
                            if let (Some(application), Some(projected_item)) = (
                                interface_identity.application.as_deref(),
                                self.package
                                    .projection
                                    .item(&interface_identity.namespace, &interface_identity.name),
                            ) && let crate::rust_interop::projection::ProjectedKind::Interface(
                                projected_interface,
                            ) = &projected_item.kind
                                && let Some(associated) = &projected_interface.associated_type
                            {
                                let application = crate::semantics::destination_projected_type(
                                    self.package,
                                    application,
                                )
                                .expect("validated projected associated type");
                                let reference =
                                    crate::rust_interop::projection::ProjectedAssociatedTypeRef {
                                        owner: "Self".to_owned(),
                                        owner_type: None,
                                        owner_arguments: Vec::new(),
                                        trait_rust_path: associated
                                            .rust_path
                                            .rsplit_once("::")
                                            .map(|(owner, _)| owner.to_owned()),
                                        trait_arguments: Vec::new(),
                                        member: associated.name.clone(),
                                    };
                                for parameter in &mut projected_method.parameters {
                                    parameter.ty.bind_associated(&reference, &application);
                                }
                                projected_method
                                    .result
                                    .bind_associated(&reference, &application);
                            }
                            let rust_arguments = projected_method
                                .parameters
                                .iter()
                                .zip(&method.parameters)
                                .map(|(projected, parameter)| {
                                    if projected.preserves_borrowed_storage()
                                        && (!projected_method.is_async()
                                            || projected.mutable_borrow)
                                    {
                                        let name = self
                                            .parameter_source_name(&parameter.name, parameter.span);
                                        return name;
                                    }
                                    let converted = projected_callback_output_expression(
                                        &self
                                            .parameter_source_name(&parameter.name, parameter.span),
                                        &projected.ty,
                                        self.package,
                                    );
                                    if projected.borrowed {
                                        format!(
                                            "&{}{converted}",
                                            if projected.mutable_borrow { "mut " } else { "" }
                                        )
                                    } else {
                                        converted
                                    }
                                })
                                .collect::<Vec<_>>()
                                .join(", ");
                            let receiver = match method.written_invocation_mode {
                                InvocationMode::Shared => "&*self",
                                InvocationMode::Mutable => "&mut *self",
                                InvocationMode::Consuming => "*self",
                            };
                            let call = format!(
                                "<{class_type} as {owner_rust_path}>::{native_name}({receiver}, {rust_arguments})",
                            );
                            let call = if projected_method.is_unsafe {
                                format!("unsafe {{ {call} }}")
                            } else {
                                call
                            };
                            let call = if method.is_async {
                                format!("{call}.await")
                            } else {
                                call
                            };
                            let call = if projected_method.fallible() {
                                format!(
                                    "match {call} {{ Ok(value) => value, Err(error) => return Err(crate::TerraneForeignError(crate::TerraneError::custom_raised(crate::TERRANE_DEPENDENCY_ERROR, format!(\"Rust dependency `{}` member `{}` failed: {{error}}\"), crate::TERRANE_NO_SITE))) }}",
                                    owner_rust_path, projected_method.name
                                )
                            } else {
                                call
                            };
                            let direct = !method.throws
                                && !projected_method.fallible()
                                && projected_method.result.has_identity_representation()
                                && projected_method
                                    .parameters
                                    .iter()
                                    .all(|p| p.ty.has_identity_representation());
                            if direct {
                                self.output.push_str(&call);
                            } else {
                                let converted = projected_callback_input_expression(
                                    "__terrane_default",
                                    &projected_method.result,
                                    &projected_method.result.rust_type(),
                                );
                                let result_type = method.return_type.clone().map_or_else(
                                    || "()".to_owned(),
                                    |value_type| rust_value_type(self.package, value_type),
                                );
                                let boundary = if method.is_async {
                                    format!(
                                        "(async move {{ let __terrane_default = {call}; Ok::<{result_type}, crate::TerraneForeignError>({converted}) }}).await"
                                    )
                                } else {
                                    format!(
                                        "(|| -> Result<{result_type}, crate::TerraneForeignError> {{ let __terrane_default = {call}; Ok({converted}) }})()"
                                    )
                                };
                                if method.throws {
                                    write!(
                                    self.output,
                                    "{boundary}.map_err(|error| error.raised(crate::TERRANE_NO_SITE))"
                                )
                                .expect("writing to a string cannot fail");
                                } else {
                                    self.output
                                        .push_str(&native_callback_result(&boundary, self.package));
                                }
                            }
                        }
                        if method.is_async {
                            self.output.push_str(" })");
                        }
                        self.output.push('\n');
                        self.indent -= 1;
                        self.line("}");
                    }
                    self.indent -= 1;
                    self.line("}");
                    self.line(&format!(
                        "impl{generic_declaration} From<{class_type}> for {interface_type}{implementation_bounds} {{ fn from(value: {class_type}) -> Self {{ Self(Box::new(value)) }} }}"
                    ));
                    self.projected_interface_implementation(object, interface_identity);
                }
                if has_destructor {
                    let awaits_destruction =
                        destructors.iter().any(|destructor| destructor.is_async);
                    self.line(&format!(
                        "impl{generic_declaration} Drop for {storage_type} {{"
                    ));
                    self.indent += 1;
                    self.line("fn drop(&mut self) {");
                    self.indent += 1;
                    if tracks_construction {
                        self.line("if !self.__terrane_constructed { return; }");
                    }
                    if !object.resource_owning {
                        self.line(
                            "if std::sync::Arc::strong_count(&self.__terrane_lifetime) != 1 { return; }",
                        );
                    }
                    if awaits_destruction {
                        self.line("__terrane_await_destructor(async {");
                        self.indent += 1;
                    }
                    for (index, destructor) in destructors.iter().enumerate().rev() {
                        let method = if index + 1 == destructors.len() {
                            "destruct".to_owned()
                        } else {
                            format!("terrane_destruct_{index}")
                        };
                        let wait = if destructor.is_async { ".await" } else { "" };
                        if destructor.throws {
                            // Drop has no caller to propagate a source error to.
                            self.line(&format!(
                                "if let Err(error) = self.{method}(){wait} {{ __terrane_uncaught(error); }}"
                            ));
                        } else {
                            self.line(&format!("self.{method}(){wait};"));
                        }
                    }
                    if awaits_destruction {
                        self.indent -= 1;
                        self.line("});");
                    }
                    self.indent -= 1;
                    self.line("}");
                    self.indent -= 1;
                    self.line("}");
                }
            }
        }
    }

    fn field_initial_value(&mut self, effective: EffectiveObjectField<'a>) -> String {
        let field = effective.field;
        if field.required {
            return "None".to_owned();
        }
        if let Some(initializer_span) = field.initializer_span {
            let initializer = find_node_by_span(&effective.unit.tree.root, initializer_span)
                .expect("semantic field initializer span must resolve in its declaration unit");
            return self.with_source_unit(effective.unit, |emitter| {
                let previous_object = emitter
                    .current_object
                    .replace(effective.owner.identity.clone());
                let value = emitter.expression_as(initializer, field.value_type.clone());
                emitter.current_object = previous_object;
                value
            });
        }
        if let Some(value) = canonical_field_default(self.package, &field.value_type) {
            return value;
        }
        match field.value_type {
            ValueType::PlatformStreamHandle
            | ValueType::PlatformResourceHandle
            | ValueType::FilesystemAuthority => "Default::default()".to_owned(),
            _ => unreachable!("semantic analysis requires a class field initializer"),
        }
    }
}
