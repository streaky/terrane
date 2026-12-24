use crate::Span;
use terrane_lexer::tokens::{LexedSource, TokenKind};

pub use terrane_lexer::{KEYWORDS, is_keyword};

/// Complete set of names forbidden in ordinary declaration-name slots.
pub const RESERVED_DECLARATION_NAMES: &[&str] = &["function", "instance", "self", "this"];

/// Returns whether `text` is forbidden in an ordinary declaration-name slot.
#[must_use]
pub fn is_reserved_declaration_name(text: &str) -> bool {
    RESERVED_DECLARATION_NAMES.binary_search(&text).is_ok()
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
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
                if self.kind != SyntaxKind::ArgumentList || token.kind != TokenKind::Comma {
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

    /// Statements in a block have disjoint, ordered source ranges. Elsewhere
    /// retain the normal search order (wrappers can share their child's span).
    pub(crate) fn span_candidates(&self, span: Span) -> &[Self] {
        if self.kind != SyntaxKind::Block || span.start == span.end {
            return &self.children;
        }
        let index = self
            .children
            .partition_point(|child| child.span.end <= span.start);
        self.children.get(index..=index).unwrap_or_default()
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

/// Only successful, pre-normalization parses are portable. Directory namespace
/// checks, script mode and semantic indexes are applied afresh by the caller.
pub(crate) mod snapshot {
    use std::io::Read as _;
    use std::ops::Range;
    use std::path::Path;
    use std::sync::Arc;

    use serde::{Deserialize, Serialize};
    use sha2::{Digest, Sha256};
    use terrane_lexer::tokens::{Attachment, Token, Trivia, TriviaKind};

    use super::{Documentation, LexedSource, Span, SyntaxKind, SyntaxNode, SyntaxTree, TokenKind};
    use crate::SourceFile;

    mod structure;

    // Don't spend another file lock, read and write on tiny inputs. Limit both
    // individual entries and recursion independently of the shared cache GC.
    const MIN_SOURCE: usize = 8 * 1024;
    const MAX_ENTRY: usize = 16 * 1024 * 1024;
    const MAX_DEPTH: usize = 96;

    pub(crate) fn parse<E>(
        source: &SourceFile,
        canonical: Option<&Path>,
        captured: Option<&Arc<SyntaxTree>>,
        parse: impl FnOnce() -> Result<SyntaxTree, E>,
    ) -> Result<Arc<SyntaxTree>, E> {
        let prepare = || captured.map_or_else(|| parse().map(Arc::new), |tree| Ok(tree.clone()));
        let Some(canonical) =
            canonical.filter(|_| (MIN_SOURCE..=MAX_ENTRY).contains(&source.text().len()))
        else {
            return prepare();
        };
        let mut key = crate::cache_io::HashWriter::new();
        key.part(crate::cache_identity::COMPILER.as_bytes());
        key.part(source.text().as_bytes());
        let key = key.finish_hex();
        crate::check_batch::source_snapshot(
            canonical,
            "syntax.bin",
            |path| {
                let mut file = std::fs::File::open(path).ok()?;
                let mut header = [0; 64];
                file.read_exact(&mut header).ok()?;
                if header != key.as_bytes() {
                    return None;
                }
                // The editor already parsed these exact bytes at this file ID.
                // No cached payload is consumed, so don't decode another tree.
                if let Some(tree) = captured {
                    return Some(Ok(tree.clone()));
                }
                let len = usize::try_from(file.metadata().ok()?.len()).ok()?;
                if len > MAX_ENTRY {
                    return None;
                }
                let expected = len.checked_sub(header.len())?;
                let mut payload = Vec::with_capacity(expected);
                file.take((expected + 1) as u64)
                    .read_to_end(&mut payload)
                    .ok()?;
                if payload.len() != expected {
                    return None;
                }
                let (data, checksum) = payload.split_at_checked(payload.len().checked_sub(32)?)?;
                if Sha256::digest(data)[..] != *checksum {
                    return None;
                }
                let tree = decode(source, data)?;
                crate::compilation_progress::note("reusing file syntax", source.path().display());
                Some(Ok(Arc::new(tree)))
            },
            |path| {
                let tree = prepare()?;
                if let Some(path) = path
                    && let Some(bytes) = encode(&key, &tree)
                {
                    crate::cache_io::atomic_write(path, &bytes);
                }
                Ok(tree)
            },
        )
    }

    // Flat records avoid recursive serde deserialization and composing IDs
    // into the cache. Tokens and trivia refer to the already validated text;
    // don't duplicate it in each token and again in the logical line table.
    #[derive(Serialize, Deserialize)]
    struct Node<'a> {
        kind: SyntaxKind,
        span: Range<usize>,
        tokens: Range<usize>,
        children: usize,
        annotations: usize,
        modifiers: usize,
        #[serde(borrow)]
        documentation: Option<(&'a str, Range<usize>)>,
        unsafe_call: bool,
        name_override: Option<&'a str>,
    }

    fn offsets(span: Span) -> Range<usize> {
        span.start..span.end
    }

    fn encode_node(node: &SyntaxNode, mut bytes: Vec<u8>, depth: usize) -> Option<Vec<u8>> {
        if depth >= MAX_DEPTH || bytes.len() > MAX_ENTRY || node.interpolation_renderer {
            return None;
        }
        let record = Node {
            kind: node.kind,
            span: offsets(node.span),
            tokens: node.token_range.clone(),
            children: node.children.len(),
            annotations: node.annotation_applications.len(),
            modifiers: node.modifier_applications.len(),
            documentation: node
                .documentation
                .as_ref()
                .map(|doc| (doc.text.as_str(), offsets(doc.body_span))),
            unsafe_call: node.is_unsafe_call,
            name_override: node.name_override.as_deref(),
        };
        bytes = postcard::to_extend(&record, bytes).ok()?;
        for child in node
            .children
            .iter()
            .chain(&node.annotation_applications)
            .chain(&node.modifier_applications)
        {
            bytes = encode_node(child, bytes, depth + 1)?;
        }
        Some(bytes)
    }

    fn encode(key: &str, tree: &SyntaxTree) -> Option<Vec<u8>> {
        let lexed = &tree.lexed;
        let counts = (lexed.tokens.len(), lexed.trivia.len());
        let mut bytes = postcard::to_extend(&counts, key.as_bytes().to_vec()).ok()?;
        for token in &lexed.tokens {
            bytes =
                postcard::to_extend(&(token.kind, offsets(token.span), token.attachment), bytes)
                    .ok()?;
        }
        for item in &lexed.trivia {
            bytes = postcard::to_extend(&(item.kind, offsets(item.span)), bytes).ok()?;
        }
        bytes = encode_node(&tree.root, bytes, 0)?;
        if bytes.len() + 32 > MAX_ENTRY {
            return None;
        }
        let digest = Sha256::digest(&bytes[key.len()..]);
        bytes.extend_from_slice(&digest);
        Some(bytes)
    }

    fn take<'a, T: Deserialize<'a>>(bytes: &mut &'a [u8]) -> Option<T> {
        let (item, rest) = postcard::take_from_bytes(bytes).ok()?;
        *bytes = rest;
        Some(item)
    }

    fn span(source: &SourceFile, offsets: Range<usize>) -> Option<Span> {
        source.text().get(offsets.clone())?;
        Some(Span::new(source.id(), offsets.start, offsets.end))
    }

    fn decode_node(
        source: &SourceFile,
        bytes: &mut &[u8],
        tokens: &[Token],
        parent: Option<SyntaxKind>,
        depth: usize,
        remaining_nodes: &mut usize,
    ) -> Option<SyntaxNode> {
        if depth >= MAX_DEPTH {
            return None;
        }
        let record: Node<'_> = take(bytes)?;
        // The parser stops before EOF. Empty lists use the following token's
        // start, so even their start index must be addressable.
        if record.tokens.start > record.tokens.end || record.tokens.end >= tokens.len() {
            return None;
        }
        let mut children = |count| {
            // Charge the full sibling group before descending into the first
            // child, so malformed nested counts can't reserve the budget twice.
            *remaining_nodes = remaining_nodes.checked_sub(count)?;
            let mut nodes = Vec::with_capacity(count);
            for _ in 0..count {
                nodes.push(decode_node(
                    source,
                    bytes,
                    tokens,
                    Some(record.kind),
                    depth + 1,
                    remaining_nodes,
                )?);
            }
            Some(nodes)
        };
        let mut node = SyntaxNode::new(
            record.kind,
            span(source, record.span)?,
            record.tokens,
            children(record.children)?,
        );
        node.annotation_applications = children(record.annotations)?;
        node.modifier_applications = children(record.modifiers)?;
        if let Some((text, range)) = record.documentation {
            node.documentation = Some(Box::new(Documentation {
                text: text.to_owned(),
                body_span: span(source, range)?,
            }));
        }
        node.is_unsafe_call = record.unsafe_call;
        node.name_override = record.name_override.map(str::to_owned);
        structure::valid(&node, parent, tokens).then_some(node)
    }

    fn decode(source: &SourceFile, mut bytes: &[u8]) -> Option<SyntaxTree> {
        let (token_count, trivia_count): (usize, usize) = take(&mut bytes)?;
        if token_count > bytes.len() / 4 || trivia_count > bytes.len() / 3 {
            return None;
        }
        let text = source.text();
        // Trivia can overlap layout tokens. Bound the cumulative expansion
        // even if a malformed entry repeats the same large slice many times.
        let mut remaining_text = text.len() * 2;
        let mut lexeme = |range: Range<usize>| {
            let value = text.get(range.clone())?;
            remaining_text = remaining_text.checked_sub(value.len())?;
            Some((
                Span::new(source.id(), range.start, range.end),
                value.to_owned(),
            ))
        };
        let mut tokens = Vec::with_capacity(token_count);
        let mut previous_end = 0;
        for index in 0..token_count {
            let (kind, range, attachment): (TokenKind, Range<usize>, Attachment) =
                take(&mut bytes)?;
            if range.start < previous_end
                || kind == TokenKind::DocumentationRecovery
                || (kind == TokenKind::Eof) != (index + 1 == token_count)
                || kind == TokenKind::Eof && range != (text.len()..text.len())
            {
                return None;
            }
            previous_end = range.end;
            let (span, text) = lexeme(range)?;
            tokens.push(Token {
                kind,
                span,
                text,
                attachment,
            });
        }
        if tokens.is_empty() {
            return None;
        }
        let mut trivia = Vec::with_capacity(trivia_count);
        for _ in 0..trivia_count {
            let (kind, range): (TriviaKind, Range<usize>) = take(&mut bytes)?;
            let (span, text) = lexeme(range)?;
            trivia.push(Trivia { kind, span, text });
        }
        // Every node needs at least the kind, four range endpoints, three
        // counts and three option/flag bytes.
        let mut remaining_nodes = bytes.len() / 11;
        let root = decode_node(source, &mut bytes, &tokens, None, 0, &mut remaining_nodes)?;
        if !bytes.is_empty()
            || root.kind != SyntaxKind::CompilationUnit
            || root.token_range != (0..token_count - 1)
        {
            return None;
        }
        let mut offset = 0;
        let logical_lines = text
            .split_inclusive('\n')
            .map(|raw| {
                let start = offset;
                offset += raw.len();
                (start, raw.trim_end_matches(['\n', '\r']).to_owned())
            })
            .collect();
        Some(SyntaxTree {
            lexed: LexedSource {
                tokens,
                trivia,
                logical_lines,
            },
            root,
        })
    }

    #[test]
    fn malformed_call_is_reparsed_and_replaced() {
        use crate::shared_cache::{self, Kind};
        use std::fs;

        if crate::private_cache::run() {
            return;
        }
        let scratch = crate::native_hydration::Scratch::create(&std::env::temp_dir()).unwrap();
        let path = scratch.path().join("call.trn");
        // Switch headers contain expressions rather than Argument wrappers;
        // structured initialization shares tokens with its synthetic binding.
        // Both must remain eligible for the repaired warm hit.
        let text = format!(
            "# {}\nprint; 42\nswitch 1\n    case 1, 2\n        instance item; {{ value = 5 }}\nglobal int = 0\nglobal++\n",
            "x".repeat(MIN_SOURCE)
        );
        fs::write(&path, &text).unwrap();
        let source = SourceFile::new(1, path.clone(), text);
        let fresh = || {
            let parsed = crate::parser::parse(&source, crate::lexer::lex(&source)?);
            if parsed.diagnostics.is_empty() {
                Ok(parsed.tree)
            } else {
                Err(parsed.diagnostics)
            }
        };
        let expected = parse(&source, Some(&path), None, fresh).unwrap();
        let slot = path.as_os_str().as_encoded_bytes();
        {
            let writer = shared_cache::lock(Kind::Source, slot).unwrap();
            let file = writer.path().join("syntax.bin");
            let original = fs::read(&file).unwrap();
            let key = std::str::from_utf8(&original[..64]).unwrap();
            let mut broken = (*expected).clone();
            let call = &mut broken.root.children[0];
            assert_eq!(call.kind, SyntaxKind::CallExpression);
            assert_eq!(call.children.pop().unwrap().kind, SyntaxKind::ArgumentList);
            // Use the real encoder: counts, ranges, framing and checksum all
            // agree, but semantic call checking cannot index the arguments.
            fs::write(&file, encode(key, &broken).unwrap()).unwrap();
        }
        let recovered = parse(&source, Some(&path), None, fresh).unwrap();
        assert_eq!(recovered.root, expected.root);
        let warm = parse(&source, Some(&path), None, || {
            Err("expected repaired entry")
        })
        .unwrap();
        assert_eq!(warm.root, expected.root);
    }
}
