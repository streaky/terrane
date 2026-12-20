//! Shape of successful parser output, not a second parser. Check the slots
//! consumers index (including metadata), without inferring declarations, parsing
//! operators or deciding whether a particular program is legal. A mismatch is
//! always a miss; only the parser can produce diagnostics or publish a tree.

use super::{SyntaxKind, SyntaxNode, Token, TokenKind};
use SyntaxKind::{
    AnnotationApplication, AnonymousFunction, AppliedType, Argument, ArgumentList, Assignment,
    AssociatedTypeDeclaration, BinaryExpression, Binding, Block, BreakStatement, CallExpression,
    CatchBinding, CatchClause, ClassDeclaration, CompilationUnit, ConstructionExpression,
    ContinueStatement, DeclarationQualifier, EffectClause, ElseClause, EnumDeclaration,
    EnumVariant, Error, ExtendsClause, FieldMetadata, FieldMetadataEntry, FinallyClause,
    ForStatement, ForTarget, FunctionDeclaration, FunctionType, GroupExpression, IfStatement,
    ImplementsClause, ImportAlias, ImportDeclaration, ImportSelection, IndexExpression,
    InitializationExpression, InterfaceDeclaration, InterpolatedString, Interpolation, Literal,
    MatchCase, MatchCatchAll, MatchStatement, MemberExpression, ModifierApplication, Name,
    NamespaceAnchor, NamespaceDeclaration, NamespacePath, ObjectImport, Parameter, ParameterList,
    PipelineExpression, PipelineOperation, PipelineStage, PostfixExpression, PrefixType,
    RenderingKey, ReturnStatement, RustBlock, SelectCase, SelectStatement, StaticMemberExpression,
    StringText, SwitchCase, SwitchStatement, ThrowStatement, TraitDeclaration, TryStatement,
    TypeExpression, TypeMembershipExpression, TypeParameter, TypeParameterList, UnaryExpression,
    UnaryOperator, UnionType, UnsafeRustBlock, Unsupported, UsesClause, VariadicMarker, Visibility,
    WhileStatement, WithRegion,
};

fn expression(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        Name | Literal
            | InterpolatedString
            | AnonymousFunction
            | BinaryExpression
            | TypeMembershipExpression
            | UnaryExpression
            | PostfixExpression
            | MemberExpression
            | StaticMemberExpression
            | ConstructionExpression
            | InitializationExpression
            | IndexExpression
            | CallExpression
            | GroupExpression
            | AppliedType
            | RustBlock
            | UnsafeRustBlock
    )
}

fn type_atom(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        Name | GroupExpression | AppliedType | PrefixType | FunctionType
    )
}

fn statement(kind: SyntaxKind) -> bool {
    expression(kind)
        || matches!(
            kind,
            NamespaceDeclaration
                | ImportDeclaration
                | ImportSelection
                | WithRegion
                | AssociatedTypeDeclaration
                | Binding
                | FunctionDeclaration
                | ClassDeclaration
                | InterfaceDeclaration
                | TraitDeclaration
                | EnumDeclaration
                | ReturnStatement
                | ThrowStatement
                | TryStatement
                | IfStatement
                | WhileStatement
                | ForStatement
                | SelectStatement
                | SwitchStatement
                | MatchStatement
                | BreakStatement
                | ContinueStatement
                | Assignment
        )
}

// Consume required and optional slots without allocating a second list of kinds.
struct Slots<'a>(&'a [SyntaxNode]);

