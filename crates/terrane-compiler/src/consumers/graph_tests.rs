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
    mode: &ConsumerSelection,
) -> Vec<u8> {
    let selected =
        prepare_declarations(package, declarations, config, mode, fallback_span(package)).unwrap();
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
    let bytes = request(&package, &records, &config, &ConsumerSelection::ClassGraph);
    records.reverse();
    assert_eq!(
        bytes,
        request(&package, &records, &config, &ConsumerSelection::ClassGraph),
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
        &ConsumerSelection::Exact,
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
        &ConsumerSelection::ClassGraph,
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
        &ConsumerSelection::ClassGraph,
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
        &ConsumerSelection::ClassGraph,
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
    write_interface(&config.interfaces[0], &mut interface);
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
        serde_json::from_slice(&request(&package, &[], &config, &ConsumerSelection::Exact))
            .unwrap();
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
            "from /core/collections import list\n",
            "public class root\n",
            "    public function mount router; input branch-model\n",
            "        return instance router;\n",
            "    public function show router;\n",
            "        return instance router;\n",
            "    public function both dual;\n",
            "        return instance dual;\n",
            "    public function ignored int;\n",
            "        return 1\n",
            "public class router\n",
            "    config settings|none = none\n",
            "    public function endpoint list of model; input parameter-model\n",
            "        return list;\n",
            "public class dual\n",
            "    flag int = 0\n",
            "    public function read int;\n",
            "        return 1\n",
            "public class settings\n",
            "    value int = 0\n",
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
            "public class branch-model\n",
            "    value int = 0\n",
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
            "/annotated::root::mount" => mark(record, "/marks::branch", Value::None),
            "/annotated::root::show" | "/annotated::dual::read" => {
                mark(record, "/marks::member", Value::None);
            }
            "/annotated::root::both" => {
                mark(record, "/marks::branch", Value::None);
                mark(record, "/marks::member", Value::None);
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
            }
            "/annotated::unmounted::endpoint" => mark(record, "/marks::member", Value::None),
            _ => {}
        }
    }
    let mut config = config(&[]);
    config.declarations_specified = false;
    let bytes = request(&package, &records, &config, &annotated_selection());
    records.reverse();
    assert_eq!(
        bytes,
        request(&package, &records, &config, &annotated_selection())
    );
    assert_annotated_graph(&bytes);
}

