//! Rustdoc does not carry all native impl obligations. Ask the resolved graph
//! only for closed return types, without replacing the documented Output.
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};

use rustdoc_types::{GenericArg, GenericArgs, Id, ItemEnum, ItemKind, Path, Type};
use terrane_ir_interop::associated::Reference;
use terrane_ir_interop::futures::{ConcreteFuture, NativeApplication};

use super::namespace_overlays::NamespaceOverlay;
use super::output_aliases::{visit_bounds, visit_generics, visit_type};
use super::package_identities::Packages;
use super::{
    ProjectionError, RustDependency, RustdocCrate, dependency_namespace, extern_rust_path,
};
use crate::rust_interop::{CallProbeReport, CallQuestion, ProbeAnswer, ProjectionOracle};
use crate::rust_ir::native_member_name;

type Exports<'a> = BTreeMap<&'a str, BTreeMap<Vec<String>, String>>;
type Demands = BTreeSet<(String, String)>;

#[derive(Default)]
pub(super) struct MissingExports(BTreeMap<String, BTreeSet<Vec<String>>>);

impl MissingExports {
    pub(super) fn under(&self, package: &str, prefix: &str) -> bool {
        let Some(paths) = self.0.get(package) else {
            return false;
        };
        let prefix = prefix.split("::").map(str::to_owned).collect::<Vec<_>>();
        paths
            .range(prefix.clone()..)
            .next()
            .is_some_and(|path| path.starts_with(&prefix))
    }

    pub(super) fn extend(&mut self, other: Self) -> bool {
        let mut changed = false;
        for (package, paths) in other.0 {
            let seen = self.0.entry(package).or_default();
            for path in paths {
                changed |= seen.insert(path);
            }
        }
        changed
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Discover,
    Collect,
    Replay,
}

pub(super) fn contains_future_impls(document: &RustdocCrate) -> bool {
    document.index.values().any(|item| {
        let ItemEnum::Impl(implementation) = &item.inner else {
            return false;
        };
        implementation.blanket_impl.is_none()
            && !implementation.is_negative
            && implementation
                .trait_
                .as_ref()
                .and_then(|trait_| document.paths.get(&trait_.id))
                .is_some_and(|summary| {
                    summary
                        .path
                        .last()
                        .is_some_and(|name| matches!(name.as_str(), "Future" | "IntoFuture"))
                })
    })
}

pub(super) struct FutureProbes<'a> {
    packages: &'a Packages<'a>,
    exports: Exports<'a>,
    oracle: ProjectionOracle<'a>,
    phase: Phase,
    active: Cell<bool>,
    missing_name: Cell<bool>,
    missing_exports: RefCell<MissingExports>,
    questions: RefCell<BTreeSet<CallQuestion>>,
    answers: BTreeMap<CallQuestion, ProbeAnswer>,
    demands: Option<&'a Demands>,
    reachable: BTreeMap<String, BTreeSet<String>>,
    overlays: &'a [NamespaceOverlay],
}

impl<'a> FutureProbes<'a> {
    pub(super) fn new(
        packages: &'a Packages<'a>,
        oracle: ProjectionOracle<'a>,
        rustdocs: &[(&RustDependency, RustdocCrate, BTreeMap<Id, String>)],
        demands: Option<&'a Demands>,
        overlays: &'a [NamespaceOverlay],
    ) -> Self {
        let mut probes = Self {
            packages,
            exports: Exports::new(),
            oracle,
            phase: Phase::Discover,
            active: Cell::new(true),
            missing_name: Cell::new(false),
            missing_exports: RefCell::default(),
            questions: RefCell::default(),
            answers: BTreeMap::new(),
            demands,
            reachable: BTreeMap::new(),
            overlays,
        };
        for (dependency, document, public_paths) in rustdocs {
            if let Some(package) = probes.packages.direct(&dependency.name) {
                probes.add_exports(package, dependency, document, public_paths);
            }
        }
        probes.extend_reachable(rustdocs, &[]);
        probes
    }

    fn add_exports(
        &mut self,
        package: &'a str,
        dependency: &RustDependency,
        document: &RustdocCrate,
        public_paths: &BTreeMap<Id, String>,
    ) {
        for (id, public_path) in public_paths {
            let Some(summary) = document.paths.get(id) else {
                continue;
            };
            if !is_nominal(summary.kind) {
                continue;
            }
            let Some(owner) = self.packages.reference(document, package, summary.crate_id) else {
                continue;
            };
            self.exports
                .entry(owner)
                .or_default()
                .entry(summary.path.clone())
                .or_insert_with(|| absolute_path(&extern_rust_path(dependency, public_path)));
        }
    }

