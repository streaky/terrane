use std::fmt::Write;

#[path = "finalizer_growth/cases.rs"]
mod cases;

use cases::{Variant, distinct_finalizers};

fn nested_finalizers(depth: usize, with_moves: bool) -> String {
    let mut source = String::from(
        "namespace app\n\nfunction trial int; stop bool\n    first = 'first'\n    next = 'next'\n    view = ref first\n    print; view\n",
    );
    for level in 0..depth {
        let indent = "    ".repeat(level + 1);
        writeln!(source, "{indent}try").unwrap();
        if with_moves {
            writeln!(source, "{indent}    owner{level} = 'body'").unwrap();
            writeln!(source, "{indent}    moved{level} = move owner{level}").unwrap();
            writeln!(source, "{indent}    print; moved{level}").unwrap();
        } else {
            writeln!(source, "{indent}    print; {level}").unwrap();
        }
        writeln!(
            source,
            "{indent}    if stop\n{indent}        return {level}"
        )
        .unwrap();
        writeln!(source, "{indent}finally").unwrap();
    }
    let indent = "    ".repeat(depth + 1);
    writeln!(
        source,
        "{indent}view = ref next\n{indent}print; 'cleanup-growth-witness ', view"
    )
    .unwrap();
    source.push_str("    print; view\n    return 100\n\nfunction main;\n    print; (trial; false)\n    print; (trial; true)\n");
    source
}

#[test]
fn nested_finalizers_share_compatible_routes() {
    for with_moves in [false, true] {
        let lines = [3, 10].map(|depth| {
            let compilation = terrane_compiler::compile(
                "nested-finalizers.trn",
                nested_finalizers(depth, with_moves),
            )
            .unwrap();
            assert_eq!(
                compilation.rust.matches("cleanup-growth-witness").count(),
                1,
                "cleanup repeated at depth {depth} (local moves: {with_moves})",
            );
            compilation.rust.lines().count()
        });
        assert!(
            lines[1] < 2 * lines[0],
            "generated Rust grew from {} to {} lines (local moves: {with_moves})",
            lines[0],
            lines[1],
        );
    }
}

#[test]
fn distinct_finalizer_routes_scale() {
    for variant in Variant::ALL {
        let lines = [4, 10].map(|depth| {
            let compilation = terrane_compiler::compile(
                "distinct-finalizers.trn",
                distinct_finalizers(depth, variant),
            )
            .unwrap();
            assert_eq!(
                compilation.rust.matches("distinct-cleanup").count(),
                1,
                "{variant:?} at depth {depth}",
            );
            compilation.rust.lines().count()
        });
        assert!(lines[1] < 3 * lines[0], "{variant:?}: {lines:?}");
    }
}
