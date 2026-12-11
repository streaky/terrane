use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use rustdoc_types::{
    self as rust, Attribute, GenericArg, GenericArgs, GenericBound, Generics, Id, ItemEnum,
    ItemKind, Path, Visibility,
};
use terrane_ir_interop::associated;
use terrane_ir_interop::binders::{self, InterfaceParameter};
use terrane_ir_interop::bounds;
use terrane_ir_interop::callback::{self, Invocation, OwningCarrier};
use terrane_ir_interop::collections::{Collection, Payload, tuple_description};
use terrane_ir_interop::errors::{
    INTERFACE_RESULT_VALUE_GAP, interface_parts, is_interface_result,
};
use terrane_ir_interop::futures::Boundary;
use terrane_ir_interop::loans::{
    ErasedInputLoans, Loan, Reference, ReferenceTarget, contains_reference,
};
use terrane_ir_interop::public_bindings::{StaticInput, require_fixed_arity};
use terrane_ir_interop::receiver::{NativeReceiver, classify, split_self};
use terrane_ir_interop::scalar::Primitive;
use terrane_ir_interop::standard::{StandardOwner, TypeArguments};
use terrane_ir_interop::traits;

use crate::rust_surface::documents::Documents;
use crate::{Function, Generic, Param, Receiver, Type, valid_ident};

mod callbacks;
mod result_aliases;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Native {
    Option,
    Result,
    String,
}

pub(crate) const DEPENDENCY_ERROR: &str = "/core/errors/dependency-error";

/// Import candidates remain separate from native type identity until local
/// shadowing and surviving declarations are known.
#[derive(Default)]
pub(crate) struct ExternalImports(pub(crate) RefCell<BTreeMap<String, BTreeSet<String>>>);

pub(crate) struct Converter<'a> {
    document: &'a rust::Crate,
    names: &'a BTreeMap<Id, String>,
    documents: Option<&'a Documents<'a>>,
    imports: Option<&'a ExternalImports>,
    owner: Option<Id>,
    impl_generics: Option<&'a Generics>,
    generic_renames: Option<&'a BTreeMap<String, String>>,
}

impl<'a> Converter<'a> {
    pub(crate) fn new(document: &'a rust::Crate, names: &'a BTreeMap<Id, String>) -> Self {
        Self {
            document,
            names,
            documents: None,
            imports: None,
            owner: None,
            impl_generics: None,
            generic_renames: None,
        }
    }

    pub(crate) fn with_documents(
        &self,
        documents: &'a Documents<'a>,
        imports: &'a ExternalImports,
    ) -> Self {
        Self {
            documents: Some(documents),
            imports: Some(imports),
            ..*self
        }
    }

