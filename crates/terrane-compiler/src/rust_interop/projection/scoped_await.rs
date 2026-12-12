//! Native method lender evidence and the exact completion type for a call proof.
use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};

use rustdoc_types::{
    Function, GenericArg, GenericArgs, GenericParamDefKind, Id, Impl, Item, ItemEnum, ItemSummary,
    Path, Type,
};
use serde::{Deserialize, Serialize};
use terrane_interface_ir::native::requirements::{
    BorrowedFutureMethodCandidate, Converter, NativeType, Unsupported,
};
use terrane_ir_interop::binders::path_type_arguments;
use terrane_ir_interop::futures::ConcreteFuture;
use terrane_ir_interop::public_bindings::{bind_alias_application, expand_output_alias};

use super::future_probes::DocumentProofs;

/// A synchronous inherent call whose native Future borrows its receiver.
/// The documented candidate identifies the lender, not applicability at use.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ProjectedScopedAwait {
    pub(crate) method: BorrowedFutureMethodCandidate,
    pub(crate) exact_output: NativeType,
}

#[derive(Clone, Copy)]
pub(super) struct InherentMethod<'a> {
    pub(super) owner_path: &'a str,
    pub(super) name: &'a str,
    pub(super) implementation: &'a Impl,
}

impl InherentMethod<'_> {
    pub(super) fn evidence(
        self,
        function: &Function,
        future: &ConcreteFuture<'_>,
        index: &HashMap<Id, Item>,
        paths: &HashMap<Id, ItemSummary>,
        proofs: Option<&DocumentProofs<'_>>,
    ) -> Option<ProjectedScopedAwait> {
        let Type::ResolvedPath(owner) = &self.implementation.for_ else {
            return None;
        };
        let owner_generics = match &index.get(&owner.id)?.inner {
            ItemEnum::Struct(owner) => &owner.generics,
            ItemEnum::Enum(owner) => &owner.generics,
            _ => return None,
        };
        let method_path = self
            .owner_path
            .trim_start_matches("::")
            .split("::")
            .chain(std::iter::once(self.name))
            .map(str::to_owned)
            .collect::<Vec<_>>();
        let method = Converter::new(paths)
            .borrowed_future_method(
                &method_path,
                owner_generics,
                self.implementation,
                function,
                future.implementation(),
                future.output,
            )
            .ok()?;
        let public_path = |path: &Path| {
            let name = proofs?.name(path)?;
            Some(
                name.trim_start_matches("::")
                    .split("::")
                    .map(str::to_owned)
                    .collect(),
            )
        };
        let output = ExactOutput {
            public_path: &public_path,
            index,
            paths,
        };
        let bindings = future
            .type_bindings()
            .map(|(name, argument)| Ok((name.to_owned(), output.ty(argument, &BTreeMap::new())?)))
            .collect::<Result<BTreeMap<_, _>, Unsupported>>()
            .ok()?;
        let exact_output = output.ty(future.output, &bindings).ok()?;
        Some(ProjectedScopedAwait {
            method,
            exact_output,
        })
    }
}

struct ExactOutput<'a> {
    public_path: &'a dyn Fn(&Path) -> Option<Vec<String>>,
    index: &'a HashMap<Id, Item>,
    paths: &'a HashMap<Id, ItemSummary>,
}

impl ExactOutput<'_> {
    fn ty(
        &self,
        ty: &Type,
        bindings: &BTreeMap<String, NativeType>,
    ) -> Result<NativeType, Unsupported> {
        let (expanded, bindings) = expand_output_alias(
            ty,
            self.index,
            self.paths,
            Cow::Borrowed(bindings),
            |path, alias, bindings| {
                if alias.generics.params.iter().any(|parameter| {
                    !matches!(parameter.kind, GenericParamDefKind::Type { .. })
                }) || matches!(path.args.as_deref(), Some(GenericArgs::AngleBracketed { args, constraints })
                    if !constraints.is_empty() || args.iter().any(|argument| !matches!(argument, GenericArg::Type(_))))
                {
                    return Err("unsupported exact native output alias arguments".to_owned());
                }
                bind_alias_application(
                    &alias.generics.params,
                    path_type_arguments(path),
                    bindings,
                    |argument, bindings| {
                        self.ty(argument, bindings).map_err(|error| error.to_string())
                    },
                )
            },
        )
        .map_err(|_| Unsupported::new("unsupported exact native output alias"))?;
        let alias = |path: &Path| {
            matches!(
                self.index.get(&path.id).map(|item| &item.inner),
                Some(ItemEnum::TypeAlias(_))
            )
            .then(|| self.ty(&Type::ResolvedPath(path.clone()), &bindings))
        };
        let parameter = |name: &str| bindings.get(name).cloned().map(Ok);
        Converter::with_public_paths(self.paths, self.public_path)
            .with_type_paths(&alias)
            .with_native_parameters(&parameter)
            .type_(expanded)
    }
}