    pub(super) fn add_supplemental_exports(
        &mut self,
        dependencies: &[RustDependency],
        reexports: &[super::ReexportRustdoc],
    ) {
        for reexport in reexports {
            let Some(package) = self
                .packages
                .package(&reexport.package_id)
                .map(|package| package.id.as_str())
            else {
                continue;
            };
            for provider in &reexport.providers {
                self.add_exports(
                    package,
                    &dependencies[provider.dependency_index],
                    &reexport.document,
                    &provider.probe_exports,
                );
            }
        }
    }

    // Import demand names top-level objects, not all method receivers. A
    // receiver or interface reachable through a demanded signature is also
    // demanded, including when it is never directly imported in Terrane.
    #[expect(
        clippy::too_many_lines,
        reason = "one reachability walk shares the demand roots, owner index, and reached scopes"
    )]
    pub(super) fn extend_reachable(
        &mut self,
        rustdocs: &[(&RustDependency, RustdocCrate, BTreeMap<Id, String>)],
        reexports: &[super::ReexportRustdoc],
    ) -> BTreeSet<usize> {
        if self.demands.is_none_or(BTreeSet::is_empty) {
            return BTreeSet::new();
        }
        let documents = rustdocs
            .iter()
            .enumerate()
            .map(|(index, (dependency, document, paths))| {
                (
                    index,
                    *dependency,
                    document,
                    paths,
                    None,
                    self.packages.direct(&dependency.name),
                )
            })
            .chain(reexports.iter().flat_map(|reexport| {
                let package = Some(reexport.package_id.as_str());
                reexport.providers.iter().map(move |provider| {
                    let index = provider.dependency_index;
                    (
                        index,
                        rustdocs[index].0,
                        &reexport.document,
                        &provider.public_paths,
                        Some(&provider.probe_exports),
                        package,
                    )
                })
            }))
            .collect::<Vec<_>>();
        let mut pending = Vec::new();
        let mut exported = BTreeMap::<_, Vec<_>>::new();
        for (index, (_, dependency, document, paths, probe_paths, package)) in
            documents.iter().enumerate()
        {
            for (id, public_path) in *paths {
                let Some(summary) = document.paths.get(id) else {
                    continue;
                };
                let nominal = is_nominal(summary.kind);
                let (namespace, name) = public_binding(dependency, public_path);
                if self.is_demanded(&namespace, &name, nominal) {
                    pending.push((index, *id));
                }
            }
            let probe_only = probe_paths
                .iter()
                .flat_map(|paths| paths.keys())
                .filter(|id| !paths.contains_key(id));
            for id in paths.keys().chain(probe_only) {
                let Some(summary) = document.paths.get(id) else {
                    continue;
                };
                if is_nominal(summary.kind)
                    && let Some(owner) = package.and_then(|package| {
                        self.packages.reference(document, package, summary.crate_id)
                    })
                {
                    exported
                        .entry((owner, summary.path.as_slice()))
                        .or_default()
                        .push((index, *id));
                }
            }
        }
        let mut visited = BTreeSet::new();
        let mut changed = BTreeSet::new();
        while let Some((index, id)) = pending.pop() {
            if !visited.insert((index, id)) {
                continue;
            }
            let (dependency_index, dependency, document, paths, probe_paths, package) =
                documents[index];
            if let Some(summary) = document.paths.get(&id)
                && is_nominal(summary.kind)
                && let Some(path) = paths.get(&id).or_else(|| probe_paths?.get(&id))
            {
                let (namespace, name) = public_binding(dependency, path);
                if self.reachable.entry(namespace).or_default().insert(name) {
                    changed.insert(dependency_index);
                }
            }
            let Some(item) = document.index.get(&id) else {
                continue;
            };
            visit_signature_paths(&item.inner, &mut |path| {
                if document.index.contains_key(&path.id) {
                    pending.push((index, path.id));
                }
                if let Some(summary) = document.paths.get(&path.id)
                    && is_nominal(summary.kind)
                    && let Some(owner) = package.and_then(|package| {
                        self.packages.reference(document, package, summary.crate_id)
                    })
                {
                    if let Some(owners) = exported.get(&(owner, summary.path.as_slice())) {
                        pending.extend_from_slice(owners);
                    }
                    if !matches!(owner, "core" | "alloc" | "std")
                        && self
                            .exports
                            .get(owner)
                            .is_none_or(|names| !names.contains_key(&summary.path))
                    {
                        self.missing_exports
                            .get_mut()
                            .0
                            .entry(owner.to_owned())
                            .or_default()
                            .insert(summary.path.clone());
                    }
                }
            });
            pending.extend(member_ids(&item.inner).map(|id| (index, id)));
        }
        changed
    }

    // Scope applies to the entire item, including interfaces or chain owners
    // traversed while projecting its signature.
    pub(super) fn candidate(
        &self,
        namespace: &str,
        name: &str,
        has_members: bool,
    ) -> impl Drop + '_ {
        let demanded = self.is_demanded(namespace, name, has_members)
            || has_members
                && self
                    .reachable
                    .get(namespace)
                    .is_some_and(|items| items.contains(name));
        let previous = self.active.replace(demanded);
        std::mem::DropGuard::new(previous, |previous| self.active.set(previous))
    }

    fn is_demanded(&self, namespace: &str, name: &str, has_members: bool) -> bool {
        self.demands.is_none_or(|demands| {
            let matches = |candidate: &str| {
                demands.iter().any(|(target, binding)| {
                    target == candidate && same_binding(binding, name)
                        || has_members
                            && target.strip_prefix(candidate).is_some_and(|suffix| {
                                suffix.strip_prefix('/').is_some_and(|suffix| {
                                    let owner = suffix.split('/').next().unwrap_or(suffix);
                                    same_binding(owner, name)
                                })
                            })
                })
            };
            matches(namespace)
                || self.overlays.iter().any(|overlay| {
                    namespace
                        .strip_prefix(&overlay.source_namespace)
                        .filter(|suffix| suffix.is_empty() || suffix.starts_with('/'))
                        .is_some_and(|suffix| {
                            matches(&format!("{}{suffix}", overlay.target_namespace))
                        })
                })
        })
    }

    pub(super) fn take_missing_name(&self) -> bool {
        self.missing_name.replace(false)
    }

    pub(super) fn take_questions(&self) -> BTreeSet<CallQuestion> {
        self.questions.take()
    }

    pub(super) fn take_missing_exports(&self) -> MissingExports {
        self.missing_exports.take()
    }

    pub(super) fn collect(&mut self) {
        self.phase = Phase::Collect;
    }

    pub(super) fn execute(
        &mut self,
        direct_questions: Vec<BTreeSet<CallQuestion>>,
        rebuild: &mut [bool],
    ) -> Result<bool, ProjectionError> {
        self.phase = Phase::Replay;
        let mut uses = BTreeMap::<_, Vec<_>>::new();
        for (index, questions) in direct_questions.into_iter().enumerate() {
            for question in questions {
                uses.entry(question).or_default().push(index);
            }
        }
        for question in self.take_questions() {
            uses.entry(question).or_default();
        }
        let questions = uses.keys().cloned().collect::<Vec<_>>();
        if questions.is_empty() {
            return Ok(false);
        }
        let report = self.oracle.prove_calls(&questions)?;
        self.accept_report(report, uses, rebuild)
    }

    fn accept_report(
        &mut self,
        report: CallProbeReport,
        mut uses: BTreeMap<CallQuestion, Vec<usize>>,
        rebuild: &mut [bool],
    ) -> Result<bool, ProjectionError> {
        let mut needs_replay = false;
        for evidence in report.evidence {
            if let ProbeAnswer::Unknown { reason } = evidence.answer {
                // Unlike a type we cannot name, an inconclusive invocation is
                // not a stable inventory decision. Abort before any outer
                // projection, analysis, or editor cache can retain it.
                return Err(ProjectionError {
                    message: format!("cannot verify Rust future projection probe: {reason}"),
                });
            }
            if !self.oracle.verify_future_evidence(&evidence) {
                return Err(ProjectionError {
                    message: "Rust future probe returned unverified evidence".to_owned(),
                });
            }
            let Some(indices) = uses.remove(&evidence.question) else {
                return Err(ProjectionError {
                    message: "Rust future probe reported an unexpected question".to_owned(),
                });
            };
            if matches!(evidence.answer, ProbeAnswer::No | ProbeAnswer::Unnameable) {
                needs_replay = true;
                for index in indices {
                    rebuild[index] = true;
                }
            }
            self.answers.insert(evidence.question, evidence.answer);
        }
        if !uses.is_empty() {
            return Err(ProjectionError {
                message: "Rust future probe omitted evidence for a requested question".to_owned(),
            });
        }
        Ok(needs_replay)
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
            phase: self.phase,
            active: &self.active,
            missing_name: &self.missing_name,
            missing_exports: &self.missing_exports,
            questions: &self.questions,
            answers: &self.answers,
        })
    }
}

