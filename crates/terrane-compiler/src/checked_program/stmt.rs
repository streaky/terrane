use super::CheckedFunction;
use crate::{
    SemanticUnit, Span, TypedBinding,
    syntax::{SyntaxKind, SyntaxNode},
};

/// A checked executable block. Statement and clause views borrow the semantic unit
/// instead of allocating a parallel tree for the backend.
#[derive(Clone, Copy)]
pub(crate) struct CheckedBlock<'a> {
    node: &'a SyntaxNode,
    unit: &'a SemanticUnit,
}

impl<'a> CheckedBlock<'a> {
    pub(crate) fn new(node: &'a SyntaxNode, unit: &'a SemanticUnit) -> Self {
        debug_assert_eq!(node.kind, SyntaxKind::Block);
        Self { node, unit }
    }

    pub(crate) fn syntax(self) -> &'a SyntaxNode {
        self.node
    }

    pub(crate) fn statements(self) -> impl DoubleEndedIterator<Item = CheckedStmt<'a>> {
        self.node
            .children
            .iter()
            .filter(move |node| {
                self.unit
                    .unreachable_spans
                    .binary_search(&node.span)
                    .is_err()
            })
            .map(move |node| CheckedStmt::new(node, self.unit))
    }

    pub(crate) fn contains_await(self) -> bool {
        crate::syntax::contains_await(self.node, self.unit.source.text())
    }

    pub(crate) fn may_fall_through(self) -> bool {
        self.statements()
            .next_back()
            .is_none_or(CheckedStmt::may_fall_through)
    }
}

#[derive(Clone, Copy)]
pub(crate) struct CheckedStmt<'a> {
    /// The authored statement's span is still used for scheduled ownership drops.
    pub(crate) original: &'a SyntaxNode,
    /// The operation's span, after unwrapping statement-position parentheses.
    pub(crate) syntax: &'a SyntaxNode,
    pub(crate) kind: StmtKind<'a>,
}

