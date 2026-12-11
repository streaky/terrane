use super::{Converter, Native, path_args};
use crate::Type;
use rustdoc_types::{GenericArg, ItemEnum, Type as RustType};
use std::borrow::Cow;
use std::collections::BTreeMap;
use terrane_ir_interop::binders::positional_types;
use terrane_ir_interop::errors::interface_parts;
use terrane_ir_interop::public_bindings::{bind_alias_application, expand_output_alias};

impl Converter<'_> {
    /// A transparent return alias can expose an existing throws contract;
    /// this does not advertise a new public type or general alias support.
    pub(super) fn project_result_alias(
        &self,
        output: &RustType,
        scope: Option<&rustdoc_types::Generics>,
    ) -> Option<Result<(Option<Type>, Type), String>> {
        let RustType::ResolvedPath(path) = output else {
            return None;
        };
        if !matches!(
            self.document.index.get(&path.id)?.inner,
            ItemEnum::TypeAlias(_)
        ) {
            return None;
        }
        let (target, bindings) = expand_output_alias(
            output,
            &self.document.index,
            &self.document.paths,
            Cow::Owned(BTreeMap::new()),
            |path, alias, caller| {
                let args = path_args(path.args.as_deref())?;
                let params = &alias.generics.params;
                if !alias.generics.where_predicates.is_empty()
                    || terrane_ir_interop::public_bindings::alias_parameters(alias).any(
                        |parameter| {
                            parameter.is_none_or(|p| p.is_synthetic || !p.bounds.is_empty())
                        },
                    )
                    || args.len() > params.len()
                    || positional_types(args).any(|argument| argument.is_none())
                {
                    return Err("unsupported result alias application".to_owned());
                }
                bind_alias_application(params, positional_types(args).flatten(), caller, substitute)
            },
        )
        .ok()?;
        let RustType::ResolvedPath(path) = target else {
            return None;
        };
        if self.native(path) != Some(Native::Result) {
            return None;
        }
        Some((|| {
            let (success, error) = interface_parts(path_args(path.args.as_deref())?)?;
            let success = substitute(success, &bindings)?;
            let error = substitute(error, &bindings)?;
            let result = if super::is_unit(&success) {
                None
            } else {
                // The owned alias application has no lifetime slots. Do not
                // infer a lender from a reference spelled inside the alias.
                Some(self.convert_result(&success, scope, None)?)
            };
            let error = self.convert_error(&error, scope)?;
            Ok((result, error))
        })())
    }
}

fn substitute(ty: &RustType, bindings: &BTreeMap<String, RustType>) -> Result<RustType, String> {
    match ty {
        RustType::Generic(name) => Ok(bindings.get(name).unwrap_or(ty).clone()),
        RustType::Primitive(_) => Ok(ty.clone()),
        RustType::Tuple(items) if items.is_empty() => Ok(ty.clone()),
        RustType::ResolvedPath(path) => {
            let args = if let Some(args) = path.args.as_deref() {
                let args = path_args(Some(args))?;
                let args = positional_types(args)
                    .map(|argument| {
                        substitute(
                            argument.ok_or("non-type argument in result alias")?,
                            bindings,
                        )
                        .map(GenericArg::Type)
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                Some(Box::new(rustdoc_types::GenericArgs::AngleBracketed {
                    args,
                    constraints: Vec::new(),
                }))
            } else {
                None
            };
            Ok(RustType::ResolvedPath(rustdoc_types::Path {
                path: path.path.clone(),
                id: path.id,
                args,
            }))
        }
        _ => Err("result alias payload is not an owned Rust type application".to_owned()),
    }
}