impl Slots<'_> {
    fn take_if(&mut self, accepts: impl FnOnce(SyntaxKind) -> bool) -> bool {
        if let Some((first, rest)) = self.0.split_first()
            && accepts(first.kind)
        {
            self.0 = rest;
            true
        } else {
            false
        }
    }

    fn take(&mut self, kind: SyntaxKind) -> bool {
        self.take_if(|k| k == kind)
    }

    fn all(&mut self, kind: SyntaxKind) -> bool {
        while self.take(kind) {}
        self.0.is_empty()
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "one exhaustive match makes new syntax kinds an explicit snapshot decision"
)]
fn shape(node: &SyntaxNode, parent: Option<SyntaxKind>) -> bool {
    let mut slots = Slots(&node.children);
    let valid = match node.kind {
        CompilationUnit | Block => {
            return node.children.iter().all(|child| match parent {
                Some(EnumDeclaration) => child.kind == EnumVariant,
                Some(InitializationExpression) => child.kind == Assignment,
                _ => statement(child.kind),
            });
        }
        NamespaceDeclaration | ForTarget | UsesClause => slots.take(Name) && slots.all(Name),
        NamespacePath => {
            while slots.take(NamespaceAnchor) {}
            slots.take(Name) && slots.all(Name)
        }
        ImportDeclaration => slots.take(NamespacePath) && slots.all(ObjectImport),
        ImportAlias | ImportSelection | ExtendsClause => slots.take(Name),
        ObjectImport | EnumVariant | AssociatedTypeDeclaration | TypeParameter => {
            if !slots.take(Name) {
                return false;
            }
            slots.take(match node.kind {
                ObjectImport => ImportAlias,
                EnumVariant => ParameterList,
                _ => TypeExpression,
            });
            true
        }
        EffectClause => slots.take(TypeExpression),
        AnnotationApplication | ModifierApplication => slots.take(Name) && slots.take(ArgumentList),
        WithRegion => (slots.take(Binding) || slots.take(Assignment)) && slots.take(Block),
        Binding if parent == Some(InitializationExpression) => {
            slots.take(Name) && slots.take(CallExpression)
        }
        Binding | Parameter => {
            if node.kind == Binding {
                slots.take(Visibility);
                slots.take(DeclarationQualifier);
            }
            if !slots.take(Name) {
                return false;
            }
            slots.take(TypeExpression);
            slots.take(if node.kind == Binding {
                FieldMetadata
            } else {
                VariadicMarker
            });
            slots.take_if(expression);
            true
        }
        FieldMetadata => slots.all(FieldMetadataEntry),
        EnumDeclaration => {
            if !slots.take(Name) {
                return false;
            }
            slots.take(TypeParameterList);
            slots.take(Block)
        }
        ClassDeclaration | InterfaceDeclaration | TraitDeclaration => {
            while slots.take(Visibility) || slots.take(DeclarationQualifier) {}
            if !slots.take(Name) {
                return false;
            }
            slots.take(TypeParameterList);
            while slots.take_if(|k| matches!(k, ExtendsClause | ImplementsClause | UsesClause)) {}
            slots.take(Block)
        }
        ImplementsClause => {
            slots.take(DeclarationQualifier);
            return !slots.0.is_empty() && slots.0.iter().all(|child| type_atom(child.kind));
        }
        TypeParameterList => slots.take(TypeParameter) && slots.all(TypeParameter),
        FunctionDeclaration | AnonymousFunction => {
            slots.take(Visibility);
            while slots.take(DeclarationQualifier) {}
            if node.kind == FunctionDeclaration {
                if !slots.take(Name) {
                    return false;
                }
                slots.take(TypeParameterList);
                slots.take(TypeExpression);
                slots.take(EffectClause);
            } else {
                slots.take(TypeExpression);
            }
            slots.take(ParameterList) && slots.take(Block)
        }
        ParameterList if parent == Some(MatchCase) => slots.take(Name) && slots.all(Name),
        ParameterList if parent == Some(EnumVariant) => {
            slots.take(Parameter) && slots.all(Parameter)
        }
        ParameterList => slots.all(Parameter),
        ReturnStatement | ThrowStatement => {
            slots.take_if(expression);
            true
        }
        TryStatement => {
            if !slots.take(Block) || slots.0.is_empty() {
                return false;
            }
            while slots.take(CatchClause) {}
            slots.take(FinallyClause);
            true
        }
        CatchClause => {
            while slots.take(Name) {}
            slots.take(CatchBinding);
            slots.take(Block)
        }
        FinallyClause => slots.take(Block),
        IfStatement => slots.take_if(expression) && slots.take(Block) && slots.all(ElseClause),
        ElseClause => {
            slots.take_if(expression);
            slots.take(Block)
        }
        WhileStatement => slots.take_if(expression) && slots.take(Block),
        ForStatement => {
            let clause = |k| k == Assignment || expression(k);
            if slots.take(ForTarget) {
                slots.take_if(expression) && slots.take(Block)
            } else {
                slots.take_if(clause)
                    && slots.take_if(expression)
                    && slots.take_if(clause)
                    && slots.take(Block)
            }
        }
        SelectStatement => {
            slots.take(SelectCase) && slots.take(SelectCase) && slots.all(SelectCase)
        }
        SelectCase => (slots.take(Binding) || slots.take(UnaryExpression)) && slots.take(Block),
        SwitchStatement => {
            slots.take_if(expression);
            slots.take(SwitchCase) && slots.all(SwitchCase)
        }
        SwitchCase => (slots.take(MatchCatchAll) || slots.take(ArgumentList)) && slots.take(Block),
        MatchStatement => slots.take_if(expression) && slots.all(MatchCase),
        MatchCase => {
            if !slots.take_if(|k| matches!(k, Name | StaticMemberExpression | MatchCatchAll)) {
                return false;
            }
            slots.take(ParameterList);
            slots.take(Block)
        }
        Assignment | BinaryExpression | IndexExpression => {
            slots.take_if(expression) && slots.take_if(expression)
        }
        TypeMembershipExpression => slots.take_if(expression) && slots.take(TypeExpression),
        UnaryExpression => slots.take(UnaryOperator) && slots.take_if(expression),
        PostfixExpression => {
            if node.children.len() == 2 {
                slots.take(Name) && slots.take(DeclarationQualifier)
            } else {
                slots.take_if(expression)
            }
        }
        MemberExpression => slots.take_if(expression) && slots.take(Name),
        StaticMemberExpression => {
            slots.take_if(|k| expression(k) || type_atom(k)) && slots.take(Name)
        }
        ConstructionExpression => slots.take_if(type_atom) || slots.take(StaticMemberExpression),
        InitializationExpression => slots.take(Binding) && slots.take(Block) && slots.take(Name),
        CallExpression => slots.take_if(expression) && slots.take(ArgumentList),
        ArgumentList if parent == Some(SwitchCase) => {
            return !node.children.is_empty()
                && node.children.iter().all(|child| expression(child.kind));
        }
        ArgumentList => slots.all(Argument),
        Argument => {
            if node.children.len() == 2 {
                slots.take(Name);
            }
            slots.take_if(expression)
        }
        GroupExpression => slots.take_if(expression) || slots.take(TypeExpression),
        InterpolatedString => {
            return node
                .children
                .iter()
                .all(|child| matches!(child.kind, StringText | Interpolation));
        }
        Interpolation => {
            if !slots.take_if(expression) {
                return false;
            }
            slots.take(RenderingKey);
            true
        }
        TypeExpression => slots.take_if(type_atom) || slots.take(UnionType),
        UnionType => {
            return node.children.len() >= 2
                && node.children.iter().all(|child| type_atom(child.kind));
        }
        PrefixType => slots.take_if(type_atom),
        AppliedType => {
            slots.take_if(expression) && slots.take(TypeExpression) && slots.all(TypeExpression)
        }
        FunctionType => {
            while slots.take(DeclarationQualifier) {}
            if !slots.take(TypeExpression) {
                return false;
            }
            while slots.take(TypeExpression) {}
            if slots.take(VariadicMarker) && !slots.take(TypeExpression) {
                return false;
            }
            slots.take(EffectClause);
            true
        }
        NamespaceAnchor | Visibility | DeclarationQualifier | FieldMetadataEntry
        | VariadicMarker | CatchBinding | MatchCatchAll | BreakStatement | ContinueStatement
        | UnaryOperator | StringText | RenderingKey | Name | Literal | RustBlock
        | UnsafeRustBlock => true,
        // Recovery and post-parse normalization never belong to a snapshot.
        Error | Unsupported | PipelineExpression | PipelineStage | PipelineOperation => false,
    };
    valid && slots.0.is_empty()
}

