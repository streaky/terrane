use super::*;
use crate::package::ConsumerExecutable;
use serde_json::{Value, json};

fn config(roots: &[&str]) -> ConsumerConfig {
    ConsumerConfig {
        name: "selection".into(),
        executable: ConsumerExecutable::Command {
            executable: "unused".into(),
            arguments: Vec::new(),
        },
        declarations: roots.iter().map(ToString::to_string).collect(),
        declarations_specified: true,
        root: None,
        interfaces: Vec::new(),
    }
}

fn request(
    package: &Package,
    declarations: &[DeclarationMetadata],
    config: &ConsumerConfig,
    mode: ConsumerSelection,
) -> Vec<u8> {
    let selected =
        prepare_declarations(package, declarations, config, &mode, fallback_span(package)).unwrap();
    consumer_input(package, config, &selected, None, MAX_INPUT).unwrap()
}

#[test]
fn class_graph_follows_fields_not_signatures() {
    let source = concat!(
        "namespace graph-app\n",
        "from /graph-child import leaf as chosen\n",
        "from /core/collections import list, map\n",
        "public class root\n",
        "    links (map of string, (list of chosen))|none = none\n",
        "    direct chosen|none = none\n",
        "    next-root list of root = list;\n",
        "    public function validate int; candidate leaf\n",
        "        return 1\n",
        "public class second\n",
        "    again chosen|none = none\n",
        "public class leaf\n",
        "    unrelated int = 0\n",
    );
    let mut package = Package::implicit("graph-app.trn", source.to_owned());
    package.units.push(crate::package::SourceUnit {
        relative_path: "graph-child.trn".into(),
        source: SourceFile::new(
            12,
            "graph-child.trn".into(),
            concat!(
                "namespace graph-child\n",
                "from /core/collections import list\n",
                "public class leaf\n",
                "    children list of leaf = list;\n",
                "    value int = 0\n",
            )
            .to_owned(),
        ),
        expected_namespace: None,
        prelude: true,
        role: SourceRole::Production,
    });
    let semantic = crate::semantics::analyze_declarations(&package).unwrap();
    let mut records: Vec<_> = semantic.declarations().cloned().collect();
    let roots = ["/graph-app::second", "/graph-app::root"];
    let config = config(&roots);
    let bytes = request(&package, &records, &config, ConsumerSelection::ClassGraph);
    records.reverse();
    assert_eq!(
        bytes,
        request(&package, &records, &config, ConsumerSelection::ClassGraph),
        "inventory order does not affect the request"
    );
    let graph: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(graph["roots"], json!(roots));
    let declarations = graph["declarations"].as_array().unwrap();
    assert_eq!(
        declarations
            .iter()
            .map(|record| record["identity"].as_str().unwrap())
            .collect::<Vec<_>>(),
        [
            "/graph-app::second",
            "/graph-app::root",
            "/graph-app::root::direct",
            "/graph-app::root::links",
            "/graph-app::root::next-root",
            "/graph-app::root::validate",
            "/graph-app::second::again",
            "/graph-child::leaf",
            "/graph-child::leaf::children",
            "/graph-child::leaf::value",
        ]
    );
    let nested = &declarations[1]["fields"][0];
    assert_eq!(nested["name"], "links");
    assert_eq!(
        nested["type_shape"],
        json!({"kind": "optional", "element": {"kind": "map", "key": {"kind": "scalar", "name": "string"}, "value": {"kind": "list", "element": {"kind": "class", "identity": "/graph-child::leaf"}}}})
    );
    let callback = &declarations[5];
    assert_eq!(callback["kind"], "callable");
    let origin = &callback["origin"];
    let start = usize::try_from(origin["start"].as_u64().unwrap()).unwrap();
    let end = usize::try_from(origin["end"].as_u64().unwrap()).unwrap();
    assert_eq!(&source[start..end], "validate");

    let exact: Value = serde_json::from_slice(&request(
        &package,
        &records,
        &config,
        ConsumerSelection::Exact,
    ))
    .unwrap();
    assert!(exact.get("roots").is_none());
    assert_eq!(exact["declarations"], json!(&declarations[..2]));
}

