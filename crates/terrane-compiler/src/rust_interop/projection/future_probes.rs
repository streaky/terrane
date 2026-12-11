//! Rustdoc does not carry all native impl obligations. Ask the resolved graph
//! only for closed return types, without replacing the documented Output.
use std::cell::RefCell;
use std::collections::BTreeMap;

use rustdoc_types::{GenericArg, GenericArgs, Id, ItemKind, Path, Type};
use terrane_ir_interop::associated::Reference;
use terrane_ir_interop::futures::{ConcreteFuture, NativeApplication};

use super::package_identities::Packages;
use super::{RustDependency, RustdocCrate, canonicalize_rust_path, extern_rust_path};
use crate::rust_interop::{CallQuestion, ProbeAnswer, ProjectionOracle};
use crate::rust_ir::native_member_name;

type Exports<'a> = BTreeMap<&'a str, BTreeMap<Vec<String>, String>>;
type Answers = RefCell<BTreeMap<CallQuestion, ProbeAnswer>>;

pub(super) struct FutureProbes<'a> {
    packages: Packages<'a>,
    exports: Exports<'a>,
    oracle: ProjectionOracle<'a>,
    answers: Answers,
}

impl<'a> FutureProbes<'a> {
    pub(super) fn new(
        packages: Packages<'a>,
        oracle: ProjectionOracle<'a>,
        rustdocs: &[(&RustDependency, RustdocCrate, BTreeMap<Id, String>)],
    ) -> Self {
        let mut exports = Exports::new();
        for (dependency, document, public_paths) in rustdocs {
            let Some(package) = packages.direct(&dependency.name) else {
                continue;
            };
            for (id, public_path) in public_paths {
                let Some(summary) = document.paths.get(id) else {
                    continue;
                };
                if !matches!(
                    summary.kind,
                    ItemKind::Struct
                        | ItemKind::Enum
                        | ItemKind::Union
                        | ItemKind::TypeAlias
                        | ItemKind::Trait
                ) {
                    continue;
                }
                let Some(owner) = packages.reference(document, package, summary.crate_id) else {
                    continue;
                };
                exports
                    .entry(owner)
                    .or_default()
                    .entry(summary.path.clone())
                    .or_insert_with(|| absolute_path(&extern_rust_path(dependency, public_path)));
            }
        }
        Self {
            packages,
            exports,
            oracle,
            answers: RefCell::default(),
        }
    }

    pub(super) fn document<'b>(
        &'b self,
        document: &'b RustdocCrate,
        dependency: Option<&RustDependency>,
    ) -> Option<DocumentProofs<'b>> {
        let package = match dependency {
            Some(dependency) => self.packages.direct(&dependency.name),
            None => self.packages.document(document),
        }?;
        let packages = std::iter::once((0, package))
            .chain(
                document
                    .external_crates
                    .iter()
                    .filter_map(|(id, external)| {
                        self.packages
                            .external(package, external)
                            .map(|package| (*id, package))
                    }),
            )
            .collect();
        Some(DocumentProofs {
            document,
            packages,
            exports: &self.exports,
            oracle: &self.oracle,
            answers: &self.answers,
        })
    }
}

pub(super) struct DocumentProofs<'a> {
    document: &'a RustdocCrate,
    packages: BTreeMap<u32, &'a str>,
    exports: &'a Exports<'a>,
    oracle: &'a ProjectionOracle<'a>,
    answers: &'a Answers,
}

impl DocumentProofs<'_> {
    pub(super) fn prove(
        &self,
        owner: &Path,
        expected: Option<&ConcreteFuture<'_>>,
    ) -> NativeApplication {
        let Some(owner) = Resolver::new(self, None).path(owner, false) else {
            return NativeApplication::Unknown;
        };
        let expected =
            expected.and_then(|future| Resolver::new(self, Some(future)).ty(future.output, true));
        let applicability = question(&owner, None);
        let equality = expected
            .as_deref()
            .map(|output| question(&owner, Some(output)));
        let mut answers = self.answers.borrow_mut();
        let missing = std::iter::once(&applicability)
            .chain(equality.as_ref())
            .filter(|question| !answers.contains_key(*question))
            .cloned()
            .collect::<Vec<_>>();
        if !missing.is_empty() {
            let Ok(report) = self.oracle.prove_calls(&missing) else {
                return NativeApplication::Unknown;
            };
            answers.extend(
                report
                    .evidence
                    .into_iter()
                    .map(|evidence| (evidence.question, evidence.answer)),
            );
        }
        // An Output mismatch cannot disprove awaitability: another impl may
        // apply. Only the separate, unconstrained IntoFuture question can.
        match answers.get(&applicability) {
            Some(ProbeAnswer::No) => NativeApplication::Inapplicable,
            Some(ProbeAnswer::Yes)
                if equality.as_ref().and_then(|question| answers.get(question))
                    == Some(&ProbeAnswer::Yes) =>
            {
                NativeApplication::Proven
            }
            _ => NativeApplication::Unknown,
        }
    }

    fn name(&self, path: &Path) -> Option<String> {
        let summary = self.document.paths.get(&path.id)?;
        let package = self.packages.get(&summary.crate_id)?;
        if let Some(name) = self
            .exports
            .get(package)
            .and_then(|exports| exports.get(&summary.path))
        {
            return Some(name.clone());
        }
        if matches!(*package, "core" | "alloc" | "std") {
            return Some(absolute_path(&canonicalize_rust_path(
                &summary.path.join("::"),
            )));
        }
        None
    }
}