fn metadata(node: &SyntaxNode) -> bool {
    let declaration = matches!(node.kind, FunctionDeclaration | ClassDeclaration | Binding);
    let object = matches!(
        node.kind,
        InterfaceDeclaration | TraitDeclaration | EnumDeclaration
    );
    (node.annotation_applications.is_empty()
        || (declaration || node.kind == Parameter)
            && node.annotation_applications.iter().all(|a| {
                a.kind == AnnotationApplication && a.token_range.end <= node.token_range.start
            }))
        && (node.modifier_applications.is_empty()
            || (declaration || object || matches!(node.kind, Assignment | WithRegion))
                && node.modifier_applications.iter().all(|m| {
                    m.kind == ModifierApplication
                        && node.token_range.start <= m.token_range.start
                        && m.token_range.end <= node.token_range.end
                }))
        && (node.documentation.is_none()
            || declaration
            || object
            || matches!(
                node.kind,
                Parameter | EnumVariant | AssociatedTypeDeclaration
            ))
}

// An omitted statement or argument can leave a well-formed, shorter list.
// Its tokens must not disappear in the gaps between the remaining elements.
// Inspect only the gaps, not every descendant's tokens at every level.
fn list_coverage(node: &SyntaxNode, tokens: &[Token]) -> bool {
    let mut position = node.token_range.start;
    let gap = |start, end| {
        let Some(skipped) = tokens.get(start..end) else {
            return false;
        };
        skipped.iter().all(|token| match token.kind {
            TokenKind::Newline
            | TokenKind::Indent
            | TokenKind::Dedent
            | TokenKind::Documentation => true,
            TokenKind::OpenParen | TokenKind::CloseParen | TokenKind::Comma => {
                matches!(node.kind, ArgumentList | ParameterList)
            }
            // The parser flattens a structured update into its target and the
            // field assignments. The braces and equals have no node of their own.
            TokenKind::Assign | TokenKind::OpenBrace | TokenKind::CloseBrace => {
                matches!(node.kind, CompilationUnit | Block)
            }
            _ => false,
        })
    };
    for child in &node.children {
        for part in child.annotations().chain(std::iter::once(child)) {
            if !gap(position, part.token_range.start) {
                return false;
            }
            position = part.token_range.end;
        }
    }
    gap(position, node.token_range.end)
}