pub(super) struct DocumentProofs<'a> {
    document: &'a RustdocCrate,
    packages: BTreeMap<u32, &'a str>,
    exports: &'a Exports<'a>,
    phase: Phase,
    active: &'a Cell<bool>,
    missing_name: &'a Cell<bool>,
    missing_exports: &'a RefCell<MissingExports>,
    questions: &'a RefCell<BTreeSet<CallQuestion>>,
    answers: &'a BTreeMap<CallQuestion, ProbeAnswer>,
}

impl DocumentProofs<'_> {
    pub(super) fn prove(
        &self,
        owner: &Path,
        expected: Option<&ConcreteFuture<'_>>,
    ) -> NativeApplication {
        if !self.active.get() {
            return NativeApplication::Unknown;
        }
        let Some(owner) = Resolver::new(self, None).path(owner, false) else {
            return NativeApplication::Unknown;
        };
        let expected =
            expected.and_then(|future| Resolver::new(self, Some(future)).ty(future.output, true));
        let applicability = CallQuestion::future(&owner, None);
        let equality = expected
            .as_deref()
            .map(|output| CallQuestion::future(&owner, Some(output)));
        if self.phase != Phase::Replay {
            let mut questions = self.questions.borrow_mut();
            questions.insert(applicability);
            return if let Some(equality) = equality {
                questions.insert(equality);
                NativeApplication::Tentative
            } else {
                NativeApplication::Unknown
            };
        }
        resolved_application(self.answers, &applicability, equality.as_ref())
    }

    pub(super) fn prove_owned_send(&self, owner: &Path, expected: &ConcreteFuture<'_>) -> bool {
        if !self.active.get() {
            return false;
        }
        let Some(owner) = Resolver::new(self, None).path(owner, false) else {
            return false;
        };
        let Some(output) = Resolver::new(self, Some(expected)).ty(expected.output, true) else {
            return false;
        };
        let question = CallQuestion::owned_send_future(&owner, &output);
        if self.phase == Phase::Replay {
            self.answers.get(&question) == Some(&ProbeAnswer::Yes)
        } else {
            // Tentatively project the adapter. A rejected question rebuilds
            // every direct inventory that relied on it before publication.
            self.questions.borrow_mut().insert(question);
            true
        }
    }

    pub(super) fn name(&self, path: &Path) -> Option<String> {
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
            return Some(absolute_path(public_sysroot_type(&summary.path.join("::"))));
        }
        if self.phase == Phase::Discover {
            self.missing_name.set(true);
            self.missing_exports
                .borrow_mut()
                .0
                .entry((*package).to_owned())
                .or_default()
                .insert(summary.path.clone());
        }
        None
    }
}