fn absolute_path(path: &str) -> String {
    let mut absolute = String::new();
    for segment in path.split("::") {
        absolute.push_str("::");
        absolute.push_str(&native_member_name(segment));
    }
    absolute
}

fn question(owner: &str, output: Option<&str>) -> CallQuestion {
    let (aliases, bound) = output.map_or_else(
        || (String::new(), "::core::future::IntoFuture"),
        |output| {
            (
                format!("type Expected = {output};\n"),
                "::core::future::IntoFuture<Output = Expected>",
            )
        },
    );
    CallQuestion {
        label: "concrete-future".to_owned(),
        // Type aliases and the lint prevent elided/inferred lifetimes in a
        // return type from turning into an existential (e.g. 'static) proof.
        source: format!(
            "#![deny(elided_lifetimes_in_paths)]\n\
             {aliases}type Value = {owner};\n\
             fn assert_future<T: {bound}>() {{}}\n\
             fn main() {{ assert_future::<Value>(); }}\n"
        ),
    }
}

struct Resolver<'a, 'b> {
    document: &'a DocumentProofs<'a>,
    future: Option<&'b ConcreteFuture<'b>>,
}

impl<'a, 'b> Resolver<'a, 'b> {
    const fn new(document: &'a DocumentProofs<'a>, future: Option<&'b ConcreteFuture<'b>>) -> Self {
        Self { document, future }
    }

    fn path(&self, path: &Path, substitute: bool) -> Option<String> {
        let mut name = self.document.name(path)?;
        if let Some(arguments) = path.args.as_deref() {
            let GenericArgs::AngleBracketed { args, constraints } = arguments else {
                return None;
            };
            if !constraints.is_empty() {
                return None;
            }
            if !args.is_empty() {
                let args = args
                    .iter()
                    .map(|arg| match arg {
                        GenericArg::Lifetime(lifetime) if lifetime == "'static" => {
                            Some(lifetime.clone())
                        }
                        GenericArg::Type(ty) => self.ty(ty, substitute),
                        GenericArg::Const(constant) if closed_const(&constant.expr) => {
                            Some(constant.expr.clone())
                        }
                        _ => None,
                    })
                    .collect::<Option<Vec<_>>>()?;
                name.push('<');
                name.push_str(&args.join(", "));
                name.push('>');
            }
        }
        Some(name)
    }

    fn ty(&self, ty: &Type, substitute: bool) -> Option<String> {
        Some(match ty {
            Type::ResolvedPath(path) => self.path(path, substitute)?,
            Type::Generic(name) if substitute => {
                let (_, ty) = self.future?.type_bindings().find(|(key, _)| *key == name)?;
                self.ty(ty, false)?
            }
            Type::QualifiedPath { .. } => {
                let reference = Reference::of(ty)?;
                if reference.has_arguments {
                    return None;
                }
                let base = self.ty(reference.base, substitute)?;
                let trait_path = self.path(reference.trait_?, substitute)?;
                reference.render(&base, Some(&trait_path))
            }
            Type::Primitive(name) => match name.as_str() {
                "unit" => "()".to_owned(),
                "never" => "!".to_owned(),
                _ => name.clone(),
            },
            Type::BorrowedRef {
                lifetime: Some(lifetime),
                is_mutable,
                type_,
            } if lifetime == "'static" => {
                let mutability = if *is_mutable { "mut " } else { "" };
                format!("&'static {mutability}{}", self.ty(type_, substitute)?)
            }
            Type::RawPointer { is_mutable, type_ } => {
                let mutability = if *is_mutable { "mut" } else { "const" };
                format!("*{mutability} {}", self.ty(type_, substitute)?)
            }
            Type::Tuple(items) => {
                let items = items
                    .iter()
                    .map(|item| self.ty(item, substitute))
                    .collect::<Option<Vec<_>>>()?;
                let trailing = if items.len() == 1 { "," } else { "" };
                format!("({}{trailing})", items.join(", "))
            }
            Type::Slice(item) => format!("[{}]", self.ty(item, substitute)?),
            Type::Array { type_, len } if closed_const(len) => {
                format!("[{}; {len}]", self.ty(type_, substitute)?)
            }
            _ => return None,
        })
    }
}

fn closed_const(value: &str) -> bool {
    matches!(value, "true" | "false")
        || (value.starts_with(|c: char| c.is_ascii_digit())
            && value.bytes().all(|c| c.is_ascii_digit() || c == b'_'))
}