#[test]
fn class_graph_keeps_effective_field_origins() {
    let package = Package::implicit(
        "graph-owners.trn",
        concat!(
            "namespace graph-owners\n",
            "public class base\n",
            "    inherited int = 1\n",
            "    public function check int;\n",
            "        return 1\n",
            "public trait carrier\n",
            "    carried int = 2\n",
            "    public function from-trait int;\n",
            "        return 2\n",
            "public class root extends base uses carrier\n",
            "    own int = 3\n",
            "    public function token int;\n",
            "        return 3\n",
        )
        .to_owned(),
    );
    let records: Vec<_> = crate::semantics::analyze_declarations(&package)
        .unwrap()
        .declarations()
        .cloned()
        .collect();
    for method in [
        "/graph-owners::base::check",
        "/graph-owners::carrier::from-trait",
    ] {
        assert!(records.iter().any(|record| record.identity == method));
    }
    let graph: Value = serde_json::from_slice(&request(
        &package,
        &records,
        &config(&["/graph-owners::root"]),
        ConsumerSelection::ClassGraph,
    ))
    .unwrap();
    let declarations = graph["declarations"].as_array().unwrap();
    assert_eq!(
        declarations
            .iter()
            .map(|record| record["identity"].as_str().unwrap())
            .collect::<Vec<_>>(),
        [
            "/graph-owners::root",
            "/graph-owners::base::inherited",
            "/graph-owners::carrier::carried",
            "/graph-owners::root::own",
            "/graph-owners::root::token",
        ]
    );
    let fields = declarations[0]["fields"].as_array().unwrap();
    for (name, index) in [("inherited", 1), ("carried", 2)] {
        let field = fields.iter().find(|field| field["name"] == name).unwrap();
        assert_eq!(field["origin"], declarations[index]["span"]);
    }
}

#[test]
fn class_graph_does_not_follow_other_shapes() {
    let package = Package::implicit(
        "graph-other.trn",
        concat!(
            "namespace graph-other\n",
            "from /core/collections import unordered-map, set, unordered-set, tuple\n",
            "public class root\n",
            "    mapping unordered-map of string, leaf\n",
            "    ordered set of string\n",
            "    hashed unordered-set of string\n",
            "    pair tuple of leaf\n",
            "public class leaf\n",
            "    value int = 1\n",
        )
        .to_owned(),
    );
    let records: Vec<_> = crate::semantics::analyze_declarations(&package)
        .unwrap()
        .declarations()
        .cloned()
        .collect();
    let graph: Value = serde_json::from_slice(&request(
        &package,
        &records,
        &config(&["/graph-other::root"]),
        ConsumerSelection::ClassGraph,
    ))
    .unwrap();
    let declarations = graph["declarations"].as_array().unwrap();
    assert_eq!(
        declarations
            .iter()
            .map(|record| record["identity"].as_str().unwrap())
            .collect::<Vec<_>>(),
        [
            "/graph-other::root",
            "/graph-other::root::hashed",
            "/graph-other::root::mapping",
            "/graph-other::root::ordered",
            "/graph-other::root::pair",
        ]
    );
    let fields = declarations[0]["fields"].as_array().unwrap();
    for name in ["mapping", "ordered", "hashed", "pair"] {
        let field = fields.iter().find(|field| field["name"] == name).unwrap();
        assert_eq!(field["type_shape"], json!({"kind": "other"}), "{name}");
    }
}

