use crate::{Span, tokens::LexedSource};

/// Complete compiler-owned inventory of Terrane language keywords.
///
/// The list is sorted so keyword checks do not require allocation.
pub const KEYWORDS: &[&str] = &[
    "a",
    "and",
    "as",
    "async",
    "await",
    "break",
    "case",
    "catch",
    "class",
    "constant",
    "construct",
    "continue",
    "destruct",
    "else",
    "extends",
    "false",
    "finally",
    "for",
    "from",
    "function",
    "global",
    "goto",
    "if",
    "implements",
    "import",
    "in",
    "instance",
    "interface",
    "is",
    "label",
    "match",
    "move",
    "mutable",
    "namespace",
    "not",
    "of",
    "or",
    "private",
    "protected",
    "public",
    "ref",
    "return",
    "rust",
    "select",
    "self",
    "shared",
    "static",
    "switch",
    "this",
    "throw",
    "throws",
    "to",
    "trait",
    "true",
    "try",
    "unsafe",
    "use",
    "uses",
    "when",
    "while",
    "with",
    "yield",
];

/// Returns whether `text` is reserved by Terrane syntax.
#[must_use]
pub fn is_keyword(text: &str) -> bool {
    KEYWORDS.binary_search(&text).is_ok()
}

/// Complete set of names forbidden in ordinary declaration-name slots.
pub const RESERVED_DECLARATION_NAMES: &[&str] = &["function", "instance", "self", "this"];