#[derive(Clone, Copy)]
pub(crate) enum StmtKind<'a> {
    WithRegion(CheckedRegion<'a>),
    Match(CheckedMatch<'a>),
    Switch(CheckedSwitch<'a>),
    Bind(CheckedBinding<'a>),
    Assign {
        place: CheckedPlace<'a>,
        value: &'a SyntaxNode,
    },
    Call {
        callee: &'a SyntaxNode,
        arguments: &'a SyntaxNode,
    },
    Initialize,
    Await {
        discarded_call: Option<Span>,
    },
    Postfix {
        place: &'a SyntaxNode,
        increment: bool,
    },
    If(CheckedIf<'a>),
    InlineRust {
        unsafe_block: bool,
    },
    While {
        condition: &'a SyntaxNode,
        body: CheckedBlock<'a>,
    },
    ForEach {
        target: CheckedIterationTarget<'a>,
        iterable: &'a SyntaxNode,
        body: CheckedBlock<'a>,
    },
    ForClauses(CheckedForClauses<'a>),
    Select(CheckedSelect<'a>),
    Return(Option<&'a SyntaxNode>),
    Throw(Option<&'a SyntaxNode>),
    Try(CheckedTry<'a>),
    Break,
    Continue,
    LocalFunction(CheckedFunction<'a>),
    /// The existing Rust subset emits no operation for these expression statements.
    Discard {
        debug_point: bool,
    },
    /// These declarations remain checked metadata, not executable operations.
    Declaration,
}

impl<'a> CheckedStmt<'a> {
    #[expect(
        clippy::too_many_lines,
        reason = "exhaustive checked statement classification"
    )]
    pub(crate) fn new(original: &'a SyntaxNode, unit: &'a SemanticUnit) -> Self {
        use SyntaxKind as S;
        let syntax = crate::semantics::ungrouped_expression(original);
        let children = syntax.children.as_slice();
        let source = unit.source.text();
        let kind = match syntax.kind {
            S::WithRegion => {
                let [acquisition, body] = children else {
                    unreachable!("checked scoped region")
                };
                StmtKind::WithRegion(CheckedRegion {
                    acquisition,
                    body: CheckedBlock::new(body, unit),
                })
            }
            S::MatchStatement => {
                let [scrutinee, cases @ ..] = children else {
                    unreachable!("checked match")
                };
                let mode = match scrutinee.unary_operator_text(source) {
                    Some("ref") => MatchMode::Borrow,
                    Some("move") => MatchMode::Move,
                    _ => MatchMode::Value,
                };
                let operand = if mode == MatchMode::Value {
                    scrutinee
                } else {
                    operand(scrutinee)
                };
                StmtKind::Match(CheckedMatch {
                    operand,
                    mode,
                    cases,
                    unit,
                })
            }
            S::SwitchStatement => {
                let selector = syntax.switch_selector();
                StmtKind::Switch(CheckedSwitch {
                    selector,
                    cases: &children[usize::from(selector.is_some())..],
                    unit,
                })
            }
            S::Binding => StmtKind::Bind(CheckedBinding::new(syntax, source)),
            S::Assignment => {
                let [target, value] = children else {
                    unreachable!("checked assignment")
                };
                let target = crate::semantics::ungrouped_expression(target);
                if target.kind == S::Name
                    && unit
                        .typed_bindings
                        .iter()
                        .any(|binding| binding.span == syntax.span)
                {
                    StmtKind::Bind(CheckedBinding {
                        syntax,
                        name: target,
                        initializer: Some(value),
                        declared_global: false,
                    })
                } else {
                    StmtKind::Assign {
                        place: CheckedPlace::new(target),
                        value,
                    }
                }
            }
            S::CallExpression => {
                let [callee, arguments] = children else {
                    unreachable!("checked call")
                };
                StmtKind::Call { callee, arguments }
            }
            S::InitializationExpression => StmtKind::Initialize,
            S::UnaryExpression if syntax.unary_operator_text(source) == Some("await") => {
                let value = operand(syntax);
                StmtKind::Await {
                    discarded_call: (value.kind == S::CallExpression).then_some(value.span),
                }
            }
            S::PostfixExpression => {
                let [place] = children else {
                    unreachable!("checked postfix")
                };
                let increment = source[place.span.end..syntax.span.end].trim() == "++";
                StmtKind::Postfix { place, increment }
            }
            S::IfStatement => {
                let [condition, body, clauses @ ..] = children else {
                    unreachable!("checked if")
                };
                StmtKind::If(CheckedIf {
                    condition,
                    body: CheckedBlock::new(body, unit),
                    clauses,
                    unit,
                })
            }
            S::RustBlock | S::UnsafeRustBlock => StmtKind::InlineRust {
                unsafe_block: syntax.kind == S::UnsafeRustBlock,
            },
            S::WhileStatement => {
                let [condition, body] = children else {
                    unreachable!("checked while")
                };
                StmtKind::While {
                    condition,
                    body: CheckedBlock::new(body, unit),
                }
            }
            S::ForStatement => match children {
                [target, iterable, body] => StmtKind::ForEach {
                    target: CheckedIterationTarget::new(target),
                    iterable,
                    body: CheckedBlock::new(body, unit),
                },
                [initial, condition, update, body] => StmtKind::ForClauses(CheckedForClauses {
                    initial,
                    condition,
                    update,
                    body: CheckedBlock::new(body, unit),
                }),
                _ => unreachable!("checked for"),
            },
            S::SelectStatement => StmtKind::Select(CheckedSelect {
                cases: children,
                unit,
            }),
            S::ReturnStatement => StmtKind::Return(children.first()),
            S::ThrowStatement => StmtKind::Throw(children.first()),
            S::TryStatement => {
                let [body, rest @ ..] = children else {
                    unreachable!("checked try")
                };
                let (clauses, finally) = match rest.split_last() {
                    Some((clause, catches)) if clause.kind == S::FinallyClause => {
                        (catches, Some(CheckedBlock::new(operand(clause), unit)))
                    }
                    _ => (rest, None),
                };
                StmtKind::Try(CheckedTry {
                    syntax,
                    body: CheckedBlock::new(body, unit),
                    clauses,
                    finally,
                })
            }
            S::BreakStatement => StmtKind::Break,
            S::ContinueStatement => StmtKind::Continue,
            S::FunctionDeclaration => StmtKind::LocalFunction(CheckedFunction::new(syntax, unit)),
            S::UnaryExpression => StmtKind::Discard { debug_point: true },
            S::AnonymousFunction
            | S::AppliedType
            | S::BinaryExpression
            | S::TypeMembershipExpression
            | S::MemberExpression
            | S::StaticMemberExpression
            | S::ConstructionExpression
            | S::IndexExpression
            | S::PipelineExpression
            | S::InterpolatedString
            | S::Name
            | S::Literal => StmtKind::Discard { debug_point: false },
            S::NamespaceDeclaration
            | S::ImportDeclaration
            | S::ImportSelection
            | S::ObjectImport
            | S::AssociatedTypeDeclaration
            | S::ClassDeclaration
            | S::InterfaceDeclaration
            | S::TraitDeclaration
            | S::EnumDeclaration => StmtKind::Declaration,
            S::CompilationUnit
            | S::NamespacePath
            | S::NamespaceAnchor
            | S::ImportAlias
            | S::Visibility
            | S::DeclarationQualifier
            | S::EffectClause
            | S::AnnotationApplication
            | S::ModifierApplication
            | S::FieldMetadata
            | S::FieldMetadataEntry
            | S::EnumVariant
            | S::TypeParameterList
            | S::TypeParameter
            | S::ExtendsClause
            | S::ImplementsClause
            | S::UsesClause
            | S::ParameterList
            | S::Parameter
            | S::VariadicMarker
            | S::Block
            | S::CatchClause
            | S::CatchBinding
            | S::FinallyClause
            | S::ElseClause
            | S::ForTarget
            | S::SelectCase
            | S::SwitchCase
            | S::MatchCase
            | S::MatchCatchAll
            | S::UnaryOperator
            | S::PipelineStage
            | S::PipelineOperation
            | S::ArgumentList
            | S::Argument
            | S::GroupExpression
            | S::TypeExpression
            | S::StringText
            | S::Interpolation
            | S::RenderingKey
            | S::UnionType
            | S::PrefixType
            | S::FunctionType
            | S::Error
            | S::Unsupported => {
                unreachable!(
                    "non-statement {:?} in checked executable block",
                    syntax.kind
                )
            }
        };
        Self {
            original,
            syntax,
            kind,
        }
    }

    pub(crate) fn has_debug_point(self) -> bool {
        match self.kind {
            StmtKind::Bind(_)
            | StmtKind::Assign { .. }
            | StmtKind::Call { .. }
            | StmtKind::Initialize
            | StmtKind::Await { .. }
            | StmtKind::Postfix { .. }
            | StmtKind::If(_)
            | StmtKind::While { .. }
            | StmtKind::ForEach { .. }
            | StmtKind::ForClauses(_)
            | StmtKind::Select(_)
            | StmtKind::Switch(_)
            | StmtKind::Return(_)
            | StmtKind::Throw(_)
            | StmtKind::Try(_)
            | StmtKind::Break
            | StmtKind::Continue => true,
            StmtKind::Discard { debug_point } => debug_point,
            StmtKind::WithRegion(_)
            | StmtKind::Match(_)
            | StmtKind::InlineRust { .. }
            | StmtKind::LocalFunction(_)
            | StmtKind::Declaration => false,
        }
    }

    pub(crate) fn may_fall_through(self) -> bool {
        match self.kind {
            StmtKind::Return(_) | StmtKind::Throw(_) | StmtKind::Break | StmtKind::Continue => {
                false
            }
            StmtKind::If(branch) => {
                branch.clauses.is_empty()
                    || branch.body.may_fall_through()
                    || branch.branches().any(|(_, body)| body.may_fall_through())
            }
            StmtKind::Select(select) => select.cases().any(|case| case.body.may_fall_through()),
            StmtKind::Switch(switch) => {
                !switch.cases().any(|case| case.tests.is_none())
                    || switch.cases().any(|case| case.body.may_fall_through())
            }
            StmtKind::Try(attempt) => attempt.may_fall_through(),
            StmtKind::WithRegion(_)
            | StmtKind::Match(_)
            | StmtKind::Bind(_)
            | StmtKind::Assign { .. }
            | StmtKind::Call { .. }
            | StmtKind::Initialize
            | StmtKind::Await { .. }
            | StmtKind::Postfix { .. }
            | StmtKind::InlineRust { .. }
            | StmtKind::While { .. }
            | StmtKind::ForEach { .. }
            | StmtKind::ForClauses(_)
            | StmtKind::LocalFunction(_)
            | StmtKind::Discard { .. }
            | StmtKind::Declaration => true,
        }
    }
}

fn operand(node: &SyntaxNode) -> &SyntaxNode {
    node.children.last().expect("checked operand")
}

#[derive(Clone, Copy)]
pub(crate) struct CheckedBinding<'a> {
    pub(crate) syntax: &'a SyntaxNode,
    pub(crate) name: &'a SyntaxNode,
    pub(crate) initializer: Option<&'a SyntaxNode>,
    pub(crate) declared_global: bool,
}

impl<'a> CheckedBinding<'a> {
    fn new(syntax: &'a SyntaxNode, source: &str) -> Self {
        let name_index = syntax
            .children
            .iter()
            .position(|child| child.kind == SyntaxKind::Name)
            .expect("checked binding name");
        let declared_global = syntax.children.iter().any(|child| {
            child.kind == SyntaxKind::DeclarationQualifier
                && &source[child.span.start..child.span.end] == "global"
        });
        Self {
            syntax,
            name: &syntax.children[name_index],
            initializer: binding_initializer(syntax, name_index),
            declared_global,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct CheckedPlace<'a> {
    pub(crate) syntax: &'a SyntaxNode,
    pub(crate) indexed: Option<(&'a SyntaxNode, &'a SyntaxNode)>,
}

impl<'a> CheckedPlace<'a> {
    fn new(syntax: &'a SyntaxNode) -> Self {
        let indexed = if syntax.kind == SyntaxKind::IndexExpression {
            let [receiver, index] = syntax.children.as_slice() else {
                unreachable!("checked indexed place");
            };
            Some((receiver, index))
        } else {
            None
        };
        Self { syntax, indexed }
    }
}

pub(crate) fn binding_initializer(node: &SyntaxNode, name_index: usize) -> Option<&SyntaxNode> {
    node.children
        .iter()
        .enumerate()
        .rev()
        .find(|(index, child)| {
            *index != name_index
                && !matches!(
                    child.kind,
                    SyntaxKind::TypeExpression
                        | SyntaxKind::Visibility
                        | SyntaxKind::DeclarationQualifier
                        | SyntaxKind::FieldMetadata
                )
        })
        .map(|(_, child)| child)
}

#[derive(Clone, Copy)]
pub(crate) struct CheckedRegion<'a> {
    acquisition: &'a SyntaxNode,
    pub(crate) body: CheckedBlock<'a>,
}

impl<'a> CheckedRegion<'a> {
    pub(crate) fn acquisition(self) -> CheckedStmt<'a> {
        CheckedStmt::new(self.acquisition, self.body.unit)
    }
}

#[derive(Clone, Copy)]
pub(crate) struct CheckedIf<'a> {
    pub(crate) condition: &'a SyntaxNode,
    pub(crate) body: CheckedBlock<'a>,
    clauses: &'a [SyntaxNode],
    unit: &'a SemanticUnit,
}

impl<'a> CheckedIf<'a> {
    pub(crate) fn branches(
        self,
    ) -> impl Iterator<Item = (Option<&'a SyntaxNode>, CheckedBlock<'a>)> {
        self.clauses
            .iter()
            .map(move |clause| match clause.children.as_slice() {
                [body] => (None, CheckedBlock::new(body, self.unit)),
                [condition, body] => (Some(condition), CheckedBlock::new(body, self.unit)),
                _ => unreachable!("checked else clause"),
            })
    }

    /// Omit statically false branches and turn the first statically true condition
    /// into an unconditional branch. Consumers stop at that branch.
    pub(crate) fn reachable_branches(
        self,
    ) -> impl Iterator<Item = (Option<&'a SyntaxNode>, CheckedBlock<'a>)> {
        std::iter::once((Some(self.condition), self.body))
            .chain(self.branches())
            .filter_map(move |(condition, body)| {
                match condition.and_then(|expr| crate::semantics::constant_boolean(self.unit, expr))
                {
                    Some(false) => None,
                    Some(true) => Some((None, body)),
                    None => Some((condition, body)),
                }
            })
    }
}

#[derive(Clone, Copy)]
pub(crate) enum CheckedIterationTarget<'a> {
    Value(&'a SyntaxNode),
    KeyValue(&'a SyntaxNode, &'a SyntaxNode),
}

impl<'a> CheckedIterationTarget<'a> {
    fn new(node: &'a SyntaxNode) -> Self {
        match node.children.as_slice() {
            [value] => Self::Value(value),
            [key, value] => Self::KeyValue(key, value),
            _ => unreachable!("checked iteration target"),
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct CheckedForClauses<'a> {
    initial: &'a SyntaxNode,
    pub(crate) condition: &'a SyntaxNode,
    update: &'a SyntaxNode,
    pub(crate) body: CheckedBlock<'a>,
}

impl<'a> CheckedForClauses<'a> {
    pub(crate) fn initial(self) -> CheckedStmt<'a> {
        CheckedStmt::new(self.initial, self.body.unit)
    }

    pub(crate) fn update(self) -> CheckedStmt<'a> {
        CheckedStmt::new(self.update, self.body.unit)
    }
}

#[derive(Clone, Copy)]
pub(crate) struct CheckedSelect<'a> {
    cases: &'a [SyntaxNode],
    unit: &'a SemanticUnit,
}

pub(crate) struct CheckedSelectCase<'a> {
    binding: Option<Span>,
    pub(crate) future: &'a SyntaxNode,
    pub(crate) body: CheckedBlock<'a>,
}

impl<'a> CheckedSelectCase<'a> {
    pub(crate) fn result_binding(&self) -> Option<&'a TypedBinding> {
        self.binding.map(|span| {
            self.body
                .unit
                .typed_bindings
                .iter()
                .find(|binding| binding.span == span)
                .expect("checked select result binding")
        })
    }
}

impl<'a> CheckedSelect<'a> {
    pub(crate) fn cases(
        self,
    ) -> impl ExactSizeIterator<Item = CheckedSelectCase<'a>> + DoubleEndedIterator + Clone {
        self.cases.iter().map(move |case| {
            let [header, body] = case.children.as_slice() else {
                unreachable!("checked select case")
            };
            let binding = (header.kind == SyntaxKind::Binding).then_some(header);
            let awaited = binding.map_or(header, operand);
            CheckedSelectCase {
                binding: binding.map(|header| header.span),
                future: operand(awaited),
                body: CheckedBlock::new(body, self.unit),
            }
        })
    }
}

#[derive(Clone, Copy)]
pub(crate) struct CheckedSwitch<'a> {
    pub(crate) selector: Option<&'a SyntaxNode>,
    cases: &'a [SyntaxNode],
    unit: &'a SemanticUnit,
}

pub(crate) struct CheckedSwitchCase<'a> {
    pub(crate) tests: Option<&'a [SyntaxNode]>,
    pub(crate) body: CheckedBlock<'a>,
}