    /// Validate a dependency declaration without collecting imports for the facade.
    pub(crate) fn for_document<'b>(
        &'b self,
        document: &'b rust::Crate,
        names: &'b BTreeMap<Id, String>,
    ) -> Converter<'b> {
        Converter {
            documents: self.documents,
            ..Converter::new(document, names)
        }
    }

    pub(crate) fn external_item(&self, id: Id) -> Option<(&'a rust::Crate, &'a rust::Item)> {
        let (_, document, item) = self.documents?.resolve(self.document, id)?;
        Some((document, item))
    }

    fn external_name(&self, id: Id) -> Option<String> {
        let documents = self.documents?;
        let (slot, _, item) = documents.resolve(self.document, id)?;
        if !matches!(&item.inner, ItemEnum::Struct(_) | ItemEnum::Trait(_)) {
            return None;
        }
        documents.reference_path(slot, item)
    }

    fn projected_name(&self, id: Id) -> Option<Cow<'_, str>> {
        self.names
            .get(&id)
            .map(|name| Cow::Borrowed(name.as_str()))
            .or_else(|| self.external_name(id).map(Cow::Owned))
    }

    pub(crate) fn trait_reference(&self, id: Id) -> Result<String, String> {
        let is_trait = self
            .document
            .index
            .get(&id)
            .or_else(|| self.external_item(id).map(|(_, item)| item))
            .is_some_and(|item| matches!(&item.inner, ItemEnum::Trait(_)));
        if is_trait && let Some(name) = self.projected_name(id) {
            return Ok(name.into_owned());
        }
        let native = self
            .document
            .paths
            .get(&id)
            .map_or_else(|| format!("{id:?}"), |summary| summary.path.join("::"));
        Err(format!(
            "Rust trait `{native}` has no projected declaration"
        ))
    }

    pub(crate) fn imported_trait_reference(&self, path: &Path) -> Result<String, String> {
        let name = self.trait_reference(path.id)?;
        self.remember_import(path, &name);
        Ok(name)
    }

    fn remember_import(&self, path: &Path, name: &str) {
        let Some(imports) = self.imports else { return };
        if !name.starts_with('/') || self.names.contains_key(&path.id) {
            return;
        }
        let alias = path.path.rsplit("::").next().unwrap_or(&path.path);
        if valid_ident(alias) {
            imports
                .0
                .borrow_mut()
                .entry(name.to_owned())
                .or_default()
                .insert(alias.to_owned());
        }
    }

    pub(crate) fn with_owner(&self, owner: Id) -> Self {
        Self {
            owner: Some(owner),
            ..*self
        }
    }

    pub(crate) fn with_impl_generics(&self, generics: &'a Generics) -> Self {
        Self {
            impl_generics: Some(generics),
            ..*self
        }
    }

    pub(crate) fn with_generic_renames<'b>(
        &'b self,
        renames: &'b BTreeMap<String, String>,
    ) -> Converter<'b> {
        Converter {
            generic_renames: Some(renames),
            ..*self
        }
    }

    fn generic_rename(&self, name: &str) -> Option<&String> {
        self.generic_renames?.get(name)
    }

    pub(crate) fn function(
        &self,
        function: &rust::Function,
        in_owner: bool,
    ) -> Result<Function, String> {
        let header = &function.header;
        if header.is_unsafe {
            return Err("unsafe functions have no interface representation".to_owned());
        }
        if header.is_const {
            return Err("const functions have no interface representation".to_owned());
        }
        require_fixed_arity(&function.sig)?;

        let scope = Some(&function.generics);
        let inputs = function.sig.inputs.as_slice();
        let (self_type, inputs) = if in_owner {
            split_self(inputs)
        } else {
            (None, inputs)
        };
        if self_type.is_some()
            && bounds::receiver_predicates(&function.generics)
                .next()
                .is_some()
        {
            return Err("receiver Self predicate has no interface representation".to_owned());
        }
        let generics = self.project_generics(&function.generics, true)?;
        let mut loans = ErasedInputLoans::default();
        let receiver = match self_type {
            Some(ty) => match classify(ty, &self.document.paths) {
                Some(NativeReceiver::Consuming) => Receiver::Consuming,
                Some(NativeReceiver::Borrowed { lifetime, mutable }) => {
                    loans.record(Loan { lifetime, mutable }, true, scope)?;
                    if mutable {
                        Receiver::Mutable
                    } else {
                        Receiver::Shared
                    }
                }
                Some(NativeReceiver::Boxed) => {
                    return Err("boxed self receiver has no interface representation".to_owned());
                }
                None => return Err("unsupported typed Rust receiver".to_owned()),
            },
            None if in_owner => Receiver::Static,
            None => Receiver::Free,
        };

        let boundary = Boundary::classify(function, &self.document.index, &self.document.paths);
        if !boundary.declared_async
            && let Some(awaitable) = boundary.awaitable
        {
            return Err(awaitable.interface_gap().to_owned());
        }
        // Rustdoc already reports the settled output of a declared `async fn`.
        // Do not replace a native return value with a second await's output.
        boundary
            .validate_completion(function.sig.output.as_ref().is_some_and(contains_reference))?;

        let mut params = Vec::with_capacity(inputs.len());
        for (name, ty) in inputs {
            if name == "_" || !valid_ident(name) {
                return Err(format!(
                    "parameter `{name}` is not a representable binding name"
                ));
            }
            let reference = Reference::direct(ty);
            if let Some(reference) = reference.or_else(|| match ty {
                rust::Type::ResolvedPath(path) => Reference::direct(self.plain_alias_target(path)?),
                _ => None,
            }) {
                match StaticInput::classify(reference, |path| self.plain_alias_target(path)) {
                    StaticInput::Ordinary => {}
                    StaticInput::TextLiteral => {
                        return Err(format!(
                            "parameter `{name}` requires a static text literal, not an ordinary text loan"
                        ));
                    }
                    StaticInput::UnsupportedReference => {
                        return Err(format!(
                            "parameter `{name}` requires a static reference, not an ordinary loan"
                        ));
                    }
                }
            }
            let direct = reference.is_some();
            let ty = if pointer_integer(ty) {
                named("int")
            } else {
                self.convert(ty, scope, &mut Borrows::Input(&mut loans, direct))?
            };
            params.push(Param {
                name: name.clone(),
                ty,
            });
        }

        let output = function.sig.output.as_ref();
        let result_alias = output.and_then(|ty| self.project_result_alias(ty, scope));
        let (result, throws) = if let Some(alias) = result_alias {
            let (result, error) = alias?;
            (result, Some(error))
        } else if let Some(rust::Type::ResolvedPath(option)) = output
            && self.native(option) == Some(Native::Option)
            && let [GenericArg::Type(rust::Type::ResolvedPath(inner))] =
                path_args(option.args.as_deref())?
            && self.native(inner) == Some(Native::Result)
        {
            let (success, error) = interface_parts(path_args(inner.args.as_deref())?)?;
            if contains_reference(success) || contains_reference(error) {
                return Err("borrowed nested result cannot cross a projected boundary".into());
            }
            let value = self.convert_result(success, scope, None)?;
            if matches!(value, Type::Optional(_)) {
                return Err(
                    "nested Option distinguishes two absence states that Terrane cannot express"
                        .into(),
                );
            }
            (
                Some(Type::Optional(Box::new(value))),
                Some(self.convert_error(error, scope)?),
            )
        } else {
            let (output, throws) = if let Some(rust::Type::ResolvedPath(path)) = output
                && self.native(path) == Some(Native::Result)
            {
                let (success, error) = interface_parts(path_args(path.args.as_deref())?)?;
                (Some(success), Some(self.convert_error(error, scope)?))
            } else {
                (output, None)
            };
            let result = match output {
                None => None,
                Some(ty) if is_unit(ty) => None,
                Some(ty) => Some(self.convert_result(ty, scope, loans.lender())?),
            };
            (result, throws)
        };
        Ok(Function {
            receiver,
            generics,
            params,
            result,
            throws,
            is_async: boundary.declared_async,
            body: None,
        })
    }

    pub(crate) fn convert_error(
        &self,
        error: &rust::Type,
        scope: Option<&Generics>,
    ) -> Result<Type, String> {
        let converted = self.convert(error, scope, &mut Borrows::Forbidden);
        let rust::Type::ResolvedPath(path) = error else {
            return converted;
        };
        if let Ok(Type::Named(name) | Type::Apply(name, _)) = &converted {
            self.remember_import(path, name);
        } else if converted.is_err()
            && matches!(path_args(path.args.as_deref()), Ok([]))
            && let Some((document, item)) = self.external_item(path.id)
            && !std::ptr::eq(document, self.document)
            && self.projected_name(path.id).is_none()
            && has_display(document, item)
        {
            return Ok(named(DEPENDENCY_ERROR));
        }
        converted
    }

    fn convert_result<'r>(
        &self,
        ty: &'r rust::Type,
        scope: Option<&Generics>,
        lender: Option<Loan<'r>>,
    ) -> Result<Type, String> {
        if pointer_integer(ty) {
            return Ok(named("int"));
        }
        if let rust::Type::Primitive(name) = ty {
            return named_primitive(name, |primitive| {
                primitive
                    .result_only_spelling()
                    .or_else(|| primitive.exact_spelling())
            });
        }
        // Option's owned payload is converted at the same boundary.
        // Do not propagate scalar adaptation into loans or arbitrary applications.
        if let rust::Type::ResolvedPath(path) = ty
            && let Ok([GenericArg::Type(inner)]) = path_args(path.args.as_deref())
            && let Some(spelling) = result_only_scalar(inner)
            && self.native(path) == Some(Native::Option)
        {
            return Ok(Type::Optional(Box::new(named(spelling))));
        }
        self.convert(ty, scope, &mut Borrows::Output(lender))
    }

    pub(crate) fn generics(&self, generics: &Generics) -> Result<Vec<Generic>, String> {
        self.project_generics(generics, false)
    }

    fn project_generics(
        &self,
        generics: &Generics,
        callable: bool,
    ) -> Result<Vec<Generic>, String> {
        self.interface_parameters(generics, callable)
            .map(|parameters| {
                parameters
                    .into_iter()
                    .map(|InterfaceParameter { name, bounds }| Generic {
                        name: self.generic_rename(&name).cloned().unwrap_or(name),
                        bounds,
                    })
                    .collect()
            })
    }

    pub(crate) fn interface_parameters(
        &self,
        generics: &Generics,
        callable: bool,
    ) -> Result<Vec<InterfaceParameter<Type>>, String> {
        binders::interface_parameters(
            generics,
            callable,
            |bounds| self.project_bounds(bounds, Some(generics)),
            |bounds| self.callback_bound_gap(bounds, Some(generics)),
        )
    }

    fn project_bounds(
        &self,
        bounds: &[GenericBound],
        scope: Option<&Generics>,
    ) -> Result<Vec<Type>, String> {
        if let Some(reason) = self.callback_bound_gap(bounds, scope) {
            return Err(reason);
        }
        let mut projected = Vec::new();
        for bound in bounds {
            let trait_ = bounds::plain_interface_bound(bound)?;
            if bounds::implicit_sized(trait_, self.native_summary(trait_)) {
                continue;
            }
            let bound = self.resolved(trait_, scope, &mut Borrows::Forbidden)?;
            if let Type::Named(name) | Type::Apply(name, _) = &bound {
                self.remember_import(trait_, name);
            }
            if !projected.contains(&bound) {
                projected.push(bound);
            }
        }
        Ok(projected)
    }

    fn call_trait(&self, path: &Path) -> Option<Invocation> {
        let summary = self.native_summary(path)?;
        if summary.kind != ItemKind::Trait {
            return None;
        }
        Invocation::from_path(summary.path.iter().map(String::as_str))
    }

    fn plain_alias_target(&self, path: &Path) -> Option<&'a rust::Type> {
        let ItemEnum::TypeAlias(alias) = &self.document.index.get(&path.id)?.inner else {
            return None;
        };
        (alias.generics.params.is_empty()
            && alias.generics.where_predicates.is_empty()
            && path_args(path.args.as_deref()).ok()?.is_empty())
        .then_some(&alias.type_)
    }

    // Diagnose callback carriers behind transparent, non-generic aliases without
    // promising general type alias projection or emitting a weaker signature.
    fn owning_callback_gap<'r>(&'r self, mut path: &'r Path) -> Option<String> {
        let mut aliases = BTreeSet::new();
        let mut optional = false;
        loop {
            if let Some(alias) = self.plain_alias_target(path) {
                let rust::Type::ResolvedPath(target) = alias else {
                    return None;
                };
                if !aliases.insert(path.id) {
                    return None;
                }
                path = target;
                continue;
            }
            let summary = self.native_summary(path)?;
            let segments = || summary.path.iter().map(String::as_str);
            let [GenericArg::Type(pointee)] = path_args(path.args.as_deref()).ok()? else {
                return None;
            };
            if summary.kind == ItemKind::Enum
                && StandardOwner::from_path(segments()) == Some(StandardOwner::Option)
                && let rust::Type::ResolvedPath(inner) = pointee
            {
                optional = true;
                path = inner;
                continue;
            }
            if summary.kind != ItemKind::Struct {
                return None;
            }
            let carrier = OwningCarrier::from_path(segments())?;
            let mut pointee = pointee;
            while let rust::Type::ResolvedPath(alias) = pointee {
                if !aliases.insert(alias.id) {
                    return None;
                }
                pointee = self.plain_alias_target(alias)?;
            }
            let rust::Type::DynTrait(dynamic) = pointee else {
                return None;
            };
            let (call_trait, invocation) = dynamic
                .traits
                .iter()
                .find_map(|poly| Some((poly, self.call_trait(&poly.trait_)?)))?;
            if let Err(reason) = traits::require_owned_object_lifetime(dynamic) {
                return Some(format!("Rust trait object cannot be represented: {reason}"));
            }
            if !carrier.permits(invocation) {
                return Some(format!(
                    "Rust `Arc<dyn {}>` callback requires an exclusive owning carrier",
                    invocation.trait_name()
                ));
            }
            let capture = callback::object_capture(dynamic, &self.document.index, |path| {
                self.capture_marker(path)
            });
            let send = if capture.send { " + Send" } else { "" };
            let sync = if capture.sync { " + Sync" } else { "" };
            let optional = if optional { "optional " } else { "" };
            let shape = callback::CallShape::new(
                &call_trait.trait_,
                &call_trait.generic_params,
                invocation,
            );
            let loans =
                if shape.is_some_and(|shape| shape.borrowed_inputs(true).any(|borrow| borrow)) {
                    " with borrowed invocation inputs"
                } else {
                    ""
                };
            let mut reason = format!(
                "Rust {optional}`{}<dyn {}{send}{sync}>` callback carrier{loans} has no lossless interface representation",
                carrier.name(),
                invocation.trait_name()
            );
            if let Some(shape) = shape {
                reason.push_str(": ");
                reason.push_str(&self.describe_call(shape, None, callback::Capture::default()));
                if let Some(output) = shape.output
                    && let Some(rejection) = callback::owning_result_syntax_gap(output)
                {
                    reason.push_str("; ");
                    reason.push_str(rejection);
                }
            }
            return Some(reason);
        }
    }

    fn convert<'r>(
        &self,
        ty: &'r rust::Type,
        scope: Option<&Generics>,
        borrows: &mut Borrows<'_, 'r>,
    ) -> Result<Type, String> {
        match ty {
            rust::Type::Generic(name) => Ok(Type::Named(
                self.generic_rename(name).unwrap_or(name).clone(),
            )),
            rust::Type::Primitive(name) => named_primitive(name, Primitive::exact_spelling),
            rust::Type::ResolvedPath(_)
                if matches!(borrows, Borrows::Output(_))
                    && terrane_ir_interop::views::LifetimeOutput::classify(ty, &self.document.paths)
                        == terrane_ir_interop::views::LifetimeOutput::BorrowedOrOwned =>
            {
                Err("native Cow result can retain a loan in its borrowed arm; it has no lossless interface representation".to_owned())
            }
            rust::Type::ResolvedPath(path) => self.resolved(path, scope, borrows),
            rust::Type::BorrowedRef { .. } => {
                let reference = Reference::direct(ty).expect("direct reference");
                borrows.record(reference.loan, scope)?;
                let target = match reference.target_kind() {
                    ReferenceTarget::Text | ReferenceTarget::Other
                        if reference.is_shared_text_after_aliases(|path| self.plain_alias_target(path)) =>
                    {
                        named("string")
                    }
                    ReferenceTarget::Bytes if !reference.loan.mutable => {
                        return Err("borrowed Rust byte ranges cannot be represented".to_owned());
                    }
                    ReferenceTarget::Slice(element) if !reference.loan.mutable => {
                        return Err(format!(
                            "borrowed Rust slice view of `{}` cannot be represented",
                            native_type_label(self.document, element)
                        ));
                    }
                    _ => self.convert(reference.target, scope, borrows)?,
                };
                let target = Box::new(target);
                Ok(if reference.loan.mutable {
                    Type::MutRef(target)
                } else {
                    Type::Ref(target)
                })
            }
            rust::Type::QualifiedPath { .. } => {
                let reference = associated::Reference::of(ty).expect("associated reference");
                let associated::Reference {
                    name,
                    base,
                    trait_,
                    has_arguments,
                } = reference;
                if has_arguments {
                    return Err(format!(
                        "generic associated type `{name}` cannot be represented"
                    ));
                }
                let (rust::Type::Generic(base), Some(trait_)) = (base, trait_) else {
                    return Err(format!(
                        "associated type `{name}` lacks a representable trait-bound base"
                    ));
                };
                let owner_generics = self.owner_generics();
                if !associated::qualifier_can_be_omitted(
                    base,
                    trait_,
                    self.owner.zip(owner_generics),
                    [scope, self.impl_generics.or(owner_generics)]
                        .into_iter()
                        .flatten(),
                    |id| self.trait_has_associated(id, name),
                ) {
                    return Err(format!(
                        "cannot preserve the defining trait of `{base}::{name}`"
                    ));
                }
                Ok(Type::Associated(Box::new(named(base)), name.to_owned()))
            }
            rust::Type::DynTrait(dynamic) => Err(self.trait_object_gap(dynamic, None)),
            rust::Type::FunctionPointer(_) => {
                Err("Rust function pointers cannot be represented".to_owned())
            }
            rust::Type::Tuple(items) => Err(format!(
                "{} cannot be represented",
                tuple_description(items.len())
            )),
            rust::Type::Slice(_) => Err("Rust slices cannot be represented".to_owned()),
            rust::Type::Array { .. } => Err("Rust fixed arrays cannot be represented".to_owned()),
            rust::Type::Pat { .. } => Err("Rust pattern types cannot be represented".to_owned()),
            rust::Type::ImplTrait(bounds) => Err(self
                .callback_bound_gap(bounds, scope)
                .unwrap_or_else(|| "opaque Rust impl Trait cannot be represented".to_owned())),
            rust::Type::Infer => Err("inferred Rust type cannot be represented".to_owned()),
            rust::Type::RawPointer { .. } => {
                Err("Rust raw pointers cannot be represented".to_owned())
            }
        }
    }

    fn trait_object_gap(&self, dynamic: &rust::DynTrait, carrier: Option<OwningCarrier>) -> String {
        let object = match traits::object(dynamic, &self.document.index, &self.document.paths) {
            Ok(object) => object,
            Err(reason) => return format!("Rust trait object cannot be represented: {reason}"),
        };
        let principal = self.document.paths.get(&object.principal.id).map_or_else(
            || object.principal.path.clone(),
            |summary| summary.path.join("::"),
        );
        let mut shape = carrier.map_or_else(String::new, |carrier| format!("{}<", carrier.name()));
        shape.push_str("dyn ");
        shape.push_str(&principal);
        let arguments = binders::path_type_arguments(object.principal)
            .map(|ty| native_type_label(self.document, ty))
            .chain(
                associated::constraints(object.principal.args.as_deref())
                    .iter()
                    .filter(|constraint| constraint.args.is_none())
                    .filter_map(|constraint| {
                        native_constraint_label(self.document, constraint).ok()
                    }),
            )
            .collect::<Vec<_>>();
        if !arguments.is_empty() {
            shape.push('<');
            shape.push_str(&arguments.join(", "));
            shape.push('>');
        }
        for auto in &object.auto_traits {
            shape.push_str(" + ");
            shape.push_str(auto.rsplit("::").next().unwrap_or(auto));
        }
        if carrier.is_some() {
            shape.push('>');
        }
        format!("Rust trait object `{shape}` has no lossless interface representation")
    }

    fn borrowed_sum_gap(&self, sum: &rust::Type) -> Option<String> {
        use terrane_ir_interop::variants::{
            borrowed_selector_names, borrowed_slice_variants, slice_selector_element,
        };
        let mut variants = borrowed_slice_variants(sum, &self.document.index)?.peekable();
        variants.peek()?;
        let names = borrowed_selector_names(
            variants
                .filter(|variant| {
                    slice_selector_element(
                        variant.element,
                        &self.document.index,
                        &self.document.paths,
                    )
                })
                .map(|variant| variant.name),
        );
        let mut reason =
            "optional borrowed Rust enum has no lossless interface representation".to_owned();
        if !names.is_empty() {
            reason.push_str("; native selector candidates: ");
            reason.push_str(&names.join(", "));
        }
        Some(reason)
    }

    fn resolved<'r>(
        &self,
        path: &'r Path,
        scope: Option<&Generics>,
        borrows: &mut Borrows<'_, 'r>,
    ) -> Result<Type, String> {
        if let [constraint, ..] = associated::constraints(path.args.as_deref())
            && constraint.args.is_none()
            && associated::equality_type(constraint).is_some()
            && let Ok(equality) = native_constraint_label(self.document, constraint)
        {
            return Err(format!(
                "associated type equality `{equality}` cannot be represented"
            ));
        }
        let args = path_args(path.args.as_deref())?;
        if let Some(reason) = self.owning_callback_gap(path) {
            return Err(reason);
        }
        if let [GenericArg::Type(rust::Type::DynTrait(dynamic))] = args
            && let Some(summary) = self.native_summary(path)
            && summary.kind == ItemKind::Struct
            && let Some(carrier) = OwningCarrier::from_path(summary.path.iter().map(String::as_str))
        {
            return Err(self.trait_object_gap(dynamic, Some(carrier)));
        }
        if let Some(reason) = crate::rust_surface::protocols::native_type_gap(self.document, path) {
            return Err(reason);
        }
        if let Some(collection) = self.native_collection(path) {
            return self.convert_collection(collection, path, args, scope, borrows);
        }
        if let Some((collection, target)) = self.plain_collection_alias(path) {
            // A non-generic alias supplies its own native types, not loans in
            // the enclosing signature. Only its owned surface can be expanded.
            let args = path_args(target.args.as_deref())?;
            return self.convert_collection(
                collection,
                target,
                args,
                scope,
                &mut Borrows::Forbidden,
            );
        }
        match self.native(path) {
            Some(Native::String) if args.is_empty() => return Ok(named("string")),
            Some(Native::Option) => {
                let element = TypeArguments::Exact(args).optional_value().ok_or_else(|| {
                    format!("`{}` requires exactly one Rust type argument", path.path)
                })?;
                if let Some(reason) = self.borrowed_sum_gap(element) {
                    return Err(reason);
                }
                let element = self.convert(element, scope, borrows)?;
                if matches!(element, Type::Optional(_)) {
                    return Err("nested Option distinguishes two absence states that Terrane cannot express".to_owned());
                }
                return Ok(Type::Optional(Box::new(element)));
            }
            Some(Native::Result) => {
                return Err(INTERFACE_RESULT_VALUE_GAP.to_owned());
            }
            _ => {}
        }

        let name = self.projected_name(path.id).ok_or_else(|| {
            let mut reason = format!("Rust type `{}` has no projected declaration", path.path);
            if let Some(owner) = self.native_summary(path) {
                use std::fmt::Write as _;
                let canonical = owner.path.join("::");
                let canonical =
                    terrane_ir_interop::standard::network_owner(&canonical).unwrap_or(&canonical);
                write!(reason, " (defining owner `{canonical}`)").expect("writing cannot fail");
            }
            reason
        })?;
        if args.is_empty() {
            return Ok(Type::Named(name.into_owned()));
        }
        let mut arguments = Vec::with_capacity(args.len());
        for arg in binders::positional_types(args) {
            let Some(ty) = arg else {
                return Err(format!(
                    "lifetime, const, or inferred arguments of `{}` cannot be represented",
                    path.path
                ));
            };
            arguments.push(self.convert(ty, scope, borrows)?);
        }
        Ok(Type::Apply(name.into_owned(), arguments))
    }

    fn convert_collection<'r>(
        &self,
        collection: Collection,
        path: &'r Path,
        args: &'r [GenericArg],
        scope: Option<&Generics>,
        borrows: &mut Borrows<'_, 'r>,
    ) -> Result<Type, String> {
        let payload = collection
            .interface_payload(args)
            .ok_or_else(|| match collection {
                Collection::Vec => {
                    format!("`{}` requires exactly one Rust type argument", path.path)
                }
                Collection::Map(_) => format!(
                    "{} requires exactly two Rust type arguments",
                    collection.description()
                ),
                Collection::Set(_) => format!(
                    "{} requires exactly one Rust type argument",
                    collection.description()
                ),
            })?;
        let Payload::List(element) = payload else {
            return Err(format!(
                "{} cannot be represented",
                self.collection_payload_description(collection, payload)
            ));
        };
        let primitive = match element {
            rust::Type::Primitive(name) => Some(name.as_str()),
            _ => None,
        };
        if terrane_ir_interop::VectorSurface::from_primitive(primitive)
            == terrane_ir_interop::VectorSurface::Bytes
        {
            return Ok(named("bytes"));
        }
        Ok(Type::List(Box::new(self.convert(element, scope, borrows)?)))
    }

    fn plain_collection_alias(&self, path: &Path) -> Option<(Collection, &'a Path)> {
        let mut target = self.plain_alias_target(path)?;
        let mut aliases = BTreeSet::new();
        while let rust::Type::ResolvedPath(path) = target {
            if let Some(collection) = self.native_collection(path) {
                return Some((collection, path));
            }
            if !aliases.insert(path.id) {
                return None;
            }
            target = self.plain_alias_target(path)?;
        }
        None
    }

    fn native_collection(&self, path: &Path) -> Option<Collection> {
        let summary = self.native_summary(path)?;
        if summary.kind != ItemKind::Struct {
            return None;
        }
        Collection::from_path(summary.path.iter().map(String::as_str))
    }

    pub(crate) fn collection_shape(&self, ty: &rust::Type) -> Option<String> {
        match ty {
            rust::Type::Tuple(items) if !items.is_empty() => Some(tuple_description(items.len())),
            rust::Type::ResolvedPath(path) => {
                let (collection, path) = if let Some(collection) = self.native_collection(path) {
                    (collection, path)
                } else if self.native(path) == Some(Native::Option) {
                    let inner = TypeArguments::Exact(path_args(path.args.as_deref()).ok()?)
                        .optional_value()?;
                    return Some(format!("optional {}", self.collection_shape(inner)?));
                } else {
                    self.plain_collection_alias(path)?
                };
                let args = path_args(path.args.as_deref()).ok()?;
                let payload = collection.interface_payload(args)?;
                Some(self.collection_payload_description(collection, payload))
            }
            _ => None,
        }
    }

    fn collection_payload_description(
        &self,
        collection: Collection,
        payload: Payload<'_>,
    ) -> String {
        let component = |ty: &rust::Type| {
            self.collection_shape(ty)
                .unwrap_or_else(|| native_type_label(self.document, ty))
        };
        match payload {
            Payload::List(item) | Payload::Set(item, _) => {
                format!("{} of {}", collection.description(), component(item))
            }
            Payload::Map(key, value, _) => format!(
                "{} from {} to {}",
                collection.description(),
                component(key),
                component(value)
            ),
        }
    }

    fn native_summary(&self, path: &Path) -> Option<&'a rust::ItemSummary> {
        let summary = self.document.paths.get(&path.id)?;
        if self
            .document
            .index
            .get(&self.document.root)
            .is_some_and(|root| root.crate_id == summary.crate_id)
        {
            return None;
        }
        Some(summary)
    }

    fn native(&self, path: &Path) -> Option<Native> {
        let summary = self.native_summary(path)?;
        if is_interface_result(summary) {
            return Some(Native::Result);
        }
        match (
            StandardOwner::from_path(summary.path.iter().map(String::as_str)),
            summary.kind,
        ) {
            (Some(StandardOwner::Option), ItemKind::Enum) => Some(Native::Option),
            (Some(StandardOwner::String), ItemKind::Struct) => Some(Native::String),
            _ => None,
        }
    }

    fn owner_generics(&self) -> Option<&Generics> {
        match &self.document.index.get(&self.owner?)?.inner {
            ItemEnum::Struct(owner) => Some(&owner.generics),
            ItemEnum::Trait(owner) => Some(&owner.generics),
            _ => None,
        }
    }

    fn trait_has_associated(&self, id: Id, name: &str) -> bool {
        let Some((document, item)) = self
            .document
            .index
            .get(&id)
            .map(|item| (self.document, item))
            .or_else(|| self.external_item(id))
        else {
            return false;
        };
        let ItemEnum::Trait(trait_) = &item.inner else {
            return false;
        };
        trait_.items.iter().any(|id| {
            document.index.get(id).is_some_and(|item| {
                item.name.as_deref() == Some(name)
                    && valid_ident(name)
                    && matches!(item.visibility, Visibility::Public | Visibility::Default)
                    && !item.attrs.iter().any(
                        |attr| matches!(attr, Attribute::Other(text) if text == "#[doc(hidden)]"),
                    )
                    && matches!(associated::slot(&item.inner), Some(Ok([])))
            })
        })
    }
}