/// Returns whether `text` is forbidden in an ordinary declaration-name slot.
#[must_use]
pub fn is_reserved_declaration_name(text: &str) -> bool {
    RESERVED_DECLARATION_NAMES.binary_search(&text).is_ok()
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SyntaxKind {
    CompilationUnit,
    NamespaceDeclaration,
    ImportDeclaration,
    ImportSelection,
    NamespacePath,
    NamespaceAnchor,
    ObjectImport,
    ImportAlias,
    Visibility,
    DeclarationQualifier,
    EffectClause,
    AnnotationApplication,
    ModifierApplication,
    WithRegion,
    AssociatedTypeDeclaration,
    Binding,
    FieldMetadata,
    FieldMetadataEntry,
    FunctionDeclaration,
    ClassDeclaration,
    InterfaceDeclaration,
    TraitDeclaration,
    EnumDeclaration,
    EnumVariant,
    TypeParameterList,
    TypeParameter,
    ExtendsClause,
    ImplementsClause,
    UsesClause,
    ParameterList,
    Parameter,
    VariadicMarker,
    Block,
    AnonymousFunction,
    ReturnStatement,
    ThrowStatement,
    TryStatement,
    CatchClause,
    CatchBinding,
    FinallyClause,
    IfStatement,
    ElseClause,
    WhileStatement,
    ForStatement,
    ForTarget,
    SelectStatement,
    SelectCase,
    SwitchStatement,
    SwitchCase,
    MatchStatement,
    MatchCase,
    MatchCatchAll,
    BreakStatement,
    ContinueStatement,
    Assignment,
    BinaryExpression,
    TypeMembershipExpression,
    UnaryExpression,
    UnaryOperator,
    PostfixExpression,
    MemberExpression,
    StaticMemberExpression,
    ConstructionExpression,
    InitializationExpression,
    IndexExpression,
    PipelineExpression,
    PipelineStage,
    PipelineOperation,
    CallExpression,
    ArgumentList,
    Argument,
    GroupExpression,
    TypeExpression,
    InterpolatedString,
    StringText,
    Interpolation,
    RenderingKey,
    Name,
    Literal,
    UnionType,
    PrefixType,
    AppliedType,
    FunctionType,
    Error,
    RustBlock,
    UnsafeRustBlock,
    Unsupported,
}

impl SyntaxKind {
    /// Stable child-role label used by compiler-owned syntax projections.
    #[must_use]
    pub fn child_field(self, index: usize, child: Self) -> &'static str {
        if child == Self::Name
            && matches!(
                self,
                Self::Binding
                    | Self::FunctionDeclaration
                    | Self::ClassDeclaration
                    | Self::InterfaceDeclaration
                    | Self::TraitDeclaration
                    | Self::EnumDeclaration
                    | Self::EnumVariant
                    | Self::TypeParameter
            )
        {
            return match self {
                Self::TypeParameter => "parameter-name",
                Self::EnumVariant => "variant-name",
                _ => "name",
            };
        }
        match (self, child, index) {
            (Self::InterpolatedString, Self::StringText, _) => "text",
            (Self::InterpolatedString, Self::Interpolation, _) => "interpolation",
            (Self::Interpolation, Self::RenderingKey, _) => "rendering-key",
            (Self::Interpolation, _, 0) => "expression",
            (_, Self::AnnotationApplication, _) => "annotation",
            (_, Self::ModifierApplication, _) => "modifier",
            (Self::ModifierApplication, Self::Name, _) => "modifier-type",
            (Self::ModifierApplication | Self::AnnotationApplication, Self::ArgumentList, _)
            | (Self::CallExpression, _, 1) => "arguments",
            (Self::WithRegion, _, 0) => "acquisition",
            (Self::InitializationExpression, _, 0) => "construction",
            (Self::InitializationExpression, _, 1) => "initialization",
            (Self::InitializationExpression, _, 2) => "result",
            (Self::AnnotationApplication, Self::Name, _) => "annotation-type",
            (Self::TypeParameterList, Self::TypeParameter, _) => "parameter",
            (Self::TypeParameter, Self::TypeExpression, _) => "bound",
            (Self::EnumDeclaration, Self::Block, _) => "variants",
            (Self::EnumVariant, Self::ParameterList, _) => "payload",
            (Self::SwitchStatement, Self::SwitchCase, _) => "case",
            (Self::SwitchStatement, _, 0) => "selector",
            (Self::SwitchCase, Self::ArgumentList, 0) => "conditions",
            (Self::SwitchCase, Self::MatchCatchAll, 0) => "default",
            (Self::MatchStatement, _, 0) => "scrutinee",
            (Self::MatchStatement, Self::MatchCase, _) => "case",
            (Self::MatchCase, Self::ParameterList, _) => "bindings",
            (
                Self::MatchCase,
                Self::StaticMemberExpression | Self::Name | Self::MatchCatchAll,
                0,
            ) => "variant",
            (Self::AssociatedTypeDeclaration, Self::Name, _) => "associated-name",
            (Self::AssociatedTypeDeclaration, Self::TypeExpression, _) => "associated-binding",
            (Self::Binding, Self::TypeExpression, _) => "type",
            (Self::Binding, _, _)
            | (Self::Assignment, _, 1)
            | (Self::ReturnStatement | Self::ThrowStatement, _, 0) => "value",
            (Self::FunctionDeclaration, Self::TypeExpression, _) => "return-type",
            (
                Self::FunctionDeclaration
                | Self::ClassDeclaration
                | Self::InterfaceDeclaration
                | Self::EnumDeclaration,
                Self::TypeParameterList,
                _,
            ) => "type-parameters",
            (Self::FunctionDeclaration, Self::EffectClause, _) => "effects",
            (Self::FunctionDeclaration, Self::DeclarationQualifier, _) => "qualifier",
            (Self::Assignment, _, 0) => "target",
            (Self::CallExpression, _, 0) => "callee",
            (Self::MemberExpression | Self::StaticMemberExpression, _, 0) => "receiver",
            (Self::MemberExpression | Self::StaticMemberExpression, _, 1) => "member",
            (Self::IfStatement | Self::WhileStatement, _, 0) => "condition",
            (
                Self::FunctionDeclaration
                | Self::IfStatement
                | Self::WhileStatement
                | Self::WithRegion
                | Self::SwitchCase,
                Self::Block,
                _,
            ) => "body",
            (Self::CompilationUnit | Self::Block, _, _) => "item",
            _ => "child",
        }
    }
}

/// Whether this subtree contains an explicit unary `await`.
#[must_use]
pub(crate) fn contains_await(node: &SyntaxNode, source: &str) -> bool {
    (node.kind == SyntaxKind::UnaryExpression && node.unary_operator_text(source) == Some("await"))
        || node
            .children
            .iter()
            .any(|child| contains_await(child, source))
}