impl<'a> CheckedSwitch<'a> {
    pub(crate) fn cases(self) -> impl Iterator<Item = CheckedSwitchCase<'a>> {
        self.cases.iter().map(move |case| {
            let [header, body] = case.children.as_slice() else {
                unreachable!("checked switch case")
            };
            CheckedSwitchCase {
                tests: (header.kind != SyntaxKind::MatchCatchAll)
                    .then_some(header.children.as_slice()),
                body: CheckedBlock::new(body, self.unit),
            }
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum MatchMode {
    Value,
    Borrow,
    Move,
}

#[derive(Clone, Copy)]
pub(crate) struct CheckedMatch<'a> {
    pub(crate) operand: &'a SyntaxNode,
    pub(crate) mode: MatchMode,
    cases: &'a [SyntaxNode],
    unit: &'a SemanticUnit,
}

#[derive(Clone, Copy)]
pub(crate) enum CheckedPattern<'a> {
    Default,
    None,
    Native(&'a crate::semantics::CheckedEnumArm),
    Variant {
        enum_name: &'a SyntaxNode,
        variant: &'a SyntaxNode,
    },
}

pub(crate) struct CheckedMatchCase<'a> {
    pub(crate) span: Span,
    pub(crate) pattern: CheckedPattern<'a>,
    pub(crate) payload: &'a [SyntaxNode],
    pub(crate) body: CheckedBlock<'a>,
}

impl<'a> CheckedMatch<'a> {
    pub(crate) fn cases(self) -> impl Iterator<Item = CheckedMatchCase<'a>> {
        self.cases.iter().map(move |case| {
            let (selector, payload, body) = match case.children.as_slice() {
                [selector, body] => (selector, &[][..], body),
                [selector, payload, body] => (selector, payload.children.as_slice(), body),
                _ => unreachable!("checked match case"),
            };
            let pattern = match selector.kind {
                SyntaxKind::MatchCatchAll => CheckedPattern::Default,
                SyntaxKind::Name => CheckedPattern::None,
                SyntaxKind::StaticMemberExpression => {
                    if let Some(plan) = self.unit.checked_native_enum_arms.get(&case.span) {
                        CheckedPattern::Native(plan)
                    } else {
                        let [enum_name, variant] = selector.children.as_slice() else {
                            unreachable!("checked match variant")
                        };
                        CheckedPattern::Variant { enum_name, variant }
                    }
                }
                _ => unreachable!("checked match pattern"),
            };
            CheckedMatchCase {
                span: case.span,
                pattern,
                payload,
                body: CheckedBlock::new(body, self.unit),
            }
        })
    }
}