#[test]
fn class_graph_hides_private_dependency_members() {
    let mut package = Package::implicit(
        "graph-library.trn",
        concat!(
            "namespace graph-library\n",
            "public class root\n",
            "    visible int = 1\n",
            "    private hidden secret-class|none = none\n",
            "    private function callback int;\n",
            "        return 1\n",
            "public class secret-class\n",
            "    value int = 2\n",
        )
        .to_owned(),
    );
    let records: Vec<_> = crate::semantics::analyze_declarations(&package)
        .unwrap()
        .declarations()
        .cloned()
        .collect();
    package
        .library_source_ids
        .insert(package.units[0].source.id());
    let graph: Value = serde_json::from_slice(&request(
        &package,
        &records,
        &config(&["/graph-library::root"]),
        ConsumerSelection::ClassGraph,
    ))
    .unwrap();
    let declarations = graph["declarations"].as_array().unwrap();
    assert_eq!(
        declarations
            .iter()
            .map(|record| record["identity"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["/graph-library::root", "/graph-library::root::visible"]
    );
    let fields = declarations[0]["fields"].as_array().unwrap();
    assert_eq!(fields.len(), 1);
    assert_eq!(fields[0]["name"], "visible");
}

#[test]
fn class_graph_rebases_interface_fields() {
    use sha2::Digest as _;

    let published_source = concat!(
        "namespace published\n",
        "public class root\n",
        "    child leaf|none = none\n",
        "public class leaf\n",
        "    value int = 1\n",
    );
    let library = Package::implicit("published.trn", published_source.to_owned());
    let mut interface = crate::semantics::analyze_declarations(&library)
        .unwrap()
        .declaration_interface();
    let (package, root) = super::tests::temporary_package();
    let path = root.join("published.json");
    fs::write(&path, interface.to_json().unwrap()).unwrap();
    let mut config = config(&["/published::root"]);
    config.interfaces.push(path);

    let selected = prepare_declarations(
        &package,
        &[],
        &config,
        &ConsumerSelection::ClassGraph,
        fallback_span(&package),
    )
    .unwrap();
    let field = selected
        .records
        .iter()
        .find(|record| record.identity == "/published::leaf::value")
        .unwrap();
    let origin = &field.origin;
    assert_ne!(origin.file, library.units[0].source.id());
    assert_eq!(
        selected.external_sources[&origin.file].0.to_str(),
        Some("published.trn")
    );
    assert_eq!(&published_source[origin.start..origin.end], "value");

    for declaration in &mut interface.declarations {
        for field in &mut declaration.fields {
            field.as_object_mut().unwrap().remove("type_shape");
        }
    }
    interface.fingerprint.clear();
    interface.fingerprint = format!(
        "{:x}",
        sha2::Sha256::digest(serde_json::to_vec(&interface).unwrap())
    );
    fs::write(&config.interfaces[0], interface.to_json().unwrap()).unwrap();
    let failure = prepare_declarations(
        &package,
        &[],
        &config,
        &ConsumerSelection::ClassGraph,
        fallback_span(&package),
    )
    .unwrap_err();
    assert!(
        failure[0]
            .message
            .contains("`/published::root::child`; regenerate")
    );
    let exact: Value =
        serde_json::from_slice(&request(&package, &[], &config, ConsumerSelection::Exact)).unwrap();
    assert_eq!(exact["declarations"][0]["identity"], "/published::root");
    fs::remove_dir_all(root).unwrap();
}

fn annotated_selection() -> ConsumerSelection {
    ConsumerSelection::Annotated {
        root_annotation: "/marks::root".into(),
        branch_annotations: vec!["/marks::branch".into()],
        member_annotations: vec!["/marks::member".into()],
        descriptor_annotations: vec!["/marks::descriptor".into()],
        opaque_types: vec!["/annotated::opaque".into()],
    }
}

fn mark(
    record: &mut DeclarationMetadata,
    identity: &str,
    payload: crate::semantics::CompileTimeValue,
) {
    record
        .annotations
        .push(crate::semantics::ResolvedAnnotation {
            identity: identity.into(),
            span: record.span.clone(),
            payload,
        });
}

#[test]
fn annotated_graph_follows_mounts_and_models() {
    use crate::semantics::CompileTimeValue as Value;

    let package = Package::implicit(
        "annotated.trn",
        concat!(
            "namespace annotated\n",
            "public class root\n",
            "    public function mount int;\n",
            "        return 1\n",
            "    public function ignored int;\n",
            "        return 1\n",
            "public class router\n",
            "    public function endpoint int; input int\n",
            "        return 1\n",
            "public class unmounted\n",
            "    public function endpoint int;\n",
            "        return 1\n",
            "public class model\n",
            "    nested child|none = none\n",
            "    secret opaque|none = none\n",
            "public class child\n",
            "    value int = 0\n",
            "public class opaque\n",
            "    hidden int = 0\n",
            "public class parameter-model\n",
            "    value int = 0\n",
            "public class described\n",
            "    value int = 0\n",
        )
        .to_owned(),
    );
    let mut records: Vec<_> = crate::semantics::analyze_declarations(&package)
        .unwrap()
        .declarations()
        .cloned()
        .collect();
    for record in &mut records {
        match record.identity.as_str() {
            "/annotated::root" => mark(record, "/marks::root", Value::None),
            "/annotated::root::mount" => {
                mark(record, "/marks::branch", Value::None);
                record.signature.as_mut().unwrap()["result_shape"] =
                    json!({"kind":"class","identity":"/annotated::router"});
            }
            "/annotated::router::endpoint" => {
                mark(record, "/marks::member", Value::None);
                mark(
                    record,
                    "/marks::descriptor",
                    Value::List(vec![
                        Value::Descriptor("/core/types::string".into()),
                        Value::Descriptor("/annotated::described".into()),
                    ]),
                );
                let signature = record.signature.as_mut().unwrap();
                signature["result_shape"] = json!({"kind":"list","element":{"kind":"class","identity":"/annotated::model"}});
                signature["parameters"][0]["type_shape"] =
                    json!({"kind":"class","identity":"/annotated::parameter-model"});
            }
            "/annotated::unmounted::endpoint" => mark(record, "/marks::member", Value::None),
            _ => {}
        }
    }
    let mut config = config(&[]);
    config.declarations_specified = false;
    let bytes = request(&package, &records, &config, annotated_selection());
    records.reverse();
    assert_eq!(
        bytes,
        request(&package, &records, &config, annotated_selection())
    );
    let graph: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let identities: Vec<_> = graph["declarations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|record| record["identity"].as_str().unwrap())
        .collect();
    for expected in [
        "/annotated::root",
        "/annotated::root::mount",
        "/annotated::router",
        "/annotated::router::endpoint",
        "/annotated::router::endpoint::input",
        "/annotated::model",
        "/annotated::model::nested",
        "/annotated::child",
        "/annotated::child::value",
        "/annotated::parameter-model",
        "/annotated::described",
    ] {
        assert!(
            identities.contains(&expected),
            "missing {expected}: {identities:?}"
        );
    }
    for excluded in [
        "/annotated::root::ignored",
        "/annotated::unmounted",
        "/annotated::unmounted::endpoint",
        "/annotated::opaque",
        "/annotated::opaque::hidden",
    ] {
        assert!(!identities.contains(&excluded), "unexpected {excluded}");
    }
}

#[test]
fn annotated_roots_require_unique_or_explicit_choice() {
    use crate::semantics::CompileTimeValue;
    let package = Package::implicit(
        "roots.trn",
        concat!(
            "namespace roots\n",
            "public class first\n",
            "    value int = 0\n",
            "public class second\n",
            "    value int = 0\n",
        )
        .to_owned(),
    );
    let mut records: Vec<_> = crate::semantics::analyze_declarations(&package)
        .unwrap()
        .declarations()
        .cloned()
        .collect();
    let mut config = config(&[]);
    config.declarations_specified = false;
    let selection_fails = |records: &[DeclarationMetadata], config: &ConsumerConfig| {
        prepare_declarations(
            &package,
            records,
            config,
            &annotated_selection(),
            fallback_span(&package),
        )
        .is_err()
    };
    assert!(selection_fails(&records, &config));
    for record in records
        .iter_mut()
        .filter(|record| record.kind == crate::semantics::DeclarationKind::Class)
    {
        mark(record, "/marks::root", CompileTimeValue::None);
    }
    assert!(selection_fails(&records, &config));
    config.root = Some("/roots::second".into());
    let graph: serde_json::Value =
        serde_json::from_slice(&request(&package, &records, &config, annotated_selection()))
            .unwrap();
    let identities: Vec<_> = graph["declarations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|record| record["identity"].as_str().unwrap())
        .collect();
    assert!(identities.contains(&"/roots::second"));
    assert!(!identities.contains(&"/roots::first"));
    config.root = Some("/roots::missing".into());
    assert!(selection_fails(&records, &config));
}

#[test]
fn files_selection_does_not_implicitly_export_declarations() {
    let package = Package::implicit(
        "files.trn",
        "namespace files\npublic class item\n    value int = 0\n".to_owned(),
    );
    let records: Vec<_> = crate::semantics::analyze_declarations(&package)
        .unwrap()
        .declarations()
        .cloned()
        .collect();
    let mut config = config(&[]);
    config.declarations_specified = false;
    let input: serde_json::Value = serde_json::from_slice(&request(
        &package,
        &records,
        &config,
        ConsumerSelection::Files,
    ))
    .unwrap();
    assert_eq!(input["declarations"], json!([]));
}