/// The shared support-selection and lowering boundary for awaited finalization.
#[must_use]
pub(crate) fn try_needs_cancellation_aware_finally(node: &SyntaxNode, source: &str) -> bool {
    node.kind == SyntaxKind::TryStatement
        && node
            .children
            .iter()
            .any(|child| child.kind == SyntaxKind::FinallyClause)
        && contains_await(node, source)
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Documentation {
    pub(crate) text: String,
    pub(crate) body_span: Span,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SyntaxNode {
    pub kind: SyntaxKind,
    pub span: Span,
    pub token_range: std::ops::Range<usize>,
    pub children: Vec<SyntaxNode>,
    /// Metadata syntax is separate from executable declaration children.
    pub annotation_applications: Vec<SyntaxNode>,
    /// Declaration realization/region requests; never runtime expressions.
    pub modifier_applications: Vec<SyntaxNode>,
    pub(crate) documentation: Option<Box<Documentation>>,
    pub(crate) is_unsafe_call: bool,
    /// Semantic normalization selected an explicit interpolation rendering call.
    pub(crate) interpolation_renderer: bool,
    /// Compiler-authored receiver names retain each operation's own source span.
    pub(crate) name_override: Option<String>,
}

impl SyntaxNode {
    pub(crate) fn new(
        kind: SyntaxKind,
        span: Span,
        token_range: std::ops::Range<usize>,
        children: Vec<Self>,
    ) -> Self {
        Self {
            kind,
            span,
            token_range,
            children,
            annotation_applications: Vec::new(),
            modifier_applications: Vec::new(),
            documentation: None,
            is_unsafe_call: false,
            interpolation_renderer: false,
            name_override: None,
        }
    }

    /// Canonical unary spelling without allocating for multi-word reference operators.
    pub(crate) fn unary_operator_text<'a>(&self, source: &'a str) -> Option<&'a str> {
        let operator = self
            .children
            .iter()
            .find(|child| child.kind == SyntaxKind::UnaryOperator)?;
        let mut words = source[operator.span.start..operator.span.end].split_whitespace();
        let first = words.next()?;
        match (first, words.next(), words.next()) {
            ("mutable", Some("ref"), None) => Some("mutable ref"),
            ("shared", Some("ref"), None) => Some("shared ref"),
            (_, None, None) => Some(first),
            _ => None,
        }
    }

    /// Commas owned directly by this argument list, excluding nested argument
    /// expressions. Ownership comes from parser ranges, never inferred columns.
    pub fn argument_separators<'a>(
        &'a self,
        lexed: &'a LexedSource,
    ) -> impl Iterator<Item = Span> + 'a {
        let start = self.token_range.start;
        let mut arguments = self.children.iter().peekable();
        lexed
            .tokens
            .get(self.token_range.clone())
            .into_iter()
            .flatten()
            .enumerate()
            .filter_map(move |(offset, token)| {
                if self.kind != SyntaxKind::ArgumentList
                    || token.kind != crate::tokens::TokenKind::Comma
                {
                    return None;
                }
                let index = start + offset;
                while arguments
                    .peek()
                    .is_some_and(|argument| argument.token_range.end <= index)
                {
                    arguments.next();
                }
                if arguments
                    .peek()
                    .is_some_and(|argument| argument.token_range.contains(&index))
                {
                    None
                } else {
                    Some(token.span)
                }
            })
    }

    pub(crate) fn has_line_leading_text_comparison(&self, source: &str) -> bool {
        if self.kind == SyntaxKind::BinaryExpression
            && let [left, right] = self.children.as_slice()
            && let Some(gap) = source.get(left.span.end..right.span.start)
            && gap.trim() == ">"
            && let Some(relative) = gap.find('>')
        {
            let operator = left.span.end + relative;
            let line = source[..operator].rfind('\n').map_or(0, |index| index + 1);
            if source[line..operator]
                .bytes()
                .all(|byte| matches!(byte, b' ' | b'\t'))
            {
                return true;
            }
        }
        matches!(
            self.kind,
            SyntaxKind::Argument | SyntaxKind::GroupExpression
        ) && self
            .children
            .last()
            .is_some_and(|child| child.has_line_leading_text_comparison(source))
    }

    /// The written place, never a name found in the assignment's value.
    pub(crate) fn assignment_target(&self) -> Option<&Self> {
        match self.kind {
            SyntaxKind::Assignment => {
                let mut target = self.children.first()?;
                while target.kind == SyntaxKind::GroupExpression {
                    target = target.children.first()?;
                }
                Some(target)
            }
            SyntaxKind::Binding => self
                .children
                .iter()
                .find(|child| child.kind == SyntaxKind::Name),
            _ => None,
        }
    }

    pub(crate) fn type_designator_head(&self) -> Option<&Self> {
        let mut node = self;
        while matches!(
            node.kind,
            SyntaxKind::GroupExpression | SyntaxKind::TypeExpression | SyntaxKind::AppliedType
        ) {
            node = node.children.first()?;
        }
        Some(node)
    }

    pub(crate) fn switch_selector(&self) -> Option<&SyntaxNode> {
        if self.kind != SyntaxKind::SwitchStatement {
            return None;
        }
        self.children
            .first()
            .filter(|child| child.kind != SyntaxKind::SwitchCase)
    }

    pub(crate) fn switch_cases(&self) -> impl Iterator<Item = &SyntaxNode> + Clone {
        self.children
            .iter()
            .filter(|child| child.kind == SyntaxKind::SwitchCase)
    }

    pub(crate) fn switch_has_default(&self) -> bool {
        self.switch_cases().any(|case| {
            case.children
                .first()
                .is_some_and(|header| header.kind == SyntaxKind::MatchCatchAll)
        })
    }

    pub fn annotations(&self) -> impl Iterator<Item = &SyntaxNode> {
        self.annotation_applications.iter()
    }

    /// All syntax children, including non-executable metadata applications.
    pub fn syntax_children(&self) -> impl Iterator<Item = &SyntaxNode> + Clone {
        self.children
            .iter()
            .chain(self.annotation_applications.iter())
            .chain(self.modifier_applications.iter())
    }

    #[must_use]
    pub fn documentation(&self) -> Option<&str> {
        self.documentation.as_ref().map(|doc| doc.text.as_str())
    }

    /// The raw body in the source, excluding the documentation delimiters.
    #[must_use]
    pub fn documentation_span(&self) -> Option<Span> {
        self.documentation.as_ref().map(|doc| doc.body_span)
    }
}

