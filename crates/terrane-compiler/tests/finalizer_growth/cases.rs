use std::fmt::Write;

#[derive(Clone, Copy, Debug)]
pub enum Variant {
    ImplicitTransfer,
    BranchLocal,
    Retarget,
    Update,
}

impl Variant {
    pub const ALL: [Self; 4] = [
        Self::ImplicitTransfer,
        Self::BranchLocal,
        Self::Retarget,
        Self::Update,
    ];
}

pub fn distinct_finalizers(depth: usize, variant: Variant) -> String {
    let mut source = String::from(
        "namespace app\nfrom /core/collections import list\n\nfunction trial int; stop bool\n    first = 'first'\n    next = 'next'\n    view = ref first\n    print; view\n",
    );
    match variant {
        Variant::ImplicitTransfer => source.push_str("    markers = list; 1, 2\n"),
        Variant::Update => source.push_str("    seen = false\n"),
        _ => {}
    }
    // A branch-local write or retarget alone no longer needs completion
    // liveness. Exercise all four route shapes with a real outer transfer.
    source.push_str("    payload = 'outer'\n");
    for level in 0..depth {
        let indent = "    ".repeat(level + 1);
        writeln!(source, "{indent}try\n{indent}    if stop").unwrap();
        match variant {
            Variant::BranchLocal => {
                writeln!(
                    source,
                    "{indent}        local{level} = true\n{indent}        print; local{level}",
                )
                .unwrap();
            }
            Variant::Retarget => writeln!(source, "{indent}        view = (ref next)").unwrap(),
            Variant::Update => writeln!(source, "{indent}        seen = true").unwrap(),
            Variant::ImplicitTransfer => {}
        }
        writeln!(source, "{indent}        return {level}").unwrap();
        if matches!(variant, Variant::ImplicitTransfer) {
            writeln!(source, "{indent}    print; markers.length").unwrap();
        } else {
            writeln!(source, "{indent}    print; {level}").unwrap();
        }
        writeln!(source, "{indent}finally").unwrap();
    }
    let indent = "    ".repeat(depth + 1);
    writeln!(
        source,
        "{indent}consumed = move payload\n{indent}print; consumed"
    )
    .unwrap();
    match variant {
        Variant::ImplicitTransfer => writeln!(
            source,
            "{indent}taken = first\n{indent}print; 'distinct-cleanup ', taken",
        ),
        Variant::Update => writeln!(
            source,
            "{indent}view = ref next\n{indent}print; 'distinct-cleanup ', view, seen",
        ),
        _ => writeln!(
            source,
            "{indent}view = ref next\n{indent}print; 'distinct-cleanup ', view",
        ),
    }
    .unwrap();
    if !matches!(variant, Variant::ImplicitTransfer) {
        source.push_str("    print; view\n");
    }
    source.push_str(
        "    return 100\n\nfunction main;\n    print; (trial; false)\n    print; (trial; true)\n",
    );
    source
}
