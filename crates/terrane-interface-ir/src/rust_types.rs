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
use terrane_ir_interop::errors::{interface_parts, is_interface_result};
use terrane_ir_interop::futures::{Awaitable, Boundary};
use terrane_ir_interop::loans::{
    ErasedInputLoans, Loan, Reference, ReferenceTarget, contains_reference,
};
use terrane_ir_interop::public_bindings::{StaticInput, require_fixed_arity};
use terrane_ir_interop::receiver::{NativeReceiver, classify, split_self};
use terrane_ir_interop::scalar::Primitive;
use terrane_ir_interop::standard::{StandardOwner, TypeArguments};
use terrane_ir_interop::traits;

use crate::rust_surface::documents::Documents;
use crate::terrane::{declaration_name, type_name};
use crate::{Function, Generic, Param, Receiver, Type};

mod callbacks;
mod result_aliases;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Native {
    Option,
    Result,
    String,
}

pub(crate) const DEPENDENCY_ERROR: &str = "/core/errors/dependency-error";
const INTERFACE_RESULT_VALUE_GAP: &str =
    "Rust Result requires a function return boundary, directly or immediately inside Option";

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
        if declaration_name(alias) && type_name(alias) {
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

    fn generic_reference(&self, name: &str) -> Result<Type, String> {
        let name = self.generic_rename(name).map_or(name, String::as_str);
        if !type_name(name) {
            return Err(format!(
                "generic parameter `{name}` cannot be referenced as a Terrane type"
            ));
        }
        Ok(named(name))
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
        let callbacks = self.direct_callbacks(function, inputs);
        let generics = self.project_generics(
            callbacks
                .as_ref()
                .map_or(&function.generics, |plan| &plan.remaining),
            true,
        )?;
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

        let boundary = Boundary::classify(
            function,
            &self.document.index,
            &self.document.paths,
            self.impl_generics,
        );
        // An unproven conditional await does not constrain constructing the
        // owned return of a free function. Publish only the call signature.
        if let Some(awaitable) = &boundary.awaitable
            && (in_owner || !matches!(awaitable, Awaitable::Unproven(_)))
        {
            return Err(awaitable.interface_gap().to_owned());
        }
        // Rustdoc already reports the settled output of a declared `async fn`.
        // Do not replace a native return value with a second await's output.
        boundary
            .validate_completion(function.sig.output.as_ref().is_some_and(contains_reference))?;

        let mut callback_inputs = callbacks.map_or_else(BTreeMap::new, |plan| plan.inputs);
        let params = inputs
            .iter()
            .map(|(name, ty)| {
                if let rust::Type::Generic(binder) = ty
                    && let Some(ty) = callback_inputs.remove(binder.as_str())
                    && declaration_name(name)
                {
                    Ok(Param {
                        name: name.clone(),
                        ty,
                    })
                } else {
                    self.project_parameter(name, ty, scope, &mut loans)
                }
            })
            .collect::<Result<_, _>>()?;
        let (result, throws) =
            self.project_output(function.sig.output.as_ref(), scope, loans.lender())?;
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

    fn project_parameter<'r>(
        &self,
        name: &str,
        ty: &'r rust::Type,
        scope: Option<&Generics>,
        loans: &mut ErasedInputLoans<'r>,
    ) -> Result<Param, String> {
        if !declaration_name(name) {
            return Err(format!(
                "parameter `{name}` is not a representable binding name"
            ));
        }
        let ty = if let rust::Type::ResolvedPath(path) = ty
            && let Some(projected) = self.owning_callback(path, scope, true)
        {
            projected?
        } else {
            self.project_input_type(name, ty, scope, loans)?
        };
        Ok(Param {
            name: name.to_owned(),
            ty,
        })
    }

    fn project_input_type<'r>(
        &self,
        name: &str,
        ty: &'r rust::Type,
        scope: Option<&Generics>,
        loans: &mut ErasedInputLoans<'r>,
    ) -> Result<Type, String> {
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
        if pointer_integer(ty) {
            Ok(named("int"))
        } else {
            self.convert(ty, scope, &mut Borrows::Input(loans, reference.is_some()))
        }
    }

    fn project_output<'r>(
        &self,
        output: Option<&'r rust::Type>,
        scope: Option<&Generics>,
        lender: Option<Loan<'r>>,
    ) -> Result<(Option<Type>, Option<Type>), String> {
        let result_alias = output.and_then(|ty| self.project_result_alias(ty, scope));
        Ok(if let Some(alias) = result_alias {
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
                Some(ty) => Some(self.convert_result(ty, scope, lender)?),
            };
            (result, throws)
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

    pub(crate) fn enum_payload_type(&self, ty: &rust::Type) -> Result<Type, String> {
        use terrane_ir_interop::variants::{Scalar, owned_scalar};

        if is_unit(ty) {
            return Ok(named("none"));
        }
        match owned_scalar(ty, &self.document.paths) {
            Some(Scalar::String) => return Ok(named("string")),
            Some(Scalar::Bytes) => return Ok(named("bytes")),
            None => {}
        }
        if let rust::Type::ResolvedPath(path) = ty
            && self.native(path) == Some(Native::Option)
            && let [GenericArg::Type(inner)] = path_args(path.args.as_deref())?
        {
            let inner = self.enum_payload_type(inner)?;
            if matches!(inner, Type::Optional(_)) || inner == named("none") {
                return Err(
                    "enum payload Option distinguishes absence states that Terrane cannot express"
                        .into(),
                );
            }
            return Ok(Type::Optional(Box::new(inner)));
        }
        if pointer_integer(ty) {
            return Ok(named("int"));
        }
        if let Some(spelling) = result_only_scalar(ty) {
            return Ok(named(spelling));
        }
        self.convert(ty, self.owner_generics(), &mut Borrows::Forbidden)
    }

    pub(crate) fn descriptor_leaf_type(&self, ty: &rust::Type) -> Result<Type, String> {
        self.convert(ty, self.owner_generics(), &mut Borrows::Forbidden)
    }

    pub(crate) fn descriptor_generics(&self, generics: &Generics) -> Result<Vec<Generic>, String> {
        // A materialized descriptor owns the storage for its native lifetime
        // slots. Only ordinary, unbounded region slots can be erased here.
        self.project_generics(generics, true)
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
        self.interface_parameters(generics, callable)?
            .into_iter()
            .map(|InterfaceParameter { name, bounds }| {
                let name = self.generic_rename(&name).cloned().unwrap_or(name);
                if !declaration_name(&name) {
                    return Err(format!(
                        "generic parameter `{name}` is not a representable type binding"
                    ));
                }
                Ok(Generic { name, bounds })
            })
            .collect()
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

    // Only direct owned argument slots have an owning callback adapter.
    // Inspect transparent aliases without projecting unrelated Rust aliases.
    fn owning_callback<'r>(
        &'r self,
        path: &'r Path,
        scope: Option<&Generics>,
        parameter: bool,
    ) -> Option<Result<Type, String>> {
        let (carrier, dynamic, optional) = self.owning_callback_carrier(path)?;
        let (call_trait, invocation) = dynamic
            .traits
            .iter()
            .find_map(|poly| Some((poly, self.call_trait(&poly.trait_)?)))?;
        if let Err(reason) = traits::require_owned_object_lifetime(dynamic) {
            return Some(Err(format!(
                "Rust trait object cannot be represented: {reason}"
            )));
        }
        if !carrier.permits(invocation) {
            return Some(Err(format!(
                "Rust `Arc<dyn {}>` callback requires an exclusive owning carrier",
                invocation.trait_name()
            )));
        }
        let capture = callback::object_capture(dynamic, &self.document.index, |path| {
            self.capture_marker(path)
        });
        let send = if capture.send { " + Send" } else { "" };
        let sync = if capture.sync { " + Sync" } else { "" };
        let shape =
            callback::CallShape::new(&call_trait.trait_, &call_trait.generic_params, invocation);
        let projection_error = if parameter
            && let Some(shape) = shape
            && dynamic.traits.iter().all(|poly| {
                std::ptr::eq(poly, call_trait)
                    || (poly.generic_params.is_empty()
                        && matches!(
                            self.capture_marker(&poly.trait_),
                            Some(callback::CaptureMarker::Send | callback::CaptureMarker::Sync)
                        ))
            }) {
            match self.project_callback_shape(shape, scope, shape.output, false) {
                Ok(ty) => {
                    return Some(Ok(if optional {
                        Type::Optional(Box::new(ty))
                    } else {
                        ty
                    }));
                }
                Err(error) => Some(error),
            }
        } else {
            None
        };
        let optional = if optional { "optional " } else { "" };
        let loans = if shape.is_some_and(|shape| shape.borrowed_inputs(true).any(|borrow| borrow)) {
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
            if let Some(rejection) = projection_error
                .as_deref()
                .or_else(|| shape.output.and_then(callback::owning_result_syntax_gap))
            {
                reason.push_str("; ");
                reason.push_str(rejection);
            }
        }
        Some(Err(reason))
    }

    fn owning_callback_carrier<'r>(
        &'r self,
        mut path: &'r Path,
    ) -> Option<(OwningCarrier, &'r rust::DynTrait, bool)> {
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
                if optional {
                    return None;
                }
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
            return Some((carrier, dynamic, optional));
        }
    }

    fn convert<'r>(
        &self,
        ty: &'r rust::Type,
        scope: Option<&Generics>,
        borrows: &mut Borrows<'_, 'r>,
    ) -> Result<Type, String> {
        match ty {
            rust::Type::Generic(name) => self.generic_reference(name),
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
            rust::Type::QualifiedPath { .. } => self.convert_associated(ty, scope),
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

    fn convert_associated(
        &self,
        ty: &rust::Type,
        scope: Option<&Generics>,
    ) -> Result<Type, String> {
        let associated::Reference {
            name,
            base,
            trait_,
            has_arguments,
        } = associated::Reference::of(ty).expect("associated reference");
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
        Ok(Type::Associated(
            Box::new(self.generic_reference(base)?),
            name.to_owned(),
        ))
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
        if let Some(projected) = self.owning_callback(path, scope, false) {
            return projected;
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
            ItemEnum::Enum(owner) => Some(&owner.generics),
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
                    && declaration_name(name)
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
mod tests;