fn has_display(document: &rust::Crate, item: &rust::Item) -> bool {
    let ItemEnum::Struct(structure) = &item.inner else {
        return false;
    };
    structure.generics.params.is_empty()
        && structure.impls.iter().any(|id| {
            let Some(ItemEnum::Impl(implementation)) = document.index.get(id).map(|i| &i.inner)
            else {
                return false;
            };
            traits::is_explicit_impl(implementation)
                && implementation.blanket_impl.is_none()
                && implementation
                    .trait_
                    .as_ref()
                    .and_then(|trait_| document.paths.get(&trait_.id))
                    .is_some_and(|summary| {
                        matches!(summary.path.as_slice(), [root, module, name]
                            if matches!(root.as_str(), "core" | "std")
                                && module == "fmt" && name == "Display")
                    })
        })
}

fn native_constraint_label(
    document: &rust::Crate,
    constraint: &rust::AssocItemConstraint,
) -> Result<String, String> {
    associated::render_constraint(
        constraint,
        "",
        |ty| Ok(native_type_label(document, ty)),
        |bound| {
            terrane_ir_interop::bounds::render_native_bound(bound, &[], &[], |path| {
                Ok(native_path_label(document, path))
            })
        },
    )
}

pub(crate) fn native_path_label(document: &rust::Crate, path: &Path) -> String {
    let name = document
        .paths
        .get(&path.id)
        .and_then(|summary| summary.path.last())
        .unwrap_or(&path.path);
    let Ok(args) = path_args(path.args.as_deref()) else {
        return name.clone();
    };
    if args.is_empty() {
        return name.clone();
    }
    let args = args
        .iter()
        .map(|arg| match arg {
            GenericArg::Type(ty) => native_type_label(document, ty),
            GenericArg::Lifetime(lifetime) => lifetime.clone(),
            _ => "_".to_owned(),
        })
        .collect::<Vec<_>>()
        .join(", ");
    format!("{name}<{args}>")
}

