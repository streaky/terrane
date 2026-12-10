use rustdoc_types::{GenericBound, Generics, ItemKind, Path, Type};
use terrane_ir_interop::binders::{self, TypeParameter};
use terrane_ir_interop::callback::{self, CallShape, Capture, CaptureMarker, DirectResult};
use terrane_ir_interop::futures::future_bound;

use super::{Converter, native_type_label};

impl Converter<'_> {
    pub(super) fn capture_marker(&self, path: &Path) -> Option<CaptureMarker> {
        let summary = self.native_summary(path)?;
        if summary.kind != ItemKind::Trait {
            return None;
        }
        CaptureMarker::from_path(summary.path.iter().map(String::as_str))
    }

    fn capture<'a>(&self, bounds: impl IntoIterator<Item = &'a GenericBound>) -> Capture {
        callback::capture(bounds, |path| self.capture_marker(path))
    }

    pub(super) fn callback_bound_gap(
        &self,
        bounds: &[GenericBound],
        scope: Option<&Generics>,
    ) -> Option<String> {
        let (path, binders, invocation) =
            callback::first_bound(bounds, |path| self.call_trait(path))?;
        let reason = format!(
            "Rust `{}` callback bound has no lossless interface representation",
            invocation.trait_name()
        );
        let Some(shape) = CallShape::new(path, binders, invocation) else {
            return Some(reason);
        };
        let shape = self.describe_call(shape, scope, self.capture(bounds));
        Some(format!("{reason}: {shape}"))
    }

    fn describe_call(
        &self,
        shape: CallShape<'_>,
        scope: Option<&Generics>,
        capture: Capture,
    ) -> String {
        let mut signature = String::new();
        if !shape.binders.is_empty() {
            signature.push_str("for<");
            for (index, binder) in shape.binders.iter().enumerate() {
                if index != 0 {
                    signature.push_str(", ");
                }
                signature.push_str(&binder.name);
            }
            signature.push_str("> ");
        }
        signature.push_str(shape.invocation.trait_name());
        signature.push('(');
        for (index, input) in shape.inputs.iter().enumerate() {
            if index != 0 {
                signature.push_str(", ");
            }
            signature.push_str(&native_type_label(self.document, input));
        }
        signature.push_str(") -> ");
        self.write_result(&mut signature, shape.output);
        write_capture(&mut signature, capture);
        match (shape.direct_result(), scope) {
            (DirectResult::Scoped(_), _) => signature.push_str(" (invocation-scoped result)"),
            (DirectResult::Binder(name), Some(scope)) => {
                match callback::future_completion(name, scope, |bound| {
                    future_bound(bound, &self.document.paths)
                }) {
                    Ok(Some(output)) => {
                        signature.push_str(" where ");
                        signature.push_str(name);
                        signature.push_str(": Future<Output = ");
                        self.write_result(&mut signature, Some(output));
                        signature.push('>');
                        if let Some(parameter) =
                            binders::type_parameters(scope).find(|parameter| parameter.name == name)
                        {
                            write_capture(
                                &mut signature,
                                self.capture(callback_bounds(parameter, scope)),
                            );
                        }
                    }
                    Ok(None) => {}
                    Err(reason) => {
                        signature.push_str(": ");
                        signature.push_str(reason);
                    }
                }
            }
            _ => {}
        }
        signature
    }

    fn write_result(&self, signature: &mut String, output: Option<&Type>) {
        match output {
            None => signature.push_str("()"),
            Some(Type::Tuple(items)) if items.is_empty() => signature.push_str("()"),
            Some(ty) => signature.push_str(&native_type_label(self.document, ty)),
        }
    }
}

fn callback_bounds<'a>(
    parameter: TypeParameter<'a>,
    scope: &'a Generics,
) -> impl Iterator<Item = &'a GenericBound> {
    binders::parameter_bounds(parameter.name, parameter.bounds, scope)
        .flat_map(|(_, bounds)| bounds)
}

fn write_capture(description: &mut String, capture: Capture) {
    for (applies, marker) in [
        (capture.clone, " + Clone"),
        (capture.send, " + Send"),
        (capture.sync, " + Sync"),
        (capture.requires_static(), " + 'static"),
    ] {
        if applies {
            description.push_str(marker);
        }
    }
}