// Correct known private defining paths. Otherwise preserve the exact Rustdoc
// path: the assertion and its independent type check verify it in the actual
// graph, without guessing a different owner or requiring an identity allowlist.
fn public_sysroot_type(path: &str) -> &str {
    match path {
        "alloc::boxed::Box" => "std::boxed::Box",
        "alloc::borrow::Cow" => "std::borrow::Cow",
        "alloc::collections::binary_heap::BinaryHeap" => "std::collections::BinaryHeap",
        "alloc::collections::btree::map::BTreeMap" => "std::collections::BTreeMap",
        "alloc::collections::btree::set::BTreeSet" => "std::collections::BTreeSet",
        "alloc::collections::linked_list::LinkedList" => "std::collections::LinkedList",
        "alloc::collections::vec_deque::VecDeque" => "std::collections::VecDeque",
        "alloc::rc::Rc" | "alloc::rcs::rc::Rc" => "std::rc::Rc",
        "alloc::rc::Weak" | "alloc::rcs::rc::Weak" => "std::rc::Weak",
        "alloc::string::String" => "std::string::String",
        "alloc::sync::Arc" | "alloc::rcs::arc::Arc" => "std::sync::Arc",
        "alloc::sync::Weak" | "alloc::rcs::arc::Weak" => "std::sync::Weak",
        "alloc::vec::Vec" => "std::vec::Vec",
        "core::future::future::Future" => "core::future::Future",
        "core::future::into_future::IntoFuture" => "core::future::IntoFuture",
        "core::future::ready::Ready" => "core::future::Ready",
        "core::ops::deref::Deref" => "core::ops::Deref",
        "core::ops::deref::DerefMut" => "core::ops::DerefMut",
        "std::collections::hash::map::HashMap" => "std::collections::HashMap",
        "std::collections::hash::set::HashSet" => "std::collections::HashSet",
        "core::io::error::Error" | "std::io::error::Error" => "std::io::Error",
        "core::io::error::ErrorKind" | "std::io::error::ErrorKind" => "std::io::ErrorKind",
        "std::sync::poison::mutex::Mutex" => "std::sync::Mutex",
        "std::sync::poison::rwlock::RwLock" => "std::sync::RwLock",
        _ => super::type_rendering::public_standard_owner(path).unwrap_or(path),
    }
}