// Diagnostic spelling only: this never admits a Rust type into the interface.
pub(crate) fn native_type_label(document: &rust::Crate, ty: &rust::Type) -> String {
    if let Some(reference) = associated::Reference::of(ty) {
        let base = native_type_label(document, reference.base);
        let trait_path = reference
            .trait_
            .map(|path| native_path_label(document, path));
        return reference.render(&base, trait_path.as_deref());
    }
    match ty {
        rust::Type::Generic(name) | rust::Type::Primitive(name) => name.clone(),
        rust::Type::ResolvedPath(path) => native_path_label(document, path),
        rust::Type::BorrowedRef {
            lifetime,
            is_mutable,
            type_,
        } => {
            let lifetime = lifetime.as_deref().unwrap_or("");
            let separator = if lifetime.is_empty() { "" } else { " " };
            let mutability = if *is_mutable { "mut " } else { "" };
            let inner = native_type_label(document, type_);
            format!("&{lifetime}{separator}{mutability}{inner}")
        }
        _ => "<unsupported Rust type>".to_owned(),
    }
}

fn named(name: &str) -> Type {
    Type::Named(name.to_owned())
}

fn is_unit(ty: &rust::Type) -> bool {
    matches!(ty, rust::Type::Tuple(items) if items.is_empty())
        || matches!(ty, rust::Type::Primitive(name) if name == "unit" || name == "()")
}

