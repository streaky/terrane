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
        interfaces: Vec::new(),
    }
}

fn request(
    package: &Package,
    declarations: &[DeclarationMetadata],
    config: &ConsumerConfig,
    mode: ConsumerSelection,
) -> Vec<u8> {
    let (selected, _) =
        prepare_declarations(package, declarations, config, mode, fallback_span(package)).unwrap();
    consumer_input(package, config, &selected, mode, None, MAX_INPUT).unwrap()
}

#[test]
fn class_graph_request_follows_resolved_fields_not_signatures() {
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
    assert_eq!(
        &source
            [origin["start"].as_u64().unwrap() as usize..origin["end"].as_u64().unwrap() as usize],
        "validate"
    );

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
fn class_graph_request_does_not_expose_private_dependency_members() {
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
fn class_graph_rebases_exported_fields_and_requires_resolved_interface_metadata() {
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

    let (selected, external_sources) = prepare_declarations(
        &package,
        &[],
        &config,
        ConsumerSelection::ClassGraph,
        fallback_span(&package),
    )
    .unwrap();
    let field = selected
        .iter()
        .find(|record| record.identity == "/published::leaf::value")
        .unwrap();
    let origin = &field.origin;
    assert_ne!(origin.file, library.units[0].source.id());
    assert_eq!(
        external_sources[&origin.file].0.to_str(),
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
        ConsumerSelection::ClassGraph,
        fallback_span(&package),
    )
    .unwrap_err();
    assert!(
        failure.diagnostics[0]
            .message
            .contains("`/published::root::child`; regenerate")
    );
    let exact: Value =
        serde_json::from_slice(&request(&package, &[], &config, ConsumerSelection::Exact)).unwrap();
    assert_eq!(exact["declarations"][0]["identity"], "/published::root");
    fs::remove_dir_all(root).unwrap();
}
