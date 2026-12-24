mod functions;
mod objects;
mod projected_interfaces;
mod unions;

use crate::{
    lowering::helpers::{namespace_binding_name, rust_name, rust_type},
    semantics::ValueType,
    syntax::{SyntaxKind, SyntaxNode},
};

use super::Emitter;

fn contains_unsafe_call(node: &SyntaxNode) -> bool {
    node.kind == SyntaxKind::UnsafeRustBlock
        || crate::syntax::call_is_unsafe(node)
        || node.children.iter().any(contains_unsafe_call)
}

impl Emitter<'_> {
    pub(super) fn namespace_binding(
        &mut self,
        source_name: &str,
        scalar: crate::ScalarType,
        declaration_span: crate::Span,
        initializers: &[&SyntaxNode],
    ) {
        let ty = rust_type(scalar);
        let storage = namespace_binding_name(declaration_span.file, source_name);
        let local = format!("__terrane_{}_value", rust_name(source_name));
        self.namespace_initializer = Some((source_name.to_owned(), local.clone()));
        let values = initializers
            .iter()
            .map(|initializer| self.expression_as(initializer, ValueType::Scalar(scalar)))
            .collect::<Vec<_>>();
        self.namespace_initializer = None;
        if initializers.iter().any(|node| contains_unsafe_call(node)) {
            self.line("#[allow(unsafe_code)]");
        }
        if values.len() == 1 {
            self.line(&format!(
                "static {storage}: std::sync::LazyLock<{ty}> = std::sync::LazyLock::new(|| {});",
                values[0]
            ));
            return;
        }
        self.line(&format!(
            "static {storage}: std::sync::LazyLock<{ty}> = std::sync::LazyLock::new(|| {{"
        ));
        self.indent += 1;
        self.line(&format!("let mut {local} = {};", values[0]));
        for value in &values[1..] {
            self.line(&format!(
                "{local} = {};",
                Self::unwrapped_expression(value.clone())
            ));
        }
        self.line(&local);
        self.indent -= 1;
        self.line("});");
    }
}