// Adaptive only at the by-value call boundary, never an exact type argument or loan.
fn pointer_integer(ty: &rust::Type) -> bool {
    matches!(ty, rust::Type::Primitive(name) if Primitive::classify(name) == Some(Primitive::PointerInteger))
}

fn named_primitive(
    name: &str,
    spelling: impl FnOnce(Primitive) -> Option<&'static str>,
) -> Result<Type, String> {
    let primitive = Primitive::classify(name);
    primitive.and_then(spelling).map(named).ok_or_else(|| {
        let provenance = if primitive == Some(Primitive::PointerInteger) {
            "; native width depends on the target pointer size"
        } else {
            ""
        };
        format!("Rust primitive `{name}` has no faithful Terrane type{provenance}")
    })
}

fn result_only_scalar(ty: &rust::Type) -> Option<&'static str> {
    let rust::Type::Primitive(name) = ty else {
        return None;
    };
    Primitive::classify(name)?.result_only_spelling()
}

fn path_args(args: Option<&GenericArgs>) -> Result<&[GenericArg], String> {
    match args {
        None => Ok(&[]),
        Some(GenericArgs::AngleBracketed { args, constraints }) if constraints.is_empty() => {
            Ok(args)
        }
        Some(GenericArgs::AngleBracketed { .. }) => {
            Err("associated generic equality or bound cannot be represented".to_owned())
        }
        _ => Err("Rust callable or return-type generic notation cannot be represented".to_owned()),
    }
}