fn resolved_application(
    answers: &BTreeMap<CallQuestion, ProbeAnswer>,
    applicability: &CallQuestion,
    equality: Option<&CallQuestion>,
) -> NativeApplication {
    // An Output mismatch cannot disprove awaitability: another impl may
    // apply. Only the separate, unconstrained IntoFuture question can.
    match answers.get(applicability) {
        Some(ProbeAnswer::No) => NativeApplication::Inapplicable,
        Some(ProbeAnswer::Yes)
            if equality.and_then(|question| answers.get(question)) == Some(&ProbeAnswer::Yes) =>
        {
            NativeApplication::Proven
        }
        _ => NativeApplication::Unknown,
    }
}

pub(super) fn is_nominal(kind: ItemKind) -> bool {
    matches!(
        kind,
        ItemKind::Struct | ItemKind::Enum | ItemKind::Union | ItemKind::TypeAlias | ItemKind::Trait
    )
}

fn public_binding(dependency: &RustDependency, path: &str) -> (String, String) {
    let mut segments = path.split("::").map(str::to_owned).collect::<Vec<_>>();
    let name = segments.pop().unwrap_or_default();
    (dependency_namespace(dependency, &segments), name)
}

fn member_ids(item: &ItemEnum) -> impl Iterator<Item = Id> + '_ {
    let (members, fields) = match item {
        ItemEnum::Struct(record) => {
            let fields = match &record.kind {
                rustdoc_types::StructKind::Plain { fields, .. } => fields.as_slice(),
                _ => &[],
            };
            (record.impls.as_slice(), fields)
        }
        ItemEnum::Enum(record) => (record.impls.as_slice(), record.variants.as_slice()),
        ItemEnum::Union(record) => (record.impls.as_slice(), record.fields.as_slice()),
        ItemEnum::Trait(trait_) => (trait_.items.as_slice(), &[][..]),
        ItemEnum::Impl(imp) if !imp.is_synthetic && imp.blanket_impl.is_none() => {
            (imp.items.as_slice(), &[][..])
        }
        _ => (&[][..], &[][..]),
    };
    let tuple_fields = match item {
        ItemEnum::Struct(record) => match &record.kind {
            rustdoc_types::StructKind::Tuple(fields) => fields.as_slice(),
            _ => &[],
        },
        ItemEnum::Variant(variant) => match &variant.kind {
            rustdoc_types::VariantKind::Tuple(fields) => fields.as_slice(),
            _ => &[],
        },
        _ => &[],
    };
    let variant_fields = match item {
        ItemEnum::Variant(variant) => match &variant.kind {
            rustdoc_types::VariantKind::Struct { fields, .. } => fields.as_slice(),
            _ => &[],
        },
        _ => &[],
    };
    members
        .iter()
        .chain(fields)
        .chain(variant_fields)
        .copied()
        .chain(tuple_fields.iter().flatten().copied())
}

fn visit_signature_paths(item: &ItemEnum, visit: &mut impl FnMut(&Path)) {
    match item {
        ItemEnum::Function(function) => {
            visit_generics(&function.generics, visit);
            for (_, ty) in &function.sig.inputs {
                visit_type(ty, visit);
            }
            if let Some(ty) = &function.sig.output {
                visit_type(ty, visit);
            }
        }
        ItemEnum::StructField(ty)
        | ItemEnum::Constant { type_: ty, .. }
        | ItemEnum::AssocType {
            type_: Some(ty), ..
        } => visit_type(ty, visit),
        ItemEnum::TypeAlias(alias) => {
            visit_generics(&alias.generics, visit);
            visit_type(&alias.type_, visit);
        }
        ItemEnum::Trait(trait_) => {
            visit_generics(&trait_.generics, visit);
            visit_bounds(&trait_.bounds, visit);
        }
        ItemEnum::Impl(imp) if !imp.provided_trait_methods.is_empty() => {
            if let Some(path) = &imp.trait_ {
                visit(path);
            }
        }
        _ => {}
    }
}