#[derive(Clone, Copy)]
pub(crate) struct CheckedTry<'a> {
    syntax: &'a SyntaxNode,
    pub(crate) body: CheckedBlock<'a>,
    clauses: &'a [SyntaxNode],
    pub(crate) finally: Option<CheckedBlock<'a>>,
}

pub(crate) struct CheckedCatch<'a> {
    pub(crate) descriptors: &'a [SyntaxNode],
    pub(crate) alias: Option<&'a SyntaxNode>,
    pub(crate) body: CheckedBlock<'a>,
}

impl<'a> CheckedTry<'a> {
    pub(crate) fn asynchronous(self) -> bool {
        crate::syntax::contains_await(self.syntax, self.body.unit.source.text())
    }

    pub(crate) fn may_continue(self) -> bool {
        crate::semantics::statement_may_continue(self.syntax)
    }

    pub(crate) fn may_fall_through(self) -> bool {
        self.finally.is_none_or(CheckedBlock::may_fall_through)
            && (self.body.may_fall_through()
                || self.catches().any(|catch| catch.body.may_fall_through()))
    }

    pub(crate) fn catches(self) -> impl Iterator<Item = CheckedCatch<'a>> {
        self.clauses.iter().map(move |clause| {
            let [head @ .., body] = clause.children.as_slice() else {
                unreachable!("checked catch clause")
            };
            let (descriptors, alias) = match head.split_last() {
                Some((alias, descriptors)) if alias.kind == SyntaxKind::CatchBinding => {
                    (descriptors, Some(alias))
                }
                _ => (head, None),
            };
            CheckedCatch {
                descriptors,
                alias,
                body: CheckedBlock::new(body, self.body.unit),
            }
        })
    }
}