fn assert_annotated_graph(bytes: &[u8]) {
    let graph: serde_json::Value = serde_json::from_slice(bytes).unwrap();
    let identities: Vec<_> = graph["declarations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|record| record["identity"].as_str().unwrap())
        .collect();
    for expected in [
        "/annotated::root",
        "/annotated::root::mount",
        "/annotated::root::mount::input",
        "/annotated::root::show",
        "/annotated::dual::read",
        "/annotated::dual::flag",
        "/annotated::root::both",
        "/annotated::branch-model",
        "/annotated::router",
        "/annotated::router::config",
        "/annotated::settings",
        "/annotated::settings::value",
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
fn annotated_inherited_methods_require_direct_annotations() {
    let package = Package::implicit(
        "marks.trn",
        r"namespace marks
from /core/annotations import annotation, annotation-target
from /core/collections import list
@[annotation; targets = (list; (instance annotation-target::class;))]
public class root
@[annotation; targets = (list; (instance annotation-target::callable;))]
public class member
public trait shared-routes
    @[member;]
    public function from-trait int;
        return 1
public class base
    @[member;]
    public function from-base int;
        return 2
@[root;]
public class server extends base uses shared-routes
    @[member;]
    public function own int;
        return 3
@[root;]
public class via-trait uses shared-routes
@[root;]
public class replaced extends base uses shared-routes
    public function from-base int;
        return 4
    @[member;]
    public function from-trait int;
        return 5
"
        .to_owned(),
    );
    let records: Vec<_> = crate::semantics::analyze_declarations(&package)
        .unwrap()
        .declarations()
        .cloned()
        .collect();
    let mut config = config(&[]);
    config.declarations_specified = false;
    for (receiver, method) in [
        ("/marks::server", "/marks::base::from-base"),
        ("/marks::via-trait", "/marks::shared-routes::from-trait"),
    ] {
        config.root = Some(receiver.into());
        let errors = prepare_declarations(
            &package,
            &records,
            &config,
            &annotated_selection(),
            fallback_span(&package),
        )
        .unwrap_err();
        let message = &errors[0].message;
        assert!(
            message.contains(receiver) && message.contains(method),
            "{message}"
        );
    }
    config.root = Some("/marks::replaced".into());
    let selected = prepare_declarations(
        &package,
        &records,
        &config,
        &annotated_selection(),
        fallback_span(&package),
    )
    .unwrap();
    assert_eq!(
        selected
            .records
            .iter()
            .map(|record| record.identity.as_str())
            .collect::<Vec<_>>(),
        ["/marks::replaced", "/marks::replaced::from-trait"]
    );
}

#[test]
fn annotated_branch_requires_class_result() {
    use crate::semantics::CompileTimeValue;

    let package = Package::implicit(
        "branches.trn",
        concat!(
            "namespace branches\n",
            "public interface contract\n",
            "public class root\n",
            "    public function scalar int;\n",
            "        return 1\n",
            "    public function abstract-result contract;\n",
            "        return instance implementation;\n",
            "public class implementation implements contract\n",
        )
        .to_owned(),
    );
    let records: Vec<_> = crate::semantics::analyze_declarations(&package)
        .unwrap()
        .declarations()
        .cloned()
        .collect();
    let mut config = config(&[]);
    config.declarations_specified = false;
    for method in ["scalar", "abstract-result"] {
        let identity = format!("/branches::root::{method}");
        let mut records = records.clone();
        for record in &mut records {
            if record.identity == "/branches::root" {
                mark(record, "/marks::root", CompileTimeValue::None);
            } else if record.identity == identity {
                mark(record, "/marks::branch", CompileTimeValue::None);
            }
        }
        let errors = prepare_declarations(
            &package,
            &records,
            &config,
            &annotated_selection(),
            fallback_span(&package),
        )
        .unwrap_err();
        assert!(errors[0].message.contains(&identity), "{errors:?}");
        assert!(
            errors[0].message.contains("no class in its result"),
            "{errors:?}"
        );
    }
}

fn write_interface(path: &std::path::Path, interface: &mut crate::semantics::DeclarationInterface) {
    use sha2::Digest as _;

    interface.fingerprint.clear();
    interface.fingerprint = format!(
        "{:x}",
        sha2::Sha256::digest(serde_json::to_vec(&interface).unwrap())
    );
    fs::write(path, interface.to_json().unwrap()).unwrap();
}

#[test]
fn annotated_source_free_interface_shapes() {
    use crate::semantics::CompileTimeValue;

    let source = concat!(
        "namespace published\n",
        "from /core/annotations import annotation, annotation-target\n",
        "from /core/collections import list\n",
        "@[annotation; targets = (list; (instance annotation-target::callable;))]\n",
        "public class alternate\n",
        "public class base\n",
        "    @[alternate;]\n",
        "    public function old int;\n",
        "        return 1\n",
        "public class router extends base\n",
        "    public function endpoint model; input model\n",
        "        return instance model;\n",
        "public class model\n",
        "    child leaf|none = none\n",
        "public class leaf\n",
        "    value int = 0\n",
    );
    let library = Package::implicit("published.trn", source.to_owned());
    let mut interface = crate::semantics::analyze_declarations(&library)
        .unwrap()
        .declaration_interface();
    for record in &mut interface.declarations {
        if record.identity == "/published::router::endpoint" {
            mark(record, "/marks::member", CompileTimeValue::None);
        }
    }
    let (mut package, mut records) = mounting_app(source);
    remove_library_source(&mut package, &mut records);
    let (_, root) = super::tests::temporary_package();
    let path = root.join("published.json");
    let mut config = config(&[]);
    config.declarations_specified = false;
    write_interface(&path, &mut interface);
    config.interfaces.push(path);
    let graph: Value = serde_json::from_slice(&request(
        &package,
        &records,
        &config,
        &annotated_selection(),
    ))
    .unwrap();
    let identities: Vec<_> = graph["declarations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|record| record["identity"].as_str().unwrap())
        .collect();
    for identity in [
        "/published::router::endpoint",
        "/published::model::child",
        "/published::leaf",
    ] {
        assert!(
            identities.contains(&identity),
            "missing {identity}: {identities:?}"
        );
    }
    let mut policy = annotated_selection();
    if let ConsumerSelection::Annotated {
        member_annotations, ..
    } = &mut policy
    {
        member_annotations.push("/published::alternate".into());
    }
    let errors = prepare_declarations(
        &package,
        &records,
        &config,
        &policy,
        fallback_span(&package),
    )
    .unwrap_err();
    assert!(
        errors[0].message.contains("/published::base::old"),
        "{errors:?}"
    );
    assert_missing_interface_shapes(&package, &records, &config, &interface);
    fs::remove_dir_all(root).unwrap();
}

fn remove_library_source(package: &mut Package, records: &mut Vec<DeclarationMetadata>) {
    package.units.pop();
    package.library_source_ids.clear();
    records.retain(|record| record.identity.starts_with("/app::"));
}

fn mounting_app(source: &str) -> (Package, Vec<DeclarationMetadata>) {
    use crate::semantics::CompileTimeValue;

    let mut package = Package::implicit(
        "app.trn",
        concat!(
            "namespace app\n",
            "from /published import router\n",
            "public class root\n",
            "    public function mount router;\n",
            "        return instance router;\n",
        )
        .to_owned(),
    );
    package.units.push(crate::package::SourceUnit {
        relative_path: "published.trn".into(),
        source: SourceFile::new(12, "published.trn".into(), source.to_owned()),
        expected_namespace: None,
        prelude: true,
        role: SourceRole::Production,
    });
    package.library_source_ids.insert(12);
    let mut records = crate::semantics::analyze_declarations(&package)
        .unwrap()
        .into_consumer_declarations(&package.library_source_ids);
    for record in &mut records {
        match record.identity.as_str() {
            "/app::root" => mark(record, "/marks::root", CompileTimeValue::None),
            "/app::root::mount" => mark(record, "/marks::branch", CompileTimeValue::None),
            _ => {}
        }
    }
    (package, records)
}

#[test]
fn annotated_private_owners_keep_only_effective_markers() {
    let (_, root) = super::tests::temporary_package();
    let path = root.join("published.json");
    for (kind, relation) in [("class", "extends"), ("trait", "uses")] {
        let mut source = format!(
            r"namespace published
from /core/annotations import annotation, annotation-target
from /core/collections import list
@[annotation; targets = (list; (instance annotation-target::callable;))]
public class alternate
    value string = ''
private {kind} hidden-owner
    @[alternate; 'hidden payload']
    public function from-hidden int;
        return 7
    @[alternate; 'private helper']
    private function helper int;
        return 8
public class router {relation} hidden-owner
"
        );
        for overridden in [false, true] {
            if overridden {
                source.push_str("    public function from-hidden int;\n        return 9\n");
            }
            let library = Package::implicit("published.trn", source.clone());
            let interface = crate::declaration_interface(&library).unwrap();
            let json = interface.to_json().unwrap();
            assert!(!json.contains("hidden-owner"), "{json}");
            assert!(!json.contains("hidden payload") && !json.contains("private helper"));
            if kind == "class" {
                let router = interface
                    .declarations
                    .iter()
                    .find(|record| record.identity == "/published::router")
                    .unwrap();
                assert_eq!(router.contracts["base"], "<private>");
            }
            fs::write(&path, json).unwrap();
            let mut config = config(&[]);
            config.declarations_specified = false;
            let (mut package, mut records) = mounting_app(&source);
            assert_private_inheritance(&package, &records, &config, overridden);
            remove_library_source(&mut package, &mut records);
            config.interfaces.push(path.clone());
            assert_private_inheritance(&package, &records, &config, overridden);
        }
    }
    fs::remove_dir_all(root).unwrap();
}

fn assert_private_inheritance(
    package: &Package,
    records: &[DeclarationMetadata],
    config: &ConsumerConfig,
    overridden: bool,
) {
    // The inherited annotation is unrelated to this policy: selection must
    // succeed without publishing the hidden declaration or its origin.
    let bytes = request(package, records, config, &annotated_selection());
    let request = std::str::from_utf8(&bytes).unwrap();
    assert!(!request.contains("hidden-owner") && !request.contains("hidden payload"));
    let graph: Value = serde_json::from_slice(&bytes).unwrap();
    let router = graph["declarations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|record| record["identity"] == "/published::router")
        .unwrap();
    let links = &router["contracts"]["inherited_methods"];
    if overridden {
        assert_eq!(links, &json!([]));
    } else {
        assert_eq!(
            links,
            &json!([{"annotation_identities": ["/published::alternate"]}])
        );
    }
    for branch in [false, true] {
        let mut policy = annotated_selection();
        let ConsumerSelection::Annotated {
            branch_annotations,
            member_annotations,
            ..
        } = &mut policy
        else {
            unreachable!()
        };
        let markers = if branch {
            branch_annotations
        } else {
            member_annotations
        };
        markers.push("/published::alternate".into());
        let result =
            prepare_declarations(package, records, config, &policy, fallback_span(package));
        if overridden {
            let selected = result.unwrap();
            assert!(
                selected
                    .records
                    .iter()
                    .all(|record| !record.identity.ends_with("::from-hidden"))
            );
        } else {
            let errors = result.unwrap_err();
            assert_eq!(errors[0].code.as_ref(), "S2060");
            let message = &errors[0].message;
            assert!(
                message.contains("/published::router") && message.contains("inherited"),
                "{message}"
            );
            assert!(
                !message.contains("hidden-owner") && !message.contains("from-hidden"),
                "{message}"
            );
        }
    }
}

fn assert_missing_interface_shapes(
    package: &Package,
    records: &[DeclarationMetadata],
    config: &ConsumerConfig,
    interface: &crate::semantics::DeclarationInterface,
) {
    for (shape, expected) in [
        ("methods", "/published::router"),
        ("result", "/published::router::endpoint"),
        ("parameter", "/published::router::endpoint"),
        ("field", "/published::model::child"),
    ] {
        let mut old = interface.clone();
        for record in &mut old.declarations {
            if shape == "methods" && record.identity == "/published::router" {
                record
                    .contracts
                    .as_object_mut()
                    .unwrap()
                    .remove("inherited_methods");
            }
            if record.identity == "/published::router::endpoint" {
                let signature = record.signature.as_mut().unwrap();
                match shape {
                    "result" => {
                        signature.as_object_mut().unwrap().remove("result_shape");
                    }
                    "parameter" => {
                        signature["parameters"][0]
                            .as_object_mut()
                            .unwrap()
                            .remove("type_shape");
                    }
                    _ => {}
                }
            }
            if shape == "field" && record.identity == "/published::model" {
                record.fields[0]
                    .as_object_mut()
                    .unwrap()
                    .remove("type_shape");
            }
        }
        write_interface(&config.interfaces[0], &mut old);
        let errors = prepare_declarations(
            package,
            records,
            config,
            &annotated_selection(),
            fallback_span(package),
        )
        .unwrap_err();
        assert!(errors[0].message.contains(expected), "{errors:?}");
        assert!(
            errors[0]
                .message
                .contains("regenerate its declaration interface"),
            "{errors:?}"
        );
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
    let graph: serde_json::Value = serde_json::from_slice(&request(
        &package,
        &records,
        &config,
        &annotated_selection(),
    ))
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
        &ConsumerSelection::Files,
    ))
    .unwrap();
    assert_eq!(input["declarations"], json!([]));
}