fn same_binding(left: &str, right: &str) -> bool {
    let normalized = |byte: u8| {
        if byte == b'_' {
            b'-'
        } else {
            byte.to_ascii_lowercase()
        }
    };
    left.bytes()
        .map(normalized)
        .eq(right.bytes().map(normalized))
}

fn absolute_path(path: &str) -> String {
    let mut absolute = String::new();
    for segment in path.split("::") {
        absolute.push_str("::");
        absolute.push_str(&native_member_name(segment));
    }
    absolute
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rust_interop::{
        CallProbeEvidence, FutureObligation, FutureProbeEvidence, FutureProbeTarget, FutureProof,
    };

    #[test]
    fn checks_receipts() {
        let metadata = terrane_rust_analysis::cargo_graph::Metadata::default();
        let graph = metadata.graph();
        let packages = Packages::new(&graph, BTreeMap::new());
        let oracle = ProjectionOracle::new(
            std::path::Path::new("."),
            "identity",
            super::super::Containment::Unavailable,
        )
        .with_package_id("projection");
        let mut probes = FutureProbes::new(&packages, oracle, &[], None, &[]);
        let owner = "::core::future::Ready<i64>";
        let applicability = CallQuestion::future(owner, None);
        let equality = CallQuestion::future(owner, Some("bool"));
        let target = |name: &str| FutureProbeTarget {
            package_id: "projection".to_owned(),
            name: name.to_owned(),
            file: format!("src/bin/{name}.rs"),
        };
        let begin = equality.source.rfind("Value").unwrap() as u64;
        let applicable = CallProbeEvidence {
            question: applicability.clone(),
            answer: ProbeAnswer::Yes,
            future: Some(FutureProbeEvidence {
                obligation: FutureObligation {
                    owner: owner.to_owned(),
                    output: None,
                    owned_send: false,
                },
                assertion: target("terrane_call_probe_0"),
                proof: FutureProof::Compiled,
            }),
        };
        let mismatch = CallProbeEvidence {
            question: equality.clone(),
            answer: ProbeAnswer::No,
            future: Some(FutureProbeEvidence {
                obligation: FutureObligation {
                    owner: owner.to_owned(),
                    output: Some("bool".to_owned()),
                    owned_send: false,
                },
                assertion: target("terrane_call_probe_1"),
                proof: FutureProof::Rejected {
                    primary_argument: (begin, begin + 5),
                    well_formed: target("terrane_type_probe_2"),
                },
            }),
        };
        let report = |evidence| CallProbeReport {
            evidence,
            ..CallProbeReport::default()
        };
        let uses = || {
            BTreeMap::from([
                (applicability.clone(), vec![0, 2]),
                (equality.clone(), vec![0, 2]),
            ])
        };
        let mut rebuild = [false; 3];
        let mut no_receipt = mismatch.clone();
        no_receipt.future = None;
        let mut wrong_package = mismatch.clone();
        wrong_package.future.as_mut().unwrap().assertion.package_id = "imposter".to_owned();
        let mut inconclusive = mismatch.clone();
        inconclusive.answer = ProbeAnswer::Unknown {
            reason: "untrusted diagnostic".to_owned(),
        };
        inconclusive.future = None;
        for invalid in [
            vec![applicable.clone()],
            vec![applicable.clone(), no_receipt],
            vec![applicable.clone(), wrong_package],
            vec![applicable.clone(), inconclusive],
        ] {
            assert!(
                probes
                    .accept_report(report(invalid), uses(), &mut rebuild)
                    .is_err()
            );
            assert!(!probes.answers.contains_key(&equality));
        }
        assert!(
            probes
                .accept_report(report(vec![applicable, mismatch]), uses(), &mut rebuild)
                .unwrap()
        );
        assert_eq!(rebuild, [true, false, true]);
        assert!(matches!(
            resolved_application(&probes.answers, &applicability, Some(&equality)),
            NativeApplication::Unknown
        ));
    }
}