/// Returns whether the parser marked this node as an unsafe call or its callee.
#[must_use]
pub(crate) fn call_is_unsafe(node: &SyntaxNode) -> bool {
    node.is_unsafe_call
}

#[derive(Clone, Debug)]
pub struct SyntaxTree {
    pub lexed: LexedSource,
    pub root: SyntaxNode,
}

impl SyntaxTree {
    /// Produces a deterministic structural, token, trivia, and byte-span representation for parser goldens.
    #[must_use]
    pub fn normalized(&self) -> String {
        use std::fmt::Write as _;
        let mut output = String::new();
        Self::write_node(&self.root, 0, &mut output);
        output.push_str("tokens\n");
        for token in &self.lexed.tokens {
            let _ = writeln!(
                output,
                "  {:?} {}..{} {:?}",
                token.kind, token.span.start, token.span.end, token.text
            );
        }
        output.push_str("trivia\n");
        for trivia in &self.lexed.trivia {
            let _ = writeln!(
                output,
                "  {:?} {}..{} {:?}",
                trivia.kind, trivia.span.start, trivia.span.end, trivia.text
            );
        }
        output
    }

    fn write_node(node: &SyntaxNode, depth: usize, output: &mut String) {
        use std::fmt::Write as _;
        let _ = writeln!(
            output,
            "{}{:?} {}..{}",
            "  ".repeat(depth),
            node.kind,
            node.span.start,
            node.span.end
        );
        for child in node.syntax_children() {
            Self::write_node(child, depth + 1, output);
        }
    }
}
