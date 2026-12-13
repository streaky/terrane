use crate::{
    ScalarType, TypeCategory,
    checked_program::CheckedFunction,
    rust_interop::projection::ProjectedFunction,
    semantics::{
        self, ArithmeticFamily, ContextualConstant, FunctionContract, ProjectedCallSpecialization,
        SemanticPackage, SemanticUnit, ValueType, contextual_constant,
        pipelines::{PipelinePlan, pipeline_plan},
    },
    syntax::{SyntaxKind, SyntaxNode},
};

/// Borrowed operations over the checked tree. The original node is retained only
/// where backend ownership, effects, or ABI lowering still need its source identity.
pub(crate) enum CheckedExpr<'a, 'facts> {
    Pipeline {
        node: &'a SyntaxNode,
        plan: PipelinePlan,
    },
    Initialize {
        storage: &'a SyntaxNode,
        constructor: &'a SyntaxNode,
        operations: &'a [SyntaxNode],
    },
    Interpolate(&'a [SyntaxNode]),
    Literal(CheckedLiteral<'a>),
    Closure(CheckedFunction<'a>),
    Apply {
        node: &'a SyntaxNode,
        spelling: &'a str,
    },
    Rust {
        node: &'a SyntaxNode,
        unsafe_boundary: bool,
    },
    SelfDescriptor,
    Read {
        node: &'a SyntaxNode,
        name: &'a str,
    },
    Group(&'a SyntaxNode),
    Unary(UnaryExpr<'a>),
    Binary(BinaryExpr<'a>),
    Membership {
        value: &'a SyntaxNode,
        scalar: Option<ScalarType>,
        category: Option<TypeCategory>,
    },
    Member {
        node: &'a SyntaxNode,
        receiver: &'a SyntaxNode,
        name: &'a str,
    },
    StaticMember(&'a SyntaxNode),
    ConstructionDesignator(&'a SyntaxNode),
    Index(&'a SyntaxNode),
    Call(CheckedCall<'a, 'facts>),
    PostfixValue(&'a SyntaxNode),
    TypeSpelling(&'a str),
}

impl<'a, 'facts: 'a> CheckedExpr<'a, 'facts> {
    #[expect(
        clippy::too_many_lines,
        reason = "one exhaustive syntax match makes each new kind an explicit expression decision"
    )]
    pub(crate) fn new(
        node: &'a SyntaxNode,
        unit: &'facts SemanticUnit,
        package: &SemanticPackage,
    ) -> Self {
        use SyntaxKind as K;
        match node.kind {
            K::PipelineExpression => Self::Pipeline {
                node,
                plan: pipeline_plan(unit, node, &unit.typed_bindings)
                    .expect("validated pipeline contracts")
                    .expect("pipeline types are resolved before lowering"),
            },
            K::InitializationExpression => {
                let [binding, block, _] = node.children.as_slice() else {
                    unreachable!("checked initialization has a binding, block and result");
                };
                Self::Initialize {
                    storage: first(binding),
                    constructor: binding.children.last().expect("initialization constructor"),
                    operations: &block.children,
                }
            }
            K::InterpolatedString => Self::Interpolate(&node.children),
            K::Literal => Self::Literal(CheckedLiteral::new(text(unit, node))),
            K::AnonymousFunction => Self::Closure(CheckedFunction::new(node, unit)),
            K::AppliedType => Self::Apply {
                node,
                spelling: text(unit, node),
            },
            K::RustBlock | K::UnsafeRustBlock => Self::Rust {
                node,
                unsafe_boundary: node.kind == K::UnsafeRustBlock,
            },
            K::Name => match text(unit, node) {
                "self" => Self::SelfDescriptor,
                name => Self::Read { node, name },
            },
            K::GroupExpression => Self::Group(first(node)),
            K::UnaryExpression => Self::Unary(UnaryExpr::new(node, unit)),
            K::BinaryExpression => Self::Binary(BinaryExpr::new(node, unit)),
            K::TypeMembershipExpression => {
                let (value, descriptor) = pair(node);
                Self::Membership {
                    value,
                    scalar: scalar_descriptor(package, unit, descriptor),
                    category: semantics::descriptor_expression_category(package, unit, descriptor),
                }
            }
            K::MemberExpression => {
                let (receiver, member) = pair(node);
                Self::Member {
                    node,
                    receiver,
                    name: text(unit, member),
                }
            }
            K::StaticMemberExpression => Self::StaticMember(node),
            K::ConstructionExpression => Self::ConstructionDesignator(node),
            K::IndexExpression => Self::Index(node),
            K::CallExpression => Self::Call(CheckedCall::new(node, unit)),
            K::PostfixExpression => Self::PostfixValue(first(node)),
            // Type spellings can be requested by the backend's contextual paths;
            // unlike expressions, they have no runtime evaluation of children.
            K::TypeExpression | K::UnionType | K::PrefixType | K::FunctionType => {
                Self::TypeSpelling(text(unit, node).trim())
            }
            K::CompilationUnit
            | K::NamespaceDeclaration
            | K::ImportDeclaration
            | K::ImportSelection
            | K::NamespacePath
            | K::NamespaceAnchor
            | K::ObjectImport
            | K::ImportAlias
            | K::Visibility
            | K::DeclarationQualifier
            | K::EffectClause
            | K::AnnotationApplication
            | K::ModifierApplication
            | K::WithRegion
            | K::AssociatedTypeDeclaration
            | K::Binding
            | K::FieldMetadata
            | K::FieldMetadataEntry
            | K::FunctionDeclaration
            | K::ClassDeclaration
            | K::InterfaceDeclaration
            | K::TraitDeclaration
            | K::EnumDeclaration
            | K::EnumVariant
            | K::TypeParameterList
            | K::TypeParameter
            | K::ExtendsClause
            | K::ImplementsClause
            | K::UsesClause
            | K::ParameterList
            | K::Parameter
            | K::VariadicMarker
            | K::Block
            | K::ReturnStatement
            | K::ThrowStatement
            | K::TryStatement
            | K::CatchClause
            | K::CatchBinding
            | K::FinallyClause
            | K::IfStatement
            | K::ElseClause
            | K::WhileStatement
            | K::ForStatement
            | K::ForTarget
            | K::SelectStatement
            | K::SelectCase
            | K::SwitchStatement
            | K::SwitchCase
            | K::MatchStatement
            | K::MatchCase
            | K::MatchCatchAll
            | K::BreakStatement
            | K::ContinueStatement
            | K::Assignment
            | K::UnaryOperator
            | K::PipelineStage
            | K::PipelineOperation
            | K::ArgumentList
            | K::Argument
            | K::StringText
            | K::Interpolation
            | K::RenderingKey
            | K::Error
            | K::Unsupported => {
                unreachable!(
                    "non-expression {:?} at {:?} in checked expression lowering",
                    node.kind, node.span
                );
            }
        }
    }
}

/// An invocation site shared by ordinary calls and compiler-synthesized
/// interpolation callbacks. Argument order is chosen by the enclosing operation.
/// Semantic facts outlive temporary syntax used by backend-synthesized calls.
#[derive(Clone, Copy)]
pub(crate) struct CheckedCall<'a, 'facts> {
    pub(crate) node: &'a SyntaxNode,
    pub(crate) source_callee: &'a SyntaxNode,
    pub(crate) arguments: &'a SyntaxNode,
    pub(crate) is_unsafe: bool,
    pub(crate) native: Option<NativeCallSelection<'facts>>,
    pub(crate) specialization: Option<&'facts ProjectedCallSpecialization>,
}

#[derive(Clone, Copy)]
pub(crate) struct NativeCallSelection<'a> {
    pub(crate) operation: &'a ProjectedFunction,
    pub(crate) checked_contract: Option<&'a FunctionContract>,
    pub(crate) target: Option<&'a str>,
}

impl<'a, 'facts> CheckedCall<'a, 'facts> {
    pub(crate) fn new(node: &'a SyntaxNode, unit: &'facts SemanticUnit) -> Self {
        let (source_callee, arguments) = pair(node);
        let native = unit
            .checked_native_call_at(node.span)
            .map(|checked| NativeCallSelection {
                operation: checked.operation.as_ref(),
                checked_contract: checked.scalar_contract.as_ref(),
                target: checked.target_path.as_deref(),
            });
        let span = node.span;
        Self {
            node,
            source_callee,
            arguments,
            is_unsafe: crate::syntax::call_is_unsafe(node)
                || crate::syntax::call_is_unsafe(source_callee),
            native,
            specialization: unit
                .projected_call_specializations
                .get(&(span.file, span.start, span.end)),
        }
    }

    /// Returns the callable head and any source method type application. A
    /// projected call consumes the application through its native ABI instead.
    pub(crate) fn target(
        self,
        projected: bool,
        unit: &'a SemanticUnit,
        package: &'a SemanticPackage,
    ) -> CheckedCallTarget<'a> {
        use SyntaxKind as K;
        let mut application = self.source_callee;
        while matches!(application.kind, K::GroupExpression | K::TypeExpression)
            && let Some(inner) = application.children.first()
        {
            application = inner;
        }
        let source_method_application = (!projected
            && application.kind == K::AppliedType
            && application
                .children
                .first()
                .is_some_and(|base| base.kind == K::MemberExpression))
        .then_some(application);
        let mut target = self.source_callee;
        if projected || source_method_application.is_some() {
            while matches!(
                target.kind,
                K::GroupExpression | K::TypeExpression | K::AppliedType
            ) && let Some(inner) = target.children.first()
            {
                target = inner;
            }
        }
        let symbol = (target.kind == K::Name)
            .then(|| package.resolve_name_at(unit, target.span.start, text(unit, target)))
            .flatten();
        CheckedCallTarget {
            callee: target,
            source_method_application,
            named: symbol.and_then(|symbol| NamedOperation::new(&symbol.identity)),
            temporal: TemporalOperation::for_callee(
                target,
                symbol.map(semantics::Symbol::compiler_identity),
                unit,
                package,
            ),
        }
    }
}

pub(crate) struct CheckedCallTarget<'a> {
    pub(crate) callee: &'a SyntaxNode,
    pub(crate) source_method_application: Option<&'a SyntaxNode>,
    pub(crate) named: Option<NamedOperation<'a>>,
    pub(crate) temporal: Option<TemporalOperation>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum NamedOperation<'a> {
    DecodeDocument(&'a str),
    EncodeDocument,
    EmitLog(&'a str),
    LogField { secret: bool },
    LogEvent,
    LogError,
    TaskGroup,
    Channel,
}

impl<'a> NamedOperation<'a> {
    fn new(identity: &'a str) -> Option<Self> {
        Some(match identity {
            "/core/documents/json::decode-typed-json"
            | "/core/documents/yaml::decode-typed-yaml" => Self::DecodeDocument(identity),
            "/core/documents/json::encode-typed-json"
            | "/core/documents/yaml::encode-typed-yaml" => Self::EncodeDocument,
            "/core/logging::emit"
            | "/core/logging::debug"
            | "/core/logging::info"
            | "/core/logging::warning"
            | "/core/logging::error" => Self::EmitLog(identity),
            "/core/logging::field" => Self::LogField { secret: false },
            "/core/logging::secret-field" => Self::LogField { secret: true },
            "/core/logging::make-event" => Self::LogEvent,
            "/core/logging::log-error" => Self::LogError,
            "/core/async::task-group" => Self::TaskGroup,
            "/core/concurrency::channel" => Self::Channel,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TemporalOperation {
    TaskScope,
    ClockSleep,
    Wall,
    WallSeconds,
    WallNanoseconds,
    Domain,
    Monotonic,
    SleepUntil,
    Divide,
    Remainder,
}

impl TemporalOperation {
    fn for_callee(
        callee: &SyntaxNode,
        compiler_identity: Option<&str>,
        unit: &SemanticUnit,
        package: &SemanticPackage,
    ) -> Option<Self> {
        match callee.kind {
            SyntaxKind::Name => {
                let name = text(unit, callee);
                if name == "task-scope" {
                    return Some(Self::TaskScope);
                }
                Some(match compiler_identity? {
                    "intrinsic:time::time-wall" => Self::Wall,
                    "intrinsic:time::time-wall-seconds" => Self::WallSeconds,
                    "intrinsic:time::time-wall-nanoseconds" => Self::WallNanoseconds,
                    "intrinsic:time::time-domain" => Self::Domain,
                    "intrinsic:time::time-monotonic" => Self::Monotonic,
                    "intrinsic:time::time-sleep-until" => Self::SleepUntil,
                    "intrinsic:time::time-div" => Self::Divide,
                    "intrinsic:time::time-mod" => Self::Remainder,
                    _ => return None,
                })
            }
            SyntaxKind::StaticMemberExpression => {
                let (receiver, member) = pair(callee);
                (text(unit, member) == "sleep"
                    && package
                        .resolve_name_at(unit, receiver.span.start, text(unit, receiver))
                        .is_some_and(|symbol| symbol.compiler_identity() == "/core/time::clock"))
                .then_some(Self::ClockSleep)
            }
            _ => None,
        }
    }
}

fn first(node: &SyntaxNode) -> &SyntaxNode {
    node.children.first().expect("checked expression operand")
}

fn pair(node: &SyntaxNode) -> (&SyntaxNode, &SyntaxNode) {
    let [left, right] = node.children.as_slice() else {
        unreachable!("checked {:?} has two operands", node.kind);
    };
    (left, right)
}

fn text<'a>(unit: &'a SemanticUnit, node: &'a SyntaxNode) -> &'a str {
    node.name_override
        .as_deref()
        .unwrap_or_else(|| &unit.source.text()[node.span.start..node.span.end])
}

fn scalar_descriptor(
    package: &SemanticPackage,
    unit: &SemanticUnit,
    node: &SyntaxNode,
) -> Option<ScalarType> {
    semantics::descriptor_expression_type(package, unit, node).or_else(|| {
        if node.kind == SyntaxKind::TypeExpression {
            scalar_descriptor(package, unit, node.children.first()?)
        } else {
            None
        }
    })
}

#[derive(Clone, Copy)]
pub(crate) enum InterpolationPart<'a> {
    Text(&'a str),
    Value {
        operand: &'a SyntaxNode,
        key: Option<&'a SyntaxNode>,
        use_renderer: bool,
    },
}

impl<'a> InterpolationPart<'a> {
    pub(crate) fn new(node: &'a SyntaxNode, unit: &'a SemanticUnit) -> Self {
        match node.kind {
            SyntaxKind::StringText => Self::Text(text(unit, node)),
            SyntaxKind::Interpolation => Self::Value {
                operand: first(node),
                key: node.children.get(1),
                use_renderer: node.interpolation_renderer,
            },
            _ => unreachable!("checked interpolated string part"),
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct UnaryExpr<'a> {
    pub(crate) node: &'a SyntaxNode,
    pub(crate) operator: UnaryOperator,
    pub(crate) operand: &'a SyntaxNode,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum UnaryOperator {
    Borrow,
    BorrowMut,
    Share,
    Await,
    Move,
    Not,
    Negate,
    Complement,
}

impl<'a> UnaryExpr<'a> {
    pub(crate) fn new(node: &'a SyntaxNode, unit: &SemanticUnit) -> Self {
        let operator = match node.unary_operator_text(unit.source.text()) {
            Some("ref") => UnaryOperator::Borrow,
            Some("mutable ref") => UnaryOperator::BorrowMut,
            Some("shared ref") => UnaryOperator::Share,
            Some("await") => UnaryOperator::Await,
            Some("move") => UnaryOperator::Move,
            Some("not") => UnaryOperator::Not,
            Some("-") => UnaryOperator::Negate,
            Some("~") => UnaryOperator::Complement,
            _ => unreachable!("checked unary operator at {:?}", node.span),
        };
        let operand = node.children.last().expect("checked unary operand");
        let operand = if operator == UnaryOperator::Move {
            let place = semantics::ungrouped_expression(operand);
            if place.kind == SyntaxKind::Name {
                place
            } else {
                operand
            }
        } else {
            operand
        };
        Self {
            node,
            operator,
            operand,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct BinaryExpr<'a> {
    pub(crate) node: &'a SyntaxNode,
    pub(crate) left: &'a SyntaxNode,
    pub(crate) operator: BinaryOperator,
    pub(crate) right: &'a SyntaxNode,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum BinaryOperator {
    Or,
    And,
    Identity,
    Equal,
    NotEqual,
    Less,
    LessOrEqual,
    Greater,
    GreaterOrEqual,
    BitOr,
    BitXor,
    BitAnd,
    ShiftLeft,
    ShiftRight,
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
}

pub(crate) enum FixedIntegerArithmetic {
    Checked(&'static str),
    PositiveRemainder,
}

impl<'a> BinaryExpr<'a> {
    pub(crate) fn new(node: &'a SyntaxNode, unit: &SemanticUnit) -> Self {
        let (left, right) = pair(node);
        let source = unit.source.text();
        let operator = BinaryOperator::from_text(source[left.span.end..right.span.start].trim())
            .or_else(|| {
                // Wrapped operands may have comment/layout tokens between them.
                unit.tree.lexed.tokens[left.token_range.end..right.token_range.start]
                    .iter()
                    .find_map(|token| BinaryOperator::from_text(&token.text))
            })
            .expect("checked binary operator");
        Self {
            node,
            left,
            operator,
            right,
        }
    }
    /// Binary nodes have no backend-contextual type fallback (unlike names,
    /// and calls to `instance self` in inherited bodies).
    pub(crate) fn scalar_type(self, unit: &SemanticUnit) -> Option<ScalarType> {
        scalar_type_at(unit, self.node)
    }

    pub(crate) fn fixed_integer_arithmetic(
        self,
        unit: &SemanticUnit,
        scalar: ScalarType,
    ) -> Option<FixedIntegerArithmetic> {
        use BinaryOperator as Op;
        use FixedIntegerArithmetic as Fixed;
        if !scalar.conforms_to(TypeCategory::FixedInteger) {
            return None;
        }
        Some(Fixed::Checked(match self.operator {
            Op::Add => "addition",
            Op::Subtract => "subtraction",
            Op::Multiply => "multiplication",
            Op::Divide => "division",
            Op::Remainder => {
                if matches!(
                    contextual_constant(&unit.source, self.right, scalar),
                    Some(Ok(ContextualConstant::Integer(value)))
                        if value.sign() == num_bigint::Sign::Plus
                ) {
                    return Some(Fixed::PositiveRemainder);
                }
                "remainder"
            }
            operator => operator.shift_helper()?,
        }))
    }
}

pub(crate) fn scalar_type_at(unit: &SemanticUnit, node: &SyntaxNode) -> Option<ScalarType> {
    let span = node.span;
    if let Some(value_type) = unit.flow_types.get(&(span.file, span.start, span.end)) {
        return match value_type {
            ValueType::Scalar(scalar) => Some(*scalar),
            _ => None,
        };
    }
    match unit.inferred_value_type(node)? {
        ValueType::Scalar(scalar) => Some(scalar),
        _ => None,
    }
}

/// The adaptive helpers that return a Result. A named `checked` child
/// consumes that Result locally instead of propagating the error.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum AdaptiveIntegerArithmetic {
    Divide,
    Remainder,
    DivRem,
    ShiftLeft,
    ShiftRight,
}

impl AdaptiveIntegerArithmetic {
    pub(crate) fn for_family(family: ArithmeticFamily) -> Option<Self> {
        match family {
            ArithmeticFamily::Divide => Some(Self::Divide),
            ArithmeticFamily::Remainder => Some(Self::Remainder),
            ArithmeticFamily::DivRem => Some(Self::DivRem),
            ArithmeticFamily::ShiftLeft => Some(Self::ShiftLeft),
            ArithmeticFamily::ShiftRight => Some(Self::ShiftRight),
            ArithmeticFamily::Add
            | ArithmeticFamily::Subtract
            | ArithmeticFamily::Multiply
            | ArithmeticFamily::Negate => None,
        }
    }

    pub(crate) fn is_shift(self) -> bool {
        matches!(self, Self::ShiftLeft | Self::ShiftRight)
    }

    pub(crate) fn helper(self) -> &'static str {
        match self {
            Self::Divide => "euclidean_div",
            Self::Remainder => "modulo",
            Self::DivRem => "div_rem",
            Self::ShiftLeft => "shift_left",
            Self::ShiftRight => "shift_right",
        }
    }
}

impl BinaryOperator {
    fn from_text(text: &str) -> Option<Self> {
        Some(match text {
            "or" => Self::Or,
            "and" => Self::And,
            "is" => Self::Identity,
            "==" => Self::Equal,
            "!=" => Self::NotEqual,
            "<" => Self::Less,
            "<=" => Self::LessOrEqual,
            ">" => Self::Greater,
            ">=" => Self::GreaterOrEqual,
            "|" => Self::BitOr,
            "^" => Self::BitXor,
            "&" => Self::BitAnd,
            "<<" => Self::ShiftLeft,
            ">>" => Self::ShiftRight,
            "+" => Self::Add,
            "-" => Self::Subtract,
            "*" => Self::Multiply,
            "/" => Self::Divide,
            "%" => Self::Remainder,
            _ => return None,
        })
    }

    pub(crate) fn adaptive_arithmetic(self) -> Option<AdaptiveIntegerArithmetic> {
        match self {
            Self::Divide => Some(AdaptiveIntegerArithmetic::Divide),
            Self::Remainder => Some(AdaptiveIntegerArithmetic::Remainder),
            Self::ShiftLeft => Some(AdaptiveIntegerArithmetic::ShiftLeft),
            Self::ShiftRight => Some(AdaptiveIntegerArithmetic::ShiftRight),
            _ => None,
        }
    }

    pub(crate) fn shift_helper(self) -> Option<&'static str> {
        match self {
            Self::ShiftLeft => Some("shift_left"),
            Self::ShiftRight => Some("shift_right"),
            _ => None,
        }
    }

    pub(crate) fn is_comparison(self) -> bool {
        matches!(
            self,
            Self::Equal
                | Self::NotEqual
                | Self::Less
                | Self::LessOrEqual
                | Self::Greater
                | Self::GreaterOrEqual
        )
    }
}

#[derive(Clone, Copy)]
pub(crate) enum CheckedLiteral<'a> {
    Boolean(bool),
    Bytes(&'a str),
    Integer(&'a str),
    Float(&'a str),
    String(&'a str),
    TailString(&'a str),
    BlockString(&'a str),
    VerbatimString(&'a str),
}

impl<'a> CheckedLiteral<'a> {
    pub(crate) fn new(text: &'a str) -> Self {
        let text = text.trim();
        match text {
            "true" => Self::Boolean(true),
            "false" => Self::Boolean(false),
            _ => {
                if let Some(bytes) = text
                    .strip_prefix("b'")
                    .and_then(|text| text.strip_suffix('\''))
                {
                    Self::Bytes(bytes)
                } else if let Some(block) = text.strip_prefix(">>") {
                    Self::BlockString(block)
                } else if let Some(tail) = text.strip_prefix('>') {
                    Self::TailString(tail)
                } else if text.len() >= 2
                    && ((text.starts_with('\'') && text.ends_with('\''))
                        || (text.starts_with('"') && text.ends_with('"')))
                {
                    Self::String(text)
                } else if integer_spelling(text) {
                    Self::Integer(text)
                } else if text.as_bytes().first().is_some_and(u8::is_ascii_digit) {
                    Self::Float(text)
                } else {
                    Self::VerbatimString(text)
                }
            }
        }
    }
}

fn integer_spelling(text: &str) -> bool {
    let (radix, digits) =
        if let Some(digits) = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
            (16, digits)
        } else if let Some(digits) = text.strip_prefix("0o").or_else(|| text.strip_prefix("0O")) {
            (8, digits)
        } else if let Some(digits) = text.strip_prefix("0b").or_else(|| text.strip_prefix("0B")) {
            (2, digits)
        } else {
            (10, text)
        };
    let mut digits = digits.chars().filter(|character| *character != '_');
    digits.next().is_some_and(|digit| digit.is_digit(radix))
        && digits.all(|digit| digit.is_digit(radix))
}
