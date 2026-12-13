use std::collections::{BTreeMap, BTreeSet};

use rustdoc_types::{Function, GenericBound, Generics, TraitBoundModifier, Type};
use terrane_ir_interop::binders::{self, TypeParameter};
use terrane_ir_interop::bounds;
use terrane_ir_interop::callback::{self, CallShape, CaptureMarker, DirectResult};
use terrane_ir_interop::futures::future_bound;

use super::{Converter, callback_bounds};
use crate::Type as InterfaceType;

pub(in crate::rust_types) struct DirectCallbacks<'a> {
    pub(in crate::rust_types) remaining: Generics,
    pub(in crate::rust_types) inputs: BTreeMap<&'a str, InterfaceType>,
}

impl Converter<'_> {
    /// An erased binder must belong to one argument, not relate multiple
    /// arguments or constrain the surrounding declaration's generic domain.
    pub(in crate::rust_types) fn direct_callbacks<'r>(
        &self,
        function: &'r Function,
        inputs: &[(String, Type)],
    ) -> Option<DirectCallbacks<'r>> {
        let scope = &function.generics;
        let mut removed = BTreeSet::new();
        let mut selected = BTreeMap::new();
        for parameter in binders::type_parameters(scope) {
            let Some((index, _)) = inputs
                .iter()
                .enumerate()
                .find(|(_, (_, ty))| matches!(ty, Type::Generic(name) if name == parameter.name))
            else {
                continue;
            };
            let mut call = callback_bounds(parameter, scope).filter_map(|bound| {
                let GenericBound::TraitBound {
                    trait_,
                    generic_params,
                    modifier: TraitBoundModifier::None,
                } = bound
                else {
                    return None;
                };
                Some((
                    bound,
                    CallShape::new(trait_, generic_params, self.call_trait(trait_)?)?,
                ))
            });
            let Some((call_bound, shape)) = call.next() else {
                continue;
            };
            if call.next().is_some()
                || !local_bounds(parameter, scope)
                || !callback_bounds(parameter, scope).all(|bound| {
                    // The shared native adapter owns a cloneable callable
                    // handle. That guarantee does not cover exclusive handles.
                    std::ptr::eq(bound, call_bound)
                        || self.standard_capture_bound(
                            bound,
                            shape.invocation == callback::Invocation::Shared,
                        )
                })
                || !removed.insert(parameter.name)
                || signature_uses_binder(function, inputs, parameter.name, Some(index))
            {
                return None;
            }
            let mut output = shape.output;
            let mut is_async = false;
            if let DirectResult::Binder(name) = shape.direct_result()
                && let Some(completion) = callback::future_completion(name, scope, |bound| {
                    future_bound(bound, &self.document.paths)
                })
                .ok()?
            {
                let binder =
                    binders::type_parameters(scope).find(|parameter| parameter.name == name)?;
                if !local_bounds(binder, scope)
                    || !callback_bounds(binder, scope).all(|bound| {
                        self.standard_capture_bound(bound, false)
                            || future_bound(bound, &self.document.paths).is_some()
                    })
                    || !removed.insert(name)
                    || signature_uses_binder(function, inputs, name, None)
                {
                    return None;
                }
                output = Some(completion);
                is_async = true;
            }
            selected.insert(parameter.name, (shape, output, is_async));
        }
        if selected.is_empty() {
            return None;
        }
        // Callback arguments may use retained binders (e.g. Fn(T) -> T),
        // but they cannot depend on another omitted native closure or future.
        if selected.values().any(|(shape, output, _)| {
            removed.iter().any(|name| {
                shape
                    .inputs
                    .iter()
                    .chain(output.iter().copied())
                    .any(|ty| binders::type_mentions_generic(ty, name))
            })
        }) || binders::type_parameters(scope)
            .filter(|parameter| !removed.contains(parameter.name))
            .any(|parameter| !callback_bounds(parameter, scope).all(independent_bound))
        {
            return None;
        }
        let remaining = remaining_generics(scope, &removed);
        let inputs = selected
            .into_iter()
            .map(|(binder, (shape, output, is_async))| {
                let ty = self
                    .project_callback_shape(shape, Some(scope), output, is_async)
                    .ok()?;
                Some((binder, ty))
            })
            .collect::<Option<_>>()?;
        Some(DirectCallbacks { remaining, inputs })
    }

    fn standard_capture_bound(&self, bound: &GenericBound, cloneable_environment: bool) -> bool {
        match bound {
            GenericBound::Outlives(lifetime) => callback::is_static(lifetime),
            GenericBound::TraitBound {
                trait_,
                generic_params,
                modifier,
            } => {
                generic_params.is_empty()
                    && (bounds::implicit_sized(trait_, self.native_summary(trait_))
                        || (*modifier == TraitBoundModifier::None
                            && match self.capture_marker(trait_) {
                                Some(CaptureMarker::Send | CaptureMarker::Sync) => true,
                                Some(CaptureMarker::Clone) => cloneable_environment,
                                None => false,
                            }))
            }
            GenericBound::Use(_) => false,
        }
    }
}

fn remaining_generics(scope: &Generics, removed: &BTreeSet<&str>) -> Generics {
    let mut remaining = scope.clone();
    remaining
        .params
        .retain(|parameter| !removed.contains(parameter.name.as_str()));
    remaining.where_predicates.retain(|predicate| {
        !binders::parameter_predicate(predicate).is_some_and(|(name, _, _)| removed.contains(name))
    });
    remaining
}

fn local_bounds(parameter: TypeParameter<'_>, scope: &Generics) -> bool {
    parameter.default.is_none()
        && binders::parameter_bounds(parameter.name, parameter.bounds, scope)
            .all(|(locals, _)| locals.is_empty())
}

fn signature_uses_binder(
    function: &Function,
    inputs: &[(String, Type)],
    name: &str,
    omit_input: Option<usize>,
) -> bool {
    inputs.iter().enumerate().any(|(index, (_, ty))| {
        Some(index) != omit_input && binders::type_mentions_generic(ty, name)
    }) || function
        .sig
        .output
        .as_ref()
        .is_some_and(|ty| binders::type_mentions_generic(ty, name))
}

fn independent_bound(bound: &GenericBound) -> bool {
    match bound {
        GenericBound::Outlives(_) => true,
        GenericBound::TraitBound {
            trait_,
            generic_params,
            ..
        } => {
            generic_params.is_empty()
                && super::super::path_args(trait_.args.as_deref())
                    .is_ok_and(<[rustdoc_types::GenericArg]>::is_empty)
        }
        GenericBound::Use(_) => false,
    }
}
