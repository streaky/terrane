use super::collect_evaluation_steps;
use crate::{
    Package, SourceFile,
    lexer::lex,
    parser::parse,
    semantics::{EvaluationKind, analyze},
    syntax::{SyntaxKind, SyntaxNode},
};

fn find(node: &SyntaxNode, kind: SyntaxKind) -> Option<&SyntaxNode> {
    if node.kind == kind {
        Some(node)
    } else {
        node.children.iter().find_map(|child| find(child, kind))
    }
}

#[test]
fn classifies_owner_loan_barriers() {
    for (body, syntax, effect) in [
        ("first;", SyntaxKind::CallExpression, EvaluationKind::Call),
        (
            "value = instance item;",
            SyntaxKind::ConstructionExpression,
            EvaluationKind::Call,
        ),
        (
            "value = instance item; { field = 1 }",
            SyntaxKind::InitializationExpression,
            EvaluationKind::Call,
        ),
        ("value int = 1", SyntaxKind::Binding, EvaluationKind::Write),
        ("value = 2", SyntaxKind::Assignment, EvaluationKind::Write),
        (
            "return 1",
            SyntaxKind::ReturnStatement,
            EvaluationKind::Transfer,
        ),
        (
            "throw error",
            SyntaxKind::ThrowStatement,
            EvaluationKind::Transfer,
        ),
        (
            "value = move owner",
            SyntaxKind::UnaryExpression,
            EvaluationKind::Transfer,
        ),
        (
            "value = await delayed;",
            SyntaxKind::UnaryExpression,
            EvaluationKind::Suspension,
        ),
        (
            "callback = function int;\n    return 1",
            SyntaxKind::AnonymousFunction,
            EvaluationKind::Capture,
        ),
        (
            "value = rust\n    1i64",
            SyntaxKind::RustBlock,
            EvaluationKind::Native,
        ),
        (
            "value = unsafe rust\n    1i64",
            SyntaxKind::UnsafeRustBlock,
            EvaluationKind::Native,
        ),
        (
            "value = owner.field",
            SyntaxKind::MemberExpression,
            EvaluationKind::Access,
        ),
        (
            "value = owner::field",
            SyntaxKind::StaticMemberExpression,
            EvaluationKind::Access,
        ),
        (
            "value = owners[0]",
            SyntaxKind::IndexExpression,
            EvaluationKind::Access,
        ),
        (
            "value++",
            SyntaxKind::PostfixExpression,
            EvaluationKind::PostfixUpdate,
        ),
    ] {
        let source = SourceFile::new(
            0,
            "effects.trn".into(),
            format!("namespace app\nasync function main;\n  {body}\n"),
        );
        let parsed = parse(&source, lex(&source).unwrap());
        assert!(
            parsed.diagnostics.is_empty(),
            "{body}: {:?}",
            parsed.diagnostics
        );
        let node =
            find(&parsed.tree.root, syntax).unwrap_or_else(|| panic!("{body}: missing {syntax:?}"));
        let effects = collect_evaluation_steps(&source, &parsed.tree.root);
        assert!(
            effects
                .iter()
                .any(|step| step.span == node.span && step.kind == effect),
            "{body}: {effects:?}"
        );
    }
}

#[test]
fn nested_writes_respect_call_loans() {
    let source = "namespace app
from /core/collections import list
from /core/streams import byte-writer, stdout
class item
    output byte-writer = stdout;
    x int = 1
    function read int; second int
        return this.x * 10 + second
class pair
    left int = 1
    right int = 2
    function read int;
        return this.left
    mutable function assign int; value int
        this.left = value
        return this.left
    mutable function bump int;
        this.left = this.left + 1
        return this.left
function mutate int; items mutable ref list of item
    items[0] = instance item;
    items[0].x = 9
    return 2
function consume int; first int, second int
    return first * 10 + second
function observe int; first ref int, second int
    return first * 10 + second
function update int; amount int, target mutable ref int
    target = amount
    return target
function main;
    items list of item = list; (instance item;)
    fields = instance pair;
    writer = mutate
    print; (consume; items[0].x, (mutate; items))
    print; (observe; second = (mutate; items), first = items[0].x)
    print; (observe; fields.left, (update; target = fields.right, amount = 4))
    print; (observe; fields.left, (observe; fields.left, 1))
    print; (fields.assign; (fields.read;))
";
    analyze(&Package::implicit("main.trn", source.to_owned()))
        .expect("snapshots, completed mutations and disjoint fields are independent");
    for (call, conflict) in [
        ("items[0].read; (mutate; items)", "items"),
        ("observe; items[0].x, (mutate; items)", "items"),
        (
            "observe; items[0].x, (consume; 0, (writer; items))",
            "items",
        ),
        (
            "observe; first = fields.left, second = (update; target = fields.left, amount = 4)",
            "fields.left",
        ),
        ("observe; fields.left, (fields.bump;)", "fields"),
        ("fields.assign; (fields.bump;)", "fields"),
        ("observe; fields.left, (move fields).right", "fields"),
    ] {
        let start = source.len() + 4 + call.rfind(conflict).unwrap();
        let package = Package::implicit("main.trn", format!("{source}    {call}\n"));
        let failure = analyze(&package).expect_err(call);
        let diagnostic = &failure.diagnostics[0];
        assert_eq!(diagnostic.code.as_ref(), "T0149", "{call}: {failure:?}");
        assert_eq!(
            diagnostic.primary.unwrap().start,
            start,
            "{call}: {failure:?}"
        );
    }
}
