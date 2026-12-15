//! Stage native receiver loans in the lexical scope of their owned exit.
use std::fmt::Write as _;

use super::Emitter;
use crate::{
    Span,
    rust_interop::projection::{ChainRole, NativeInvocation, ProjectedEnumOperation, Receiver},
    semantics::{ValueType, ungrouped_expression},
    syntax::{SyntaxKind, SyntaxNode},
};

pub(super) struct NativeRegion {
    producers: Vec<Producer>,
    prelude: String,
    stage_views: bool,
}

pub(super) struct Producer {
    site: Span,
    mutable: bool,
    pub(super) staged: Option<String>,
}

impl NativeRegion {
    pub(super) fn producer(&self, site: Span) -> Option<&Producer> {
        self.producers.iter().find(|producer| producer.site == site)
    }
}

impl Emitter<'_> {
    /// A raw producer has no completion boundary of its own. Keep it with
    /// its consumer for both native inference and panic containment.
    pub(super) fn unclosed_native_graph(&self, value: &SyntaxNode) -> bool {
        let value = ungrouped_expression(value);
        value.kind == SyntaxKind::CallExpression
            && self
                .unit
                .checked_invocation_at(value.span)
                .is_some_and(NativeInvocation::chain_producer)
    }

    pub(super) fn plan_native_region(
        &self,
        head: &SyntaxNode,
        operation: &NativeInvocation,
    ) -> Option<NativeRegion> {
        if !operation.immediate() || operation.chain_producer() {
            return None;
        }
        let optional_sum_lookup = operation.native_path()
            == Some("terrane_collection_support::get_cloned_borrowed_slice");
        self.receiver_region(head, operation.receiver, optional_sum_lookup)
    }

    pub(super) fn receiver_region(
        &self,
        head: &SyntaxNode,
        mut mode: Option<Receiver>,
        optional_sum_lookup: bool,
    ) -> Option<NativeRegion> {
        let mut receiver = head.type_designator_head()?;
        if receiver.kind != SyntaxKind::MemberExpression
            || ungrouped_expression(receiver.children.first()?).kind != SyntaxKind::CallExpression
        {
            return None;
        }
        let mut producers = Vec::new();
        let mut has_local_loan = false;
        while receiver.kind == SyntaxKind::MemberExpression {
            let lender = ungrouped_expression(receiver.children.first()?);
            if lender.kind != SyntaxKind::CallExpression {
                break;
            }
            let receiver_head = lender.children.first()?;
            let Some(producer) = self.unit.checked_invocation_at(lender.span) else {
                break;
            };
            let optional_selector = matches!(
                producer.enum_operation.as_ref(),
                Some(ProjectedEnumOperation::SelectOptionalVariant { .. })
            );
            let selected_sum_producer = !optional_sum_lookup
                || (producer.chain_role == Some(ChainRole::Root)
                    && !optional_selector
                    && producer.native_path()
                        != Some("terrane_collection_support::get_cloned_borrowed_slice"));
            let scoped_receiver = self.value_type(lender);
            let lends_scoped_receiver =
                matches!(mode, Some(Receiver::Borrow | Receiver::MutableBorrow))
                    && matches!(
                        scoped_receiver,
                        Some(ValueType::InvocationScopedNative { .. })
                    );
            if !producer.chain_producer() && !lends_scoped_receiver {
                break;
            }
            has_local_loan |= matches!(
                scoped_receiver,
                Some(ValueType::InvocationScopedNative {
                    expression_scoped: false,
                    ..
                })
            );
            if selected_sum_producer {
                producers.push(Producer {
                    site: lender.span,
                    mutable: !optional_sum_lookup && mode == Some(Receiver::MutableBorrow),
                    staged: None,
                });
            }
            mode = producer.receiver;
            receiver = receiver_head.type_designator_head()?;
        }
        // A local loan chained through another producer can need a lexical lender
        // even without a guard. Already expression-scoped chains keep their joint
        // inference and panic boundary, including calls that mutably borrow their owner.
        let stage_views = (optional_sum_lookup && !producers.is_empty())
            || (has_local_loan
                && producers.len() > 1
                && producers.iter().any(|producer| producer.mutable));
        (!producers.is_empty()).then_some(NativeRegion {
            producers,
            prelude: String::new(),
            stage_views,
        })
    }

    pub(super) fn native_producer(&self, site: Span) -> bool {
        self.native_regions
            .last()
            .and_then(|r| r.producer(site))
            .is_some()
    }

    pub(super) fn emit_native_producer(
        &mut self,
        node: &SyntaxNode,
        setup: &str,
        call: String,
        method: &NativeInvocation,
    ) -> String {
        let site = node.span;
        let call = if method.is_unsafe && !method.fallible() {
            format!("unsafe {{ {call} }}")
        } else {
            call
        };
        let region = self.native_regions.last().expect("planned native region");
        // Nested expressions retain joint Rust inference until setup needs a lexical home.
        if !method.fallible()
            && !region.stage_views
            && setup.is_empty()
            && region.prelude.is_empty()
        {
            return call;
        }
        let call = if method.fallible() {
            self.fallible(call, node)
        } else if self.package.profile.panic == crate::package::PanicProfile::Abort {
            self.fallible(
                format!("(|| -> Result<_, crate::TerraneForeignError> {{ Ok({call}) }})()"),
                node,
            )
        } else {
            let (dependency, member) = crate::rust_ir::rust_callable_origin(&method.target_path)
                .unwrap_or_else(|| ("dependency".to_owned(), method.target_path.clone()));
            let dependency = self
                .package
                .projection
                .package_for_rust_crate(&dependency)
                .unwrap_or(&dependency);
            let caught = format!(
                "std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<_, crate::TerraneForeignError> {{ Ok({call}) }})).unwrap_or_else(|payload| Err(crate::__terrane_dependency_panic(payload, {dependency:?}, {member:?})))"
            );
            self.fallible(caught, node)
        };
        let region = self
            .native_regions
            .last_mut()
            .expect("planned native region");
        let producer = region
            .producers
            .iter_mut()
            .find(|producer| producer.site == site)
            .expect("planned producer");
        let name = format!("__terrane_native_view_{}", site.start);
        let mutable = if producer.mutable { "mut " } else { "" };
        region.prelude.push_str(setup);
        write!(region.prelude, "let {mutable}{name} = {call}; ").expect("String output");
        producer.staged = Some(name.clone());
        name
    }

    pub(super) fn finish_native_region(&mut self, result: String) -> String {
        let region = self.native_regions.pop().expect("planned native region");
        Self::render_native_region(&region.prelude, result)
    }

    pub(super) fn render_native_region(prelude: &str, result: String) -> String {
        if prelude.is_empty() {
            result
        } else {
            format!("{{ {prelude}{result} }}")
        }
    }

    /// Select the native place before an output boundary can force an owned read.
    pub(super) fn native_receiver_loan(
        &mut self,
        receiver: &SyntaxNode,
        mutable: bool,
        staged: bool,
    ) -> (String, String) {
        use super::members::GuardScope;

        let receiver = ungrouped_expression(receiver);
        // A named operand may already be a loan into a protected slot or
        // narrowed payload. Staging must not borrow that reference again.
        if receiver.kind == SyntaxKind::Name {
            return self.operand_reference_parts(receiver, mutable);
        }
        let borrow = if mutable { "&mut " } else { "&" };
        if staged
            && receiver.kind == SyntaxKind::MemberExpression
            && let [holder, field] = receiver.children.as_slice()
            && let Some((setup, place, borrowed)) = self.projected_field_place_parts(
                receiver,
                holder,
                field,
                mutable,
                GuardScope::Place,
            )
        {
            return if borrowed {
                (setup, place)
            } else {
                (setup, format!("{borrow}({place})"))
            };
        }
        let place = self.native_receiver_expression(receiver, mutable);
        (String::new(), format!("{borrow}({place})"))
    }

    pub(super) fn projected_receiver_guard(
        &mut self,
        receiver: &SyntaxNode,
        mutable: bool,
    ) -> (String, String) {
        let (mut setup, place) = if mutable {
            self.live_receiver_parts(receiver)
        } else {
            self.borrowed_receiver_parts(receiver)
        };
        let guard = self.fresh_read_binding_name("native_guard");
        let qualifier = if mutable { "mut " } else { "" };
        write!(setup, "let {qualifier}{guard} = {place}; ").expect("String output");
        (setup, guard)
    }
}