enum Borrows<'s, 'a> {
    Forbidden,
    Input(&'s mut ErasedInputLoans<'a>, bool),
    Output(Option<Loan<'a>>),
}

impl<'a> Borrows<'_, 'a> {
    fn record(&mut self, loan: Loan<'a>, scope: Option<&Generics>) -> Result<(), String> {
        match self {
            Self::Forbidden => Err(
                "borrow outside a callable input or success result cannot be represented"
                    .to_owned(),
            ),
            Self::Input(loans, direct) => loans.record(loan, *direct, scope),
            Self::Output(_) if loan.is_static() => Err(
                "static borrowed Rust results cannot be represented as input or receiver loans"
                    .to_owned(),
            ),
            Self::Output(Some(lender)) if lender.lends(loan) => Ok(()),
            Self::Output(_) => Err(
                "borrowed Rust result needs one unambiguous, matching input or receiver lender"
                    .to_owned(),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust::{Abi, GenericParamDefKind, TraitBoundModifier};

    fn document() -> rust::Crate {
        rust::Crate {
            root: Id(0),
            crate_version: None,
            includes_private: false,
            index: Default::default(),
            paths: Default::default(),
            external_crates: Default::default(),
            target: rust::Target {
                triple: "test".into(),
                target_features: Vec::new(),
            },
            format_version: rust::FORMAT_VERSION,
        }
    }

    fn callable(inputs: Vec<(String, rust::Type)>, output: rust::Type) -> rust::Function {
        rust::Function {
            sig: rust::FunctionSignature {
                inputs,
                output: Some(output),
                is_c_variadic: false,
            },
            generics: Generics {
                params: Vec::new(),
                where_predicates: Vec::new(),
            },
            header: rust::FunctionHeader {
                is_const: false,
                is_unsafe: false,
                is_async: false,
                abi: Abi::Rust,
            },
            has_body: true,
            default_unstable: None,
        }
    }

    #[test]
    fn fixed_c_abi_does_not_admit_a_variadic_tail() {
        let doc = document();
        let names = BTreeMap::new();
        let converter = Converter::new(&doc, &names);
        let i32_type = rust::Type::Primitive("i32".into());
        let mut native = callable(vec![("value".into(), i32_type.clone())], i32_type);
        native.header.abi = Abi::C { unwind: false };
        let fixed = converter.function(&native, false).unwrap();
        assert_eq!(fixed.params[0].ty, Type::Named("int32".into()));
        assert_eq!(fixed.result, Some(Type::Named("int32".into())));

        native.sig.is_c_variadic = true;
        assert!(
            converter
                .function(&native, false)
                .unwrap_err()
                .contains("variadic")
        );
    }

    fn path(id: Id, name: &str, arguments: Vec<rust::Type>) -> rust::Type {
        rust::Type::ResolvedPath(Path {
            id,
            path: name.to_owned(),
            args: Some(Box::new(GenericArgs::AngleBracketed {
                args: arguments.into_iter().map(GenericArg::Type).collect(),
                constraints: Vec::new(),
            })),
        })
    }

    fn summary(path: [&str; 3], kind: ItemKind) -> rust::ItemSummary {
        rust::ItemSummary {
            crate_id: 1,
            path: path.map(str::to_owned).to_vec(),
            kind,
        }
    }

    #[test]
    fn a_user_trait_named_fn_remains_an_ordinary_bound() {
        let mut doc = document();
        doc.paths.insert(
            Id(1),
            summary(["sample", "operations", "Fn"], ItemKind::Trait),
        );
        let names = BTreeMap::from([(Id(1), "/sample/Fn".to_owned())]);
        let converter = Converter::new(&doc, &names);
        let mut function = callable(
            vec![("value".to_owned(), rust::Type::Generic("F".to_owned()))],
            rust::Type::Primitive("bool".to_owned()),
        );
        function.generics.params.push(rust::GenericParamDef {
            name: "F".to_owned(),
            kind: GenericParamDefKind::Type {
                bounds: vec![GenericBound::TraitBound {
                    trait_: Path {
                        path: "Fn".to_owned(),
                        id: Id(1),
                        args: None,
                    },
                    generic_params: Vec::new(),
                    modifier: TraitBoundModifier::None,
                }],
                default: None,
                is_synthetic: false,
            },
        });
        let projected = converter.function(&function, false).unwrap();
        assert_eq!(projected.generics[0].bounds, vec![named("/sample/Fn")]);
    }

    #[test]
    fn rustdoc_identity_separates_aliased_native_and_user_result() {
        let mut doc = document();
        doc.paths
            .insert(Id(1), summary(["core", "result", "Result"], ItemKind::Enum));
        doc.paths.insert(
            Id(2),
            summary(["sample", "result", "Result"], ItemKind::Enum),
        );
        doc.paths
            .insert(Id(3), summary(["alloc", "vec", "Vec"], ItemKind::Struct));
        let names = BTreeMap::from([(Id(2), "/sample/Result".to_owned())]);
        let converter = Converter::new(&doc, &names);
        let ok = path(
            Id(3),
            "Items",
            vec![rust::Type::Primitive("i64".to_owned())],
        );
        let args = vec![ok, rust::Type::Primitive("u32".to_owned())];

        let native = callable(Vec::new(), path(Id(1), "Outcome", args.clone()));
        let projected = converter.function(&native, false).unwrap();
        let list = Type::List(Box::new(named("int64")));
        assert_eq!(projected.result, Some(list.clone()));
        assert_eq!(projected.throws, Some(named("uint32")));

        let local = callable(Vec::new(), path(Id(2), "Result", args));
        let projected = converter.function(&local, false).unwrap();
        assert_eq!(
            projected.result,
            Some(Type::Apply(
                "/sample/Result".to_owned(),
                vec![list, named("uint32")]
            ))
        );
        assert_eq!(projected.throws, None);
    }

    #[test]
    fn nested_option_cannot_lose_a_distinct_absence_state() {
        let mut doc = document();
        doc.paths
            .insert(Id(1), summary(["core", "option", "Option"], ItemKind::Enum));
        let names = BTreeMap::new();
        let converter = Converter::new(&doc, &names);
        let inner = path(
            Id(1),
            "Option",
            vec![rust::Type::Primitive("bool".to_owned())],
        );
        let signature = callable(Vec::new(), path(Id(1), "Maybe", vec![inner]));
        assert!(
            converter
                .function(&signature, false)
                .unwrap_err()
                .contains("absence states")
        );
    }

    #[test]
    fn optional_success_and_option_of_result_are_distinct() {
        let mut doc = document();
        doc.paths
            .insert(Id(1), summary(["std", "option", "Option"], ItemKind::Enum));
        doc.paths
            .insert(Id(2), summary(["std", "result", "Result"], ItemKind::Enum));
        doc.paths.insert(
            Id(3),
            summary(["std", "string", "String"], ItemKind::Struct),
        );
        let names = BTreeMap::new();
        let converter = Converter::new(&doc, &names);
        let optional = |value| path(Id(1), "Maybe", vec![value]);
        let result = |value| {
            path(
                Id(2),
                "Outcome",
                vec![value, rust::Type::Primitive("u32".to_owned())],
            )
        };
        let text = path(Id(3), "OwnedText", Vec::new());
        let direct = callable(Vec::new(), result(optional(text.clone())));
        let projected = converter.function(&direct, false).unwrap();
        assert_eq!(
            projected.result,
            Some(Type::Optional(Box::new(named("string"))))
        );
        assert_eq!(projected.throws, Some(named("uint32")));

        let nested = callable(Vec::new(), optional(result(text.clone())));
        let nested = converter.function(&nested, false).unwrap();
        assert_eq!(nested.result, projected.result);
        assert_eq!(nested.throws, projected.throws);

        let borrowed = optional(result(borrow("'a", false, text.clone())));
        let two_absences = optional(result(optional(text.clone())));
        for (output, reason) in [
            (borrowed, "borrowed nested result"),
            (two_absences, "two absence states"),
        ] {
            let function = callable(Vec::new(), output);
            assert!(
                converter
                    .function(&function, false)
                    .unwrap_err()
                    .contains(reason)
            );
        }
        for nested in [
            optional(optional(result(text.clone()))),
            result(result(text)),
        ] {
            let nested = callable(Vec::new(), nested);
            assert!(
                converter
                    .function(&nested, false)
                    .unwrap_err()
                    .contains(INTERFACE_RESULT_VALUE_GAP)
            );
        }
    }

    #[test]
    fn pointer_width_adaptation_does_not_retype_storage() {
        let mut doc = document();
        doc.paths
            .insert(Id(1), summary(["alloc", "vec", "Vec"], ItemKind::Struct));
        let names = BTreeMap::new();
        let converter = Converter::new(&doc, &names);
        for scalar in ["usize", "isize"] {
            let width = rust::Type::Primitive(scalar.into());
            let signature = |input| callable(vec![("value".into(), input)], width.clone());
            let adapted = converter
                .function(&signature(width.clone()), false)
                .unwrap();
            assert_eq!(adapted.params[0].ty, named("int"));
            assert_eq!(adapted.result, Some(named("int")));
            for storage in [
                borrow("'_", true, width.clone()),
                path(Id(1), "Vec", vec![width.clone()]),
            ] {
                assert!(
                    converter
                        .function(&signature(storage), false)
                        .unwrap_err()
                        .contains("native width")
                );
            }
        }
    }

    #[test]
    fn char_adaptation_is_limited_to_owned_success_values() {
        let mut doc = document();
        doc.paths
            .insert(Id(1), summary(["core", "option", "Option"], ItemKind::Enum));
        doc.paths
            .insert(Id(2), summary(["core", "result", "Result"], ItemKind::Enum));
        doc.paths.insert(
            Id(3),
            summary(["sample", "option", "Option"], ItemKind::Struct),
        );
        let names = BTreeMap::from([(Id(3), "/sample/Option".to_owned())]);
        let converter = Converter::new(&doc, &names);
        let char_ = rust::Type::Primitive("char".to_owned());
        let optional = path(Id(1), "Maybe", vec![char_.clone()]);
        let bool_ = rust::Type::Primitive("bool".to_owned());
        let result = path(Id(2), "Outcome", vec![optional.clone(), bool_.clone()]);
        for (output, expected) in [
            (char_.clone(), named("string")),
            (optional.clone(), Type::Optional(Box::new(named("string")))),
            (result, Type::Optional(Box::new(named("string")))),
        ] {
            let projected = converter
                .function(&callable(Vec::new(), output), false)
                .unwrap();
            assert_eq!(projected.result, Some(expected));
        }

        for input in [char_.clone(), optional] {
            let signature = callable(vec![("value".to_owned(), input)], char_.clone());
            assert!(
                converter
                    .function(&signature, false)
                    .unwrap_err()
                    .contains("primitive `char`")
            );
        }

        let lender = vec![("value".to_owned(), borrow("'_", true, bool_.clone()))];
        for output in [
            path(Id(2), "Outcome", vec![bool_, char_.clone()]),
            path(Id(3), "Option", vec![char_.clone()]),
            borrow("'_", false, char_.clone()),
            borrow("'_", true, char_),
        ] {
            let signature = callable(lender.clone(), output);
            assert!(
                converter
                    .function(&signature, false)
                    .unwrap_err()
                    .contains("primitive `char`")
            );
        }
    }

    fn borrow(lifetime: &str, is_mutable: bool, pointee: rust::Type) -> rust::Type {
        rust::Type::BorrowedRef {
            lifetime: Some(lifetime.to_owned()),
            is_mutable,
            type_: Box::new(pointee),
        }
    }

    #[test]
    fn only_a_unique_matching_loan_can_escape_the_signature() {
        let doc = document();
        let names = BTreeMap::new();
        let converter = Converter::new(&doc, &names);
        let scalar = rust::Type::Primitive("u8".to_owned());
        let output = borrow("'a", true, scalar.clone());
        let inputs = vec![("lender".to_owned(), output.clone())];
        let mut signature = callable(inputs, output);
        signature.generics.params.push(rust::GenericParamDef {
            name: "'a".to_owned(),
            kind: GenericParamDefKind::Lifetime {
                outlives: Vec::new(),
            },
        });
        let projected = converter.function(&signature, false).unwrap();
        assert_eq!(
            projected.result,
            Some(Type::MutRef(Box::new(named("uint8"))))
        );

        signature
            .sig
            .inputs
            .push(("other".to_owned(), borrow("'_", false, scalar.clone())));
        assert!(
            converter
                .function(&signature, false)
                .unwrap_err()
                .contains("lender")
        );

        signature.sig.inputs.pop();
        signature.sig.inputs[0].1 = borrow("'a", false, scalar.clone());
        assert!(
            converter
                .function(&signature, false)
                .unwrap_err()
                .contains("matching input or receiver lender")
        );

        signature.sig.output = Some(borrow("'static", false, scalar));
        assert!(
            converter
                .function(&signature, false)
                .unwrap_err()
                .contains("static borrowed Rust results")
        );
    }

    #[test]
    fn self_placeholder_lifetime_is_elided_without_losing_mutability() {
        let doc = document();
        let names = BTreeMap::new();
        let converter = Converter::new(&doc, &names);
        let signature = callable(
            vec![(
                "self".to_owned(),
                borrow("'_", true, rust::Type::Generic("Self".to_owned())),
            )],
            borrow("'_", false, rust::Type::Primitive("str".to_owned())),
        );
        let projected = converter.function(&signature, true).unwrap();
        assert_eq!(projected.receiver, Receiver::Mutable);
        assert_eq!(projected.result, Some(Type::Ref(Box::new(named("string")))));
    }

    #[test]
    fn async_completion_does_not_export_a_receiver_loan() {
        let doc = document();
        let names = BTreeMap::new();
        let converter = Converter::new(&doc, &names);
        let mut signature = callable(
            vec![(
                "self".to_owned(),
                borrow("'_", false, rust::Type::Generic("Self".to_owned())),
            )],
            borrow("'_", false, rust::Type::Primitive("str".to_owned())),
        );
        let sync = converter.function(&signature, true).unwrap();
        assert_eq!(sync.result, Some(Type::Ref(Box::new(named("string")))));

        signature.header.is_async = true;
        assert_eq!(
            converter.function(&signature, true).unwrap_err(),
            "borrowed result values cannot cross a projected boundary",
        );
    }
}
