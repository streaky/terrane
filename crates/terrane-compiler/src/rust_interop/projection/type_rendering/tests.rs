use super::super::{ProjectedType, foreign_aliases};
use super::*;

#[test]
fn public_memory_owner() {
    let path = RustdocPath {
        path: "Buffer".into(),
        id: Id(1),
        args: Some(Box::new(GenericArgs::AngleBracketed {
            args: vec![GenericArg::Type(Type::Primitive("u8".into()))],
            constraints: Vec::new(),
        })),
    };
    for (root, expected) in [
        ("core", "std::mem::MaybeUninit<u8>"),
        ("foreign", "foreign::mem::maybe_uninit::MaybeUninit<u8>"),
    ] {
        let owner = ItemSummary {
            crate_id: 1,
            path: [root, "mem", "maybe_uninit", "MaybeUninit"]
                .map(str::to_owned)
                .to_vec(),
            kind: rustdoc_types::ItemKind::Union,
        };
        assert_eq!(
            render_resolved_path(
                &path,
                &HashMap::new(),
                &HashMap::from([(path.id, owner)]),
                &BTreeMap::new()
            )
            .unwrap(),
            expected
        );
    }
}

#[test]
fn native_type_spellings_compile() {
    use std::fmt::Write as _;

    let error_type = render_rust_type(
        &Type::Primitive("never".to_owned()),
        &HashMap::new(),
        &HashMap::new(),
        &BTreeMap::new(),
    )
    .unwrap();
    let mut program = format!(
        "fn value() -> Result<u32, {error_type}> {{ Ok(42) }}\n\
         fn main() {{ let Ok(value) = value(); println!(\"{{value}}\"); }}\n"
    );
    // Check accessibility and type identity, not just that the path parses.
    for (index, (owner, public, args)) in [
        (
            "core::mem::maybe_uninit::MaybeUninit",
            "std::mem::MaybeUninit",
            "<u8>",
        ),
        (
            "core::mem::manually_drop::ManuallyDrop",
            "std::mem::ManuallyDrop",
            "<u8>",
        ),
        ("core::cell::once::OnceCell", "std::cell::OnceCell", "<u8>"),
        ("core::num::nonzero::NonZero", "std::num::NonZero", "<u8>"),
        ("core::ops::range::Bound", "std::ops::Bound", "<u8>"),
        ("core::ops::range::Range", "std::ops::Range", "<u8>"),
        ("core::ops::range::RangeFrom", "std::ops::RangeFrom", "<u8>"),
        ("core::ops::range::RangeFull", "std::ops::RangeFull", ""),
        (
            "core::ops::range::RangeInclusive",
            "std::ops::RangeInclusive",
            "<u8>",
        ),
        ("core::ops::range::RangeTo", "std::ops::RangeTo", "<u8>"),
        (
            "core::ops::range::RangeToInclusive",
            "std::ops::RangeToInclusive",
            "<u8>",
        ),
        ("core::range::Range", "std::range::Range", "<u8>"),
    ]
    .into_iter()
    .enumerate()
    {
        let rendered = canonicalize_rust_path(owner);
        writeln!(
            program,
            "pub fn check_{index}(v: {rendered}{args}) -> {public}{args} {{ v }}"
        )
        .unwrap();
    }
    let range_bounds = canonicalize_rust_path("core::ops::range::RangeBounds");
    writeln!(
        program,
        "pub fn bounds(v: impl {range_bounds}<u8>) -> impl std::ops::RangeBounds<u8> {{ v }}"
    )
    .unwrap();
    let directory =
        std::env::temp_dir().join(format!("terrane-native-types-{}", std::process::id()));
    let cleanup = std::mem::DropGuard::new(directory, |directory| {
        let _ = std::fs::remove_dir_all(directory);
    });
    std::fs::create_dir_all(&*cleanup).unwrap();
    let source = cleanup.join("main.rs");
    std::fs::write(&source, program).unwrap();
    let executable = cleanup.join(format!("proof{}", std::env::consts::EXE_SUFFIX));
    let compiled = std::process::Command::new("rustc")
        .arg(format!("+{}", crate::BUILD_TOOLCHAIN))
        .args(["--edition=2024", "-Dwarnings"])
        .arg(&source)
        .arg("-o")
        .arg(&executable)
        .output()
        .unwrap();
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let output = std::process::Command::new(executable).output().unwrap();
    assert!(output.status.success());
    assert_eq!(output.stdout, b"42\n");
}

#[test]
fn names_disambiguate_collisions() {
    let arc_custom = "std::sync::Arc<iced::theme::Custom>";
    let arc_name = instantiated_type_name("Arc", arc_custom);
    let aliases = foreign_aliases(&BTreeMap::from([(arc_custom.to_owned(), arc_name)]));

    assert_eq!(aliases.get(arc_custom).map(String::as_str), Some("Arc"));

    let arc_other = "std::sync::Arc<witness::Other>";
    let aliases = foreign_aliases(&BTreeMap::from([
        (
            arc_custom.to_owned(),
            instantiated_type_name("Arc", arc_custom),
        ),
        (
            arc_other.to_owned(),
            instantiated_type_name("Arc", arc_other),
        ),
    ]));
    assert_eq!(aliases[arc_custom], "Arc-of-iced-theme-Custom");
    assert_eq!(aliases[arc_other], "Arc-of-witness-Other");
}
#[test]
fn names_describe_arguments() {
    assert_eq!(
        instantiated_type_name(
            "RangeInclusive",
            "core::ops::range::RangeInclusive<iced::Degrees>"
        ),
        "RangeInclusive-of-iced-Degrees"
    );
    let degrees = ProjectedType::Foreign {
        rust_path: "iced::Degrees".to_owned(),
        name: "Degrees".to_owned(),
        base_rust_path: "iced::Degrees".to_owned(),
        arguments: Vec::new(),
    };
    assert_eq!(
        instantiated_nominal_name(
            "RangeInclusive",
            "core::ops::range::RangeInclusive<iced::Degrees>",
            &[degrees]
        ),
        "RangeInclusive-of-iced-Degrees"
    );
    let open = instantiated_nominal_name(
        "Query",
        "sqlx_core::query::Query<'q, DB, A>",
        &[
            ProjectedType::Generic("DB".to_owned()),
            ProjectedType::Generic("A".to_owned()),
        ],
    );
    assert!(open.starts_with("Query-"));
    assert!(!open.starts_with("Query-of-"));
    let application = ProjectedType::Opaque {
        anonymous_chain: false,
        bounds: vec![
            "iced_program::Program<State = State, Message = Message, Theme = Theme>".to_owned(),
        ],
    };
    assert_eq!(
        instantiated_nominal_name("Application", "iced::Application<opaque>", &[application]),
        "Application-of-Program-State-Message-Theme"
    );
    assert_eq!(
        instantiated_type_name(
            "Result",
            "core::result::Result<alloc::vec::Vec<iced::Point>, iced::Error>"
        ),
        "Result-of-alloc-vec-Vec-iced-Point-and-iced-Error"
    );
}