fn token_shape(node: &SyntaxNode, parent: Option<SyntaxKind>, first: &Token) -> bool {
    let len = node.token_range.len();
    if len == 0
        && !matches!(
            node.kind,
            CompilationUnit | ParameterList | ArgumentList | Name
        )
    {
        return false;
    }
    if let Some(name) = &node.name_override {
        return node.kind == Name
            && match parent {
                Some(MemberExpression) => len == 0 && !name.is_empty(),
                Some(InitializationExpression) => {
                    len == 1 && first.kind == TokenKind::CloseBrace && name == "instance"
                }
                _ => false,
            };
    }
    match node.kind {
        Name | RenderingKey | CatchBinding => len == 1 && first.kind == TokenKind::Identifier,
        Literal => {
            len == 1
                && (matches!(
                    first.kind,
                    TokenKind::Number
                        | TokenKind::String
                        | TokenKind::TailString
                        | TokenKind::BlockString
                ) || first.kind == TokenKind::Identifier
                    && matches!(first.text.as_str(), "true" | "false"))
        }
        StringText => len == 1 && first.kind == TokenKind::StringText,
        InterpolatedString => first.kind == TokenKind::StringStart,
        Interpolation => first.kind == TokenKind::InterpolationOpen,
        RustBlock => first.text == "rust",
        UnsafeRustBlock => first.text == "unsafe",
        ReturnStatement | ThrowStatement => {
            (len == 1) == node.children.is_empty()
                && first.text
                    == if node.kind == ReturnStatement {
                        "return"
                    } else {
                        "throw"
                    }
        }
        BreakStatement => len == 1 && first.text == "break",
        ContinueStatement => len == 1 && first.text == "continue",
        _ => true,
    }
}

pub(super) fn valid(node: &SyntaxNode, parent: Option<SyntaxKind>, tokens: &[Token]) -> bool {
    let range = &node.token_range;
    let first = &tokens[range.start];
    // Structured initialization synthesizes a binding at the `instance` token
    // but assigns it the entire construction's token range.
    let synthetic = parent == Some(InitializationExpression) && node.kind == Binding;
    let end = if range.is_empty() {
        first.span.start
    } else if synthetic {
        first.span.end
    } else {
        tokens[range.end - 1].span.end
    };
    if node.span.start != first.span.start
        || node.span.end != end
        || !metadata(node)
        || !shape(node, parent)
    {
        return false;
    }
    if !token_shape(node, parent, first) {
        return false;
    }
    if node.is_unsafe_call && node.kind != CallExpression && parent != Some(CallExpression) {
        return false;
    }
    if node.kind == CallExpression
        && (node.is_unsafe_call != node.children[0].is_unsafe_call
            || node.is_unsafe_call && first.text != "unsafe")
    {
        return false;
    }
    if matches!(node.kind, CompilationUnit | Block | ParameterList)
        || node.kind == ArgumentList && parent != Some(SwitchCase)
    {
        return list_coverage(node, tokens);
    }
    let mut previous = None;
    for child in &node.children {
        if child.token_range.start < range.start || child.token_range.end > range.end {
            return false;
        }
        // Metadata precedes the initializer in storage, global postfix stores
        // its qualifier last, and structured initialization shares tokens.
        if let Some((kind, end)) = previous
            && child.token_range.start < end
            && !(synthetic
                || node.kind == Binding && kind == FieldMetadata
                || node.kind == InitializationExpression && child.kind == Name
                || node.kind == PostfixExpression && child.kind == DeclarationQualifier)
        {
            return false;
        }
        previous = Some((child.kind, child.token_range.end));
    }
    true
}
