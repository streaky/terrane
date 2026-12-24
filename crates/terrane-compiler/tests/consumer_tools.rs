use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use terrane_compiler::{Package, compile_package};

static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(0);

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "terrane-consumer-tools-{}-{}",
            std::process::id(),
            NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        Self(root)
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn caller(&self) -> Package {
        Package::load(self.0.join("app/package.toml")).unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn source_literal(value: &str) -> String {
    format!(
        "\"{}\"",
        value
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
            .replace('\r', "\\r")
            .replace('\t', "\\t")
            .replace('\0', "\\0")
            .replace('{', "{{")
            .replace('}', "}}")
    )
}

fn response(identity: &str, source: &str) -> String {
    serde_json::json!({
        "format": 1,
        "generated_sources": [{"identity": identity, "source": source}],
        "diagnostics": [],
    })
    .to_string()
}

fn leaf_response(result_type: &str, value: &str) -> String {
    let generated = format!(
        "namespace generated/result\npublic function answer {result_type};\n    return {value}\n"
    );
    let generated_response = response("answer", &generated);
    let seed = format!(
        "namespace generated/seed\npublic function response string;\n    return {}\n",
        source_literal(&generated_response)
    );
    response("seed", &seed)
}

fn leaf_source(result_type: &str, value: &str) -> String {
    format!(
        "namespace leaf-tool\nfunction main;\n    print; {}\nmain\n",
        source_literal(&leaf_response(result_type, value))
    )
}

#[test]
fn bundled_consumer_helpers_require_host_capabilities() {
    let fixture = Fixture::new();
    for (namespace, symbol, capabilities, missing) in [
        ("/core/build/consumer", "read-request", "", "process"),
        (
            "/core/build/consumer/cache",
            "source-cache",
            "\"process\"",
            "filesystem",
        ),
        (
            "/core/build/consumer/cache",
            "source-cache",
            "\"filesystem\"",
            "process",
        ),
    ] {
        fixture.write(
            "app/package.toml",
            &format!(
                "package = \"app\"\n[profile]\ncapabilities = [{capabilities}]\n[namespaces]\napp = \"src\"\n"
            ),
        );
        fixture.write(
            "app/src/main.trn",
            &format!("namespace app\nfrom {namespace} import {symbol}\nfunction main;\n    print; 'app'\n"),
        );
        let failure = compile_package(&fixture.caller()).unwrap_err();
        let diagnostic = &failure[0];
        assert_eq!(diagnostic.code, "S2032");
        assert!(diagnostic.message.contains(&format!(
            "forbids capability `{missing}` required by `{namespace}`"
        )));
    }
}

#[test]
fn bundled_source_cache_compiles_without_manifest_dependencies() {
    let fixture = Fixture::new();
    fixture.write(
        "app/package.toml",
        r#"package = "app"
prelude = false
[profile]
capabilities = ["filesystem", "process"]
[namespaces]
app = "src"
"#,
    );
    fixture.write(
        "app/src/main.trn",
        r#"namespace app
from /core/build/consumer import emit-source, read-request
from /core/build/consumer/cache import source-cache
from /core/collections import list
function main;
    request = read-request;
    inputs list of string = list; 'template contents'
    cache = instance source-cache; request, inputs
    source = cache.load;
    if source != none
        emit-source; 'output', source
    else
        fresh = "namespace generated\n"
        cache.store; fresh
        emit-source; 'output', fresh
main
"#,
    );
    compile_package(&fixture.caller()).unwrap();
}

fn write_graph_provider(fixture: &Fixture) {
    fixture.write(
        "provider/package.toml",
        r#"package = "example/provider"
artifact = "library"
[namespaces]
"example/provider" = "src"
[consumer-tools.schema]
path = "tool/package.toml"
selection = "class-graph"
"#,
    );
    fixture.write(
        "provider/src/main.trn",
        "namespace example/provider\npublic constant marker = true\n",
    );
    fixture.write(
        "provider/tool/package.toml",
        r#"package = "schema-tool"
prelude = false
[profile]
capabilities = ["process"]
[namespaces]
schema-tool = "src"
"#,
    );
    fixture.write(
        "provider/tool/src/main.trn",
        r#"namespace schema-tool
from /core/build/consumer import at, consumer-error, emit-error, emit-source, error-origin, get, quote-terrane-string, read-request, text
from /core/documents import document-value, make-document-none

function find-class document-value; declarations document-value, identity string
    index int = 0
    while index < (declarations.length;)
        declaration = at; declarations, index
        if (text; (get; declaration, 'identity')) == identity and (text; (get; declaration, 'kind')) == 'class'
            return declaration
        index = index + 1
    return make-document-none;

function main;
    try
        request = read-request;
        declarations = get; request, 'declarations'
        root = text; (at; (get; request, 'roots'), 0)
        record = find-class; declarations, root
        field = at; (get; record, 'fields'), 0
        outer = get; field, 'type_shape'
        inner = get; outer, 'element'
        element = get; inner, 'element'
        identity = text; (get; element, 'identity')
        target = find-class; declarations, identity
        member = at; (get; target, 'fields'), 0
        outer-kind = text; (get; outer, 'kind')
        inner-kind = text; (get; inner, 'kind')
        member-name = text; (get; member, 'name')
        member-type = text; (get; (get; member, 'type_shape'), 'name')
        schema = "{root} -> {outer-kind}({inner-kind}({identity})) -> {member-name}: {member-type}"
        literal = quote-terrane-string; schema
        emit-source; 'schema', "namespace generated/schema\npublic function describe string;\n    return {literal}\n"
    catch consumer-error as error
        emit-error; (error-origin;), error.message
main
"#,
    );
}

#[test]
fn exported_class_graph_tool_generates_schema_from_reachable_types() {
    let fixture = Fixture::new();
    write_graph_provider(&fixture);
    fixture.write(
        "app/package.toml",
        r#"package = "graph-app"
[namespaces]
graph-app = "src/app"
graph-model = "src/model"
[terrane-dependencies.example.provider]
path = "../provider"
[consumers.schema]
tool = "example/provider::schema"
declarations = ["/graph-app::root"]
"#,
    );
    fixture.write(
        "app/src/app/main.trn",
        r"namespace graph-app
from /core/collections import list
from /generated/schema import describe
from /graph-model import leaf as chosen

public class root
    children (list of chosen)|none = none

function main;
    print; (describe;)
main
",
    );
    fixture.write(
        "app/src/model/main.trn",
        "namespace graph-model\npublic class leaf\n    enabled bool = true\n",
    );

    compile_package(&fixture.caller()).expect("buildable graph tool supplies the app's schema");
    let generated =
        fs::read_to_string(fixture.0.join("app/.trn/generated/schema/schema.trn")).unwrap();
    assert_eq!(
        generated,
        concat!(
            "namespace generated/schema\npublic function describe string;\n",
            "    return \"/graph-app::root -> optional(list(/graph-model::leaf)) -> enabled: bool\"\n",
        ),
    );
}

fn transitive_fixture() -> (Fixture, &'static str) {
    let fixture = Fixture::new();
    fixture.write(
        "provider/package.toml",
        r#"package = "example/provider"
artifact = "library"
[namespaces]
"example/provider" = "src"
[consumer-tools]
generate = "consumer/package.toml"
leaf = "leaf/package.toml"
"#,
    );
    fixture.write(
        "provider/src/main.trn",
        "namespace example/provider\npublic function marker int;\n    return 0\n",
    );
    fixture.write(
        "provider/consumer/package.toml",
        r#"package = "primary-tool"
[namespaces]
primary-tool = "src"
[terrane-dependencies.example.provider]
path = ".."
[consumers.seed]
tool = "example/provider::leaf"
declarations = ["/primary-tool::main"]
"#,
    );
    fixture.write("provider/consumer/src/main.trn", "namespace primary-tool\nfrom /generated/seed import response\nfunction main;\n    print; (response;)\nmain\n");
    let leaf_manifest = r#"package = "leaf-tool"
[namespaces]
leaf-tool = "src"
"#;
    fixture.write("provider/leaf/package.toml", leaf_manifest);
    fixture.write("provider/leaf/src/main.trn", &leaf_source("int", "41"));
    fixture.write(
        "app/package.toml",
        r#"package = "consumer-app"
[namespaces]
consumer-app = "src"
[terrane-dependencies.example.provider]
path = "../provider"
[consumers.generate]
tool = "example/provider::generate"
declarations = ["/consumer-app::main"]
"#,
    );
    fixture.write("app/src/main.trn", "namespace consumer-app\nfrom /generated/result import answer\nfunction require-number; value int\n    print; value\nfunction main;\n    require-number; (answer;)\nmain\n");
    (fixture, leaf_manifest)
}

#[test]
fn git_consumer_and_nested_tools_rebuild_offline_without_changing_sources() {
    let (fixture, leaf_manifest) = transitive_fixture();
    // The nested tool reads its response at run time from a local crate in the
    // staged provider. A successful build alone cannot prove the path survives.
    fixture.write(
        "provider/leaf/package.toml",
        &format!("{leaf_manifest}[rust-dependencies.terrane-leaf-resource]\nversion = '=0.1.0'\n"),
    );
    fixture.write(
        "provider/leaf/.cargo/config.toml",
        "[net]\noffline = true\n[patch.crates-io]\nterrane-leaf-resource = { path = 'resource' }\n",
    );
    fixture.write(
        "provider/leaf/resource/Cargo.toml",
        "[package]\nname = 'terrane-leaf-resource'\nversion = '0.1.0'\nedition = '2024'\n",
    );
    fixture.write(
        "provider/leaf/resource/src/lib.rs",
        r#"pub fn emit() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/response.json");
    println!("{}", std::fs::read_to_string(path).unwrap());
}
"#,
    );
    fixture.write(
        "provider/leaf/resource/response.json",
        &leaf_response("int", "41"),
    );
    fixture.write(
        "provider/leaf/src/main.trn",
        "namespace leaf-tool\nfunction main;\n    rust\n        terrane_leaf_resource::emit();\n",
    );
    let repository = fixture.0.join("provider");
    let provider = fs::read_to_string(repository.join("package.toml")).unwrap();
    fixture.write(
        "provider/package.toml",
        &format!("{provider}escape = 'escape/package.toml'\n"),
    );
    fixture.write("provider/escape/package.toml",
        "package = 'escape'\n[namespaces]\nescape = 'src'\n[terrane-dependencies.example.outside]\npath = '../..'\n");
    fixture.write(
        "provider/escape/src/main.trn",
        "namespace escape\nfunction main;\n    return\n",
    );
    for args in [
        &["init", "--quiet"][..],
        &["add", "--force", "."],
        &[
            "-c",
            "user.name=Terrane Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "--quiet",
            "-m",
            "provider",
        ],
        &["tag", "v1.0.0"],
    ] {
        let output = std::process::Command::new("git")
            .args(args)
            .current_dir(&repository)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
    }
    let hash = terrane_compiler::source_tree_hash(&repository).unwrap();
    let manifest = fs::read_to_string(fixture.0.join("app/package.toml")).unwrap();
    let manifest = manifest.replace(
        "path = \"../provider\"",
        &format!(
            "git = {:?}\ntag = \"v1.0.0\"\nhash = {hash:?}",
            repository.to_string_lossy()
        ),
    );
    fixture.write("app/package.toml", &manifest);
    let cached = {
        let app = fixture.caller();
        compile_package(&app).unwrap();
        app.dependency_roots["example/provider"].clone()
    };
    let check_source = || {
        assert_eq!(terrane_compiler::source_tree_hash(&cached).unwrap(), hash);
        for root in ["", "consumer", "leaf"] {
            assert!(!cached.join(root).join(".trn").exists(), "{root}");
        }
    };
    check_source();
    fs::rename(repository, fixture.0.join("offline")).unwrap();
    let generated = fixture.0.join("app/.trn/generated/generate/answer.trn");
    fs::remove_file(&generated).unwrap();
    compile_package(&fixture.caller()).expect("verified provider available offline");
    assert!(fs::read_to_string(generated).unwrap().contains("return 41"));
    check_source();

    // Resolving an exported executable must not reset the provider's trust boundary.
    fixture.write(
        "app/package.toml",
        &manifest.replace("::generate", "::escape"),
    );
    let failure = Package::fetch(&fixture.0.join("app")).unwrap_err();
    assert!(
        failure.contains("escapes the verified package tree"),
        "{failure}"
    );
}

#[cfg(unix)]
#[test]
fn shared_host_tool_runs_concurrently_with_provider_cargo_config() {
    let (fixture, app_source) = editor_fixture();
    fixture.write("other/src/main.trn", app_source);
    fixture.write(
        "other/package.toml",
        &fs::read_to_string(fixture.0.join("app/package.toml")).unwrap(),
    );
    fixture.write(
        "provider/consumer/.cargo/config.toml",
        "[env]\nTERRANE_TEST_RENDEZVOUS = { value = '../gate.sock', force = true }\n",
    );
    fixture.write("provider/consumer/package.toml",
        "package = 'editor-tool'\n[namespaces]\neditor-tool = 'src'\n[rust-modules]\ngate = 'gate.rs'\n");
    fixture.write(
        "provider/consumer/src/main.trn",
        "namespace editor-tool\nfunction main;\n    rust\n        crate::gate::meet();\n",
    );
    // Whichever process arrives first cannot finish until the other starts.
    // A timeout turns a regressed producer lock into a failure, not a hung suite.
    fixture.write("provider/consumer/gate.rs", r##"
pub fn meet() {
    use std::os::unix::net::UnixDatagram;
    let path = env!("TERRANE_TEST_RENDEZVOUS");
    match UnixDatagram::bind(path) {
        Ok(socket) => {
            socket.set_read_timeout(Some(std::time::Duration::from_secs(15))).unwrap();
            assert_eq!(socket.recv(&mut [0]).unwrap(), 1);
        }
        Err(error) if error.kind() == std::io::ErrorKind::AddrInUse => {
            UnixDatagram::unbound().unwrap().send_to(b"x", path).unwrap();
        }
        Err(error) => panic!("{error}"),
    }
    println!("{}", r#"{"format":1,"generated_sources":[{"identity":"answer","source":"namespace generated/result\npublic function answer int;\n    return 42\n"}],"diagnostics":[]}"#);
}
"##);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            compile_package(&fixture.caller()).unwrap();
        });
        compile_package(&Package::load(fixture.0.join("other")).unwrap()).unwrap();
    });
    assert!(!fixture.0.join("provider/consumer/.trn/build").exists());
    for app in ["app", "other"] {
        let generated = fixture
            .0
            .join(app)
            .join(".trn/generated/generate/answer.trn");
        assert!(fs::read_to_string(generated).unwrap().contains("return 42"));
    }
}

#[cfg(unix)]
#[test]
fn editor_and_build_reuse_nested_tools_across_environments() {
    use std::os::unix::fs::MetadataExt as _;
    use terrane_compiler::prepare_package_for_tooling;
    use terrane_compiler::shared_cache::{Kind, directory};

    // A child changes the environment key without mutating other tests' inputs.
    const ROOT: &str = "TERRANE_TEST_EDITOR_TOOL_ROOT";
    if let Some(root) = std::env::var_os(ROOT) {
        let caller = Package::load(Path::new(&root).join("app/package.toml")).unwrap();
        let prepared = prepare_package_for_tooling(&caller, true).unwrap().unwrap();
        assert!(
            prepared
                .units
                .last()
                .unwrap()
                .source
                .text()
                .contains("return 41")
        );
        return;
    }

    let (fixture, _) = transitive_fixture();
    let caller = fixture.caller();
    let editor = || {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "editor_and_build_reuse_nested_tools_across_environments",
            ])
            .env(ROOT, &fixture.0)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
    };
    let paths = |prefix: &str| {
        [
            ("leaf", "compilation"),
            ("consumer", "declarations"),
            ("consumer", "compilation"),
        ]
        .map(|(tool, phase)| {
            let root = fixture
                .0
                .join(format!("provider/{tool}"))
                .canonicalize()
                .unwrap();
            directory(Kind::Phase, root.as_os_str().as_encoded_bytes())
                .unwrap()
                .join(format!("{prefix}{phase}.json"))
        })
    };
    // Hold the old inodes open so even a byte-identical atomic rewrite is visible.
    let retain = |paths: [PathBuf; 3]| {
        paths.map(|path| {
            let file = fs::File::open(&path).unwrap();
            (path, file)
        })
    };
    let unchanged = |entries: &[(PathBuf, fs::File); 3]| {
        for (path, file) in entries {
            assert_eq!(
                fs::metadata(path).unwrap().ino(),
                file.metadata().unwrap().ino(),
                "{path:?}"
            );
        }
    };

    compile_package(&caller).unwrap();
    let build = retain(paths(""));
    prepare_package_for_tooling(&caller, true).unwrap();
    assert!(paths("editor-tool-").iter().all(|path| !path.exists()));
    editor();
    let warm = retain(paths("editor-tool-"));
    compile_package(&caller).unwrap();
    editor();
    unchanged(&build);
    unchanged(&warm);

    fixture.write(
        "provider/leaf/src/main.trn",
        "namespace leaf-tool\nfunction main;\n    missing;\n",
    );
    let failure = prepare_package_for_tooling(&caller, true).unwrap_err();
    assert!(
        failure.iter().any(|diagnostic| diagnostic
            .message
            .contains("cannot compile consumer tool `leaf-tool`")),
        "{failure:?}"
    );
    unchanged(&build);
    unchanged(&warm);
    assert!(!fixture.0.join("app/.trn/cache/compilation.json").exists());
}

#[test]
fn transitive_tools_refresh_contracts_and_reject_action_cycles() {
    let (fixture, leaf_manifest) = transitive_fixture();

    compile_package(&fixture.caller()).expect("nested tools build without bootstrap");

    // No application edit: a leaf tool source change must rebuild both tool actions
    // and replace the generated callable contract seen by the caller.
    fixture.write(
        "provider/leaf/src/main.trn",
        &leaf_source("string", "'changed'"),
    );
    let failure = compile_package(&fixture.caller())
        .expect_err("updated generated type rejects int argument");
    assert!(
        failure
            .iter()
            .any(|diagnostic| diagnostic.code.as_ref() == "T0012"),
        "unexpected generated-contract failure: {failure:?}"
    );

    fixture.write("provider/leaf/src/main.trn", &leaf_source("int", "42"));
    compile_package(&fixture.caller()).expect("corrected tool output recovers");

    fixture.write("provider/leaf/package.toml", &format!("{leaf_manifest}\n[terrane-dependencies.example.provider]\npath = \"..\"\n[consumers.cycle]\ntool = \"example/provider::generate\"\ndeclarations = [\"/leaf-tool::main\"]\n"));
    let cycle = compile_package(&fixture.caller()).expect_err("actual tool action cycle rejects");
    assert!(
        cycle
            .iter()
            .any(|diagnostic| diagnostic.code.as_ref() == "S2060"
                && diagnostic.message.contains("build-action cycle"))
    );
    assert!(
        fixture
            .0
            .join(Path::new("app/.trn/generated/generate/answer.trn"))
            .is_file()
    );
}

fn write_editor_tool_provider(fixture: &Fixture, source: &str) {
    fixture.write(
        "provider/package.toml",
        r#"package = "example/provider"
artifact = "library"
[namespaces]
"example/provider" = "src"
[consumer-tools]
generate = "consumer/package.toml"
"#,
    );
    fixture.write(
        "provider/src/main.trn",
        "namespace example/provider\npublic function marker int;\n    return 0\n",
    );
    fixture.write(
        "provider/consumer/package.toml",
        r#"package = "editor-tool"
[namespaces]
editor-tool = "src"
"#,
    );
    fixture.write("provider/consumer/src/main.trn", source);
}

#[test]
fn file_only_export_accepts_omitted_declarations_and_receives_an_empty_list() {
    let fixture = Fixture::new();
    write_editor_tool_provider(
        &fixture,
        r#"namespace editor-tool
from /core/build/consumer import read-request, get, emit-source
function main;
    request = read-request;
    declarations = get; request, 'declarations'
    if (declarations.length;) == 0
        emit-source; 'answer', "namespace generated/result\npublic class answer\n    value int = 41\n"
    else
        emit-source; 'answer', "namespace generated/result\npublic function answer string;\n    return 'unexpected declarations'\n"
main
"#,
    );
    fixture.write(
        "provider/package.toml",
        r#"package = "example/provider"
artifact = "library"
[namespaces]
"example/provider" = "src"
[consumer-tools.generate]
path = "consumer/package.toml"
selection = "files"
"#,
    );
    fixture.write(
        "app/package.toml",
        r#"package = "consumer-app"
[namespaces]
consumer-app = "src"
[terrane-dependencies.example.provider]
path = "../provider"
[consumers.generate]
tool = "example/provider::generate"
"#,
    );
    fixture.write(
        "app/src/main.trn",
        "namespace consumer-app\nfrom /generated/result import answer\nfunction require-number; result answer\n    print; result.value\nfunction main;\n    require-number; (instance answer;)\nmain\n",
    );

    compile_package(&fixture.caller()).expect("file-only consumer runs without declarations");
    let generated =
        fs::read_to_string(fixture.0.join("app/.trn/generated/generate/answer.trn")).unwrap();
    assert_eq!(
        generated,
        "namespace generated/result\npublic class answer\n    value int = 41\n"
    );
}

fn write_annotated_provider(fixture: &Fixture) {
    write_editor_tool_provider(
        fixture,
        r#"namespace editor-tool
from /core/build/consumer import at, emit-source, get, read-request, text
from /core/documents import document-value, make-document-none

function find document-value; declarations document-value, identity string
    index int = 0
    while index < (declarations.length;)
        declaration = at; declarations, index
        if (text; (get; declaration, 'identity')) == identity
            return declaration
        index = index + 1
    return make-document-none;

function main;
    request = read-request;
    roots = get; request, 'roots'
    declarations = get; request, 'declarations'
    if roots.kind == 'none'
        if (declarations.length;) == 2 and (text; (get; (at; declarations, 0), 'identity')) == '/consumer-app::child' and (text; (get; (at; declarations, 1), 'identity')) == '/consumer-app::model'
            emit-source; 'answer', "namespace generated/result\npublic function answer int;\n    return 42\n"
        else
            emit-source; 'answer', "namespace generated/result\npublic function answer string;\n    return 'unexpected exact selection'\n"
        return
    mount = find; declarations, '/consumer-app::server::mount'
    endpoint = find; declarations, '/consumer-app::router::handle'
    model = find; declarations, '/consumer-app::model'
    child = find; declarations, '/consumer-app::child'
    described = find; declarations, '/consumer-app::described'
    hidden = find; declarations, '/consumer-app::hidden'
    opaque = find; declarations, '/consumer-app::opaque'
    mount-result = get; (get; mount, 'signature'), 'result_shape'
    signature = get; endpoint, 'signature'
    parameter = at; (get; signature, 'parameters'), 0
    result = get; signature, 'result_shape'
    field = at; (get; model, 'fields'), 0
    child-field = at; (get; child, 'fields'), 0
    if (roots.length;) == 1 and (text; (at; roots, 0)) == '/consumer-app::server' and (text; (get; mount-result, 'identity')) == '/consumer-app::router' and (text; (get; parameter, 'name')) == 'input' and (text; (get; (get; parameter, 'type_shape'), 'identity')) == '/consumer-app::model' and (text; (get; result, 'identity')) == '/consumer-app::model' and (text; (get; field, 'name')) == 'nested' and (text; (get; (get; (get; field, 'type_shape'), 'element'), 'identity')) == '/consumer-app::child' and (text; (get; child-field, 'name')) == 'value' and (text; (get; described, 'identity')) == '/consumer-app::described' and hidden.kind == 'none' and opaque.kind == 'none'
        emit-source; 'answer', "namespace generated/result\npublic function answer int;\n    return 41\n"
    else
        emit-source; 'answer', "namespace generated/result\npublic function answer string;\n    return 'unexpected selection'\n"
main
"#,
    );
    fixture.write(
        "provider/package.toml",
        r#"package = "example/provider"
artifact = "library"
[namespaces]
"example/provider" = "src"
[consumer-tools.generate]
path = "consumer/package.toml"
selection = "annotated"
root-annotation = "/example/provider::root"
branch-annotations = ["/example/provider::branch"]
member-annotations = ["/example/provider::member"]
descriptor-annotations = ["/example/provider::response"]
opaque-types = ["/consumer-app::opaque"]
"#,
    );
    fixture.write(
        "provider/src/main.trn",
        r"namespace example/provider
from /core/annotations import annotation, annotation-target, descriptor
from /core/collections import list
@[annotation; targets = (list; (instance annotation-target::class;))]
public class root
@[annotation; targets = (list; (instance annotation-target::callable;))]
public class branch
@[annotation; targets = (list; (instance annotation-target::callable;))]
public class member
@[annotation; targets = (list; (instance annotation-target::callable;))]
public class response
    target descriptor

    function construct; target descriptor
        this.target = target

@[root;]
public class dependency-root
",
    );
}

#[test]
fn annotated_export_discovers_root_and_reachable_signatures() {
    let fixture = Fixture::new();
    write_annotated_provider(&fixture);
    fixture.write(
        "app/package.toml",
        r#"package = "consumer-app"
[namespaces]
consumer-app = "src"
[terrane-dependencies.example.provider]
path = "../provider"
[consumers.generate]
tool = "example/provider::generate"
"#,
    );
    let source = r"namespace consumer-app
from /example/provider import root, branch, member, response
from /generated/result import answer

@[root;]
public class server
    @[branch;]
    public function mount router;
        return instance router;
public class router
    @[member;]
    @[response; target = described]
    public function handle model; input model
        return input
public class model
    nested child|none = none
    boundary opaque|none = none
public class child
    value int = 0
public class opaque
    hidden hidden|none = none
public class hidden
    value int = 0
public class described
    value int = 0
function main;
    print; (answer;)
main
";
    fixture.write("app/src/main.trn", source);

    compile_package(&fixture.caller()).expect("annotated consumer discovers the reachable graph");
    let generated =
        fs::read_to_string(fixture.0.join("app/.trn/generated/generate/answer.trn")).unwrap();
    assert_eq!(
        generated,
        "namespace generated/result\npublic function answer int;\n    return 41\n"
    );

    fixture.write("app/src/main.trn", &source.replace("@[root;]\n", ""));
    let failure =
        compile_package(&fixture.caller()).expect_err("the dependency cannot supply the root");
    assert!(
        failure
            .iter()
            .any(|diagnostic| diagnostic.message.contains("no application-owned class")),
        "{failure:?}"
    );

    fixture.write(
        "app/package.toml",
        r#"package = "consumer-app"
[namespaces]
consumer-app = "src"
[terrane-dependencies.example.provider]
path = "../provider"
[consumers.generate]
tool = "example/provider::generate"
declarations = ["/consumer-app::child", "/consumer-app::model"]
"#,
    );
    compile_package(&fixture.caller()).expect("explicit annotated selection needs no root");
    let generated =
        fs::read_to_string(fixture.0.join("app/.trn/generated/generate/answer.trn")).unwrap();
    assert_eq!(
        generated,
        "namespace generated/result\npublic function answer int;\n    return 42\n"
    );
}

#[test]
fn mounted_public_router_diagnoses_a_private_base_handler() {
    let fixture = Fixture::new();
    write_annotated_provider(&fixture);
    fixture.write(
        "provider/src/routes.trn",
        r"namespace example/provider
private class hidden-base
    @[member;]
    public function from-hidden int;
        return 7
public class hidden-router extends hidden-base
",
    );
    fixture.write(
        "app/package.toml",
        r#"package = "consumer-app"
[namespaces]
consumer-app = "src"
[terrane-dependencies.example.provider]
path = "../provider"
[consumers.generate]
tool = "example/provider::generate"
"#,
    );
    fixture.write(
        "app/src/main.trn",
        r"namespace consumer-app
from /example/provider import root, branch, hidden-router
@[root;]
public class server
    @[branch;]
    public function mount hidden-router;
        return instance hidden-router;
function main;
    router = instance hidden-router;
    print; (router.from-hidden;)
main
",
    );
    let errors = compile_package(&fixture.caller()).expect_err("inherited handler must diagnose");
    let diagnostic = &errors[0];
    assert_eq!(diagnostic.code.as_ref(), "S2060");
    assert!(
        diagnostic
            .message
            .contains("/example/provider::hidden-router")
            && diagnostic.message.contains("inherited annotated method")
            && !diagnostic.message.contains("hidden-base")
            && !diagnostic.message.contains("from-hidden")
            && !diagnostic.message.contains("routes.trn"),
        "{errors:?}"
    );
}

#[test]
fn legacy_exact_export_rejects_omitted_declarations() {
    let fixture = Fixture::new();
    write_editor_tool_provider(&fixture, "namespace editor-tool\nfunction main;\nmain\n");
    fixture.write(
        "app/package.toml",
        r#"package = "consumer-app"
[namespaces]
consumer-app = "src"
[terrane-dependencies.example.provider]
path = "../provider"
[consumers.generate]
tool = "example/provider::generate"
"#,
    );
    fixture.write(
        "app/src/main.trn",
        "namespace consumer-app\nfunction main;\nmain\n",
    );

    let failure = compile_package(&fixture.caller())
        .expect_err("legacy exact tool requires explicit declaration identities");
    assert!(
        failure.iter().any(|diagnostic| diagnostic
            .message
            .contains("consumer `generate` requires non-empty declaration identities")),
        "{failure:?}"
    );
}

#[test]
fn invalid_consumer_configs_precede_analysis_and_execution() {
    let fixture = Fixture::new();
    write_editor_tool_provider(&fixture, "namespace editor-tool\nfunction main;\nmain\n");
    fixture.write(
        "app/src/main.trn",
        "namespace consumer-app\npublic function broken missing-type;\n    return none\n",
    );
    for (selection, root, expected) in [
        ("exact", "", "requires non-empty declaration identities"),
        (
            "class-graph",
            "",
            "requires non-empty declaration identities",
        ),
        (
            "exact",
            "root = \"/consumer-app::broken\"\n",
            "may specify `root` only for automatic annotated selection",
        ),
    ] {
        fixture.write(
            "provider/package.toml",
            &format!(
                "package = \"example/provider\"\nartifact = \"library\"\n[namespaces]\n\"example/provider\" = \"src\"\n[consumer-tools.generate]\npath = \"consumer/package.toml\"\nselection = \"{selection}\"\n"
            ),
        );
        fixture.write(
            "app/package.toml",
            &format!(
                "package = \"consumer-app\"\n[namespaces]\nconsumer-app = \"src\"\n[terrane-dependencies.example.provider]\npath = \"../provider\"\n[consumers.generate]\ntool = \"example/provider::generate\"\n{root}"
            ),
        );
        let failure = compile_package(&fixture.caller()).expect_err("invalid config fails first");
        assert!(
            failure
                .iter()
                .any(|diagnostic| diagnostic.message.contains(expected)),
            "{selection}: {failure:?}"
        );
        assert!(
            !failure
                .iter()
                .any(|diagnostic| diagnostic.message.contains("missing-type")),
            "{failure:?}"
        );
    }

    fixture.write(
        "app/src/main.trn",
        "namespace consumer-app\nfunction main;\nmain\n",
    );
    fixture.write(
        "app/package.toml",
        r#"package = "consumer-app"
[namespaces]
consumer-app = "src"
[terrane-dependencies.example.provider]
path = "../provider"
[consumers.earlier]
command = "/bin/sh"
args = ["-c", """cat >/dev/null; touch ran; printf '%s' '{"format":1,"generated_sources":[],"diagnostics":[]}'"""]
declarations = ["/consumer-app::main"]
[consumers.later]
tool = "example/provider::generate"
"#,
    );
    let failure = compile_package(&fixture.caller()).expect_err("later invalid config fails");
    assert!(
        failure.iter().any(|diagnostic| diagnostic
            .message
            .contains("requires non-empty declaration identities")),
        "{failure:?}"
    );
    assert!(!fixture.0.join("app/ran").exists(), "earlier consumer ran");
}

fn editor_fixture() -> (Fixture, &'static str) {
    let fixture = Fixture::new();
    write_editor_tool_provider(
        &fixture,
        r#"namespace editor-tool
from /core/build/consumer import read-request, get, at, text, emit-source
from /core/filesystem import filesystem-capability, filesystem-read-bounded
from /core/filesystem/paths import path
from /core/encodings import utf8
function main;
    request = read-request;
    declaration = at; (get; request, 'declarations'), 0
    authority = filesystem-capability;
    loaded = filesystem-read-bounded; authority, (instance path; 'mode.txt'), 32
    mode = loaded.data.decode; utf8
    if (text; (get; declaration, 'documentation')) == 'integer' and mode == 'integer'
        emit-source; 'answer', "namespace generated/result\npublic function answer int;\n    return 41\n"
    else
        emit-source; 'answer', "namespace generated/result\npublic function answer string;\n    return 'changed'\n"
main
"#,
    );
    fixture.write(
        "app/package.toml",
        r#"package = "consumer-app"
[namespaces]
consumer-app = "src"
[terrane-dependencies.example.provider]
path = "../provider"
[consumers.generate]
tool = "example/provider::generate"
declarations = ["/consumer-app::main"]
"#,
    );
    let original = "namespace consumer-app\nfrom /generated/result import answer\nfunction require-number; value int\n    print; value\n@[doc; integer]\nfunction main;\n    require-number; (answer;)\nmain\n";
    fixture.write("app/src/main.trn", original);
    fixture.write("app/mode.txt", "integer");
    fixture.write(
        "app/.trn/generated/retained/build.trn",
        "retained build output",
    );
    (fixture, original)
}

fn open_editor_snapshot(
    engine: &mut terrane_compiler::tooling::ToolingEngine,
    fixture: &Fixture,
    text: &str,
    trusted: bool,
    generated: bool,
) -> terrane_compiler::tooling::SnapshotMetadata {
    use terrane_compiler::tooling::{SnapshotOptions, SourceInput};
    let manifest_path = fixture.0.join("app/package.toml");
    engine
        .open_snapshot(
            vec![SourceInput {
                uri: format!("file://{}", fixture.0.join("app/src/main.trn").display()),
                text: text.to_owned(),
            }],
            Some(SourceInput {
                uri: format!("file://{}", manifest_path.display()),
                text: fs::read_to_string(&manifest_path).unwrap(),
            }),
            None,
            SnapshotOptions {
                semantic: true,
                allow_consumer_execution: trusted,
                generated,
                ..SnapshotOptions::default()
            },
        )
        .unwrap()
}

fn assert_generated_definition(
    fixture: &Fixture,
    engine: &terrane_compiler::tooling::ToolingEngine,
    snapshot: &str,
    generated_uri: &str,
) {
    let generated_path = Path::new(generated_uri.strip_prefix("file://").unwrap());
    assert!(generated_path.starts_with(fixture.0.join("app/.trn/editor-generated")));
    assert_eq!(
        engine
            .generated_source_snapshot(generated_uri, &fs::read_to_string(generated_path).unwrap())
            .unwrap()
            .snapshot_id,
        snapshot
    );
}

#[test]
fn editor_consumers_track_overlays_and_external_inputs_without_build_writes() {
    use terrane_compiler::tooling::{Availability, ToolingEngine};
    let (fixture, original) = editor_fixture();
    let report = "app/.trn/terrane-projection.generated.trn";
    fixture.write(report, "inventory from the on-disk build");
    let app_path = fixture.0.join("app/src/main.trn");
    let app_uri = format!("file://{}", app_path.display());
    let open = |engine: &mut ToolingEngine, text: &str, trusted, generated| {
        open_editor_snapshot(engine, &fixture, text, trusted, generated)
    };
    let mut engine = ToolingEngine::default();
    let untrusted = open(&mut engine, original, false, false);
    let diagnostics = engine
        .syntax(&untrusted.snapshot_id, &app_uri, None)
        .unwrap()
        .diagnostics;
    assert!(diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "S2060"
            && diagnostic.span.is_none()
            && diagnostic.message.contains("package.toml")
            && diagnostic.message.contains("generate")
    }));
    assert!(!fixture.0.join("provider/consumer/.trn").exists());

    let accepted = open(&mut engine, original, true, false);
    let diagnostics = engine
        .syntax(&accepted.snapshot_id, &app_uri, None)
        .unwrap()
        .diagnostics;
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    let call = original.rfind("answer").unwrap();
    let Availability::Known(definition) = engine
        .definition(&accepted.snapshot_id, &app_uri, call + 1)
        .unwrap()
    else {
        panic!("generated callable definition resolves");
    };
    assert_generated_definition(&fixture, &engine, &accepted.snapshot_id, &definition.uri);
    let Availability::Known(references) = engine
        .references(&accepted.snapshot_id, &app_uri, call + 1)
        .unwrap()
    else {
        panic!("generated callable references resolve");
    };
    assert!(
        references
            .iter()
            .any(|location| location.uri == app_uri && location.span.start == call)
    );

    let overlay = original.replace("@[doc; integer]", "@[doc; text]");
    let changed = open(&mut engine, &overlay, true, false);
    assert_ne!(changed.snapshot_id, accepted.snapshot_id);
    let type_error = |engine: &ToolingEngine, snapshot: &str| {
        engine
            .syntax(snapshot, &app_uri, None)
            .unwrap()
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "T0012")
    };
    assert!(type_error(&engine, &changed.snapshot_id));
    assert_eq!(fs::read_to_string(&app_path).unwrap(), original);
    assert_eq!(
        engine
            .definition(&accepted.snapshot_id, &app_uri, call + 1)
            .unwrap(),
        Availability::Known(definition)
    );

    let restored = open(&mut engine, original, true, false);
    assert_eq!(restored.snapshot_id, accepted.snapshot_id);
    // Identical declaration inputs do not authorize caching the tool's result.
    fixture.write("app/mode.txt", "text");
    let external = open(&mut engine, original, true, false);
    assert_ne!(external.snapshot_id, accepted.snapshot_id);
    assert!(type_error(&engine, &external.snapshot_id));
    fixture.write("app/mode.txt", "integer");
    let recovered = open(&mut engine, original, true, false);
    assert_eq!(recovered.snapshot_id, accepted.snapshot_id);
    let recovered_diagnostics = engine
        .editor_diagnostics(&recovered.snapshot_id, &app_uri)
        .unwrap();
    assert!(
        recovered_diagnostics.is_empty(),
        "{recovered_diagnostics:?}"
    );
    let generated = open(&mut engine, original, true, true);
    assert!(matches!(generated.build_id, Availability::Known(_)));
    assert_eq!(
        fs::read_to_string(fixture.0.join(report)).unwrap(),
        "inventory from the on-disk build"
    );
    assert_eq!(
        fs::read_to_string(fixture.0.join("app/.trn/generated/retained/build.trn")).unwrap(),
        "retained build output"
    );
    assert!(
        !fixture
            .0
            .join("app/.trn/generated/generate/answer.trn")
            .exists()
    );
}

#[test]
fn compiled_consumer_reports_nested_error_in_later_tool_source() {
    let (fixture, _) = editor_fixture();
    // The valid tool entry point in main.trn is discovered first.
    let broken = "provider/consumer/src/z-broken.trn";
    fixture.write(
        broken,
        "namespace editor-tool\n\nfunction broken string;\n    return 'unterminated\n",
    );
    let path = fixture.0.join(broken).canonicalize().unwrap();
    let failure = compile_package(&fixture.caller()).expect_err("the consumer tool must fail");
    let expected = format!(
        "cannot compile consumer tool `editor-tool`:\n{}:4:12: error[L0007]: unterminated string literal",
        path.display()
    );
    assert!(
        failure
            .iter()
            .any(|diagnostic| diagnostic.code == "S2060" && diagnostic.message == expected),
        "{failure:?}"
    );
}

#[test]
fn editor_reports_consumer_build_errors_at_their_real_origin() {
    use terrane_compiler::tooling::ToolingEngine;
    let (fixture, original) = editor_fixture();
    let app_uri = format!("file://{}", fixture.0.join("app/src/main.trn").display());
    let mut engine = ToolingEngine::default();
    fixture.write(
        "provider/consumer/src/main.trn",
        "namespace editor-tool\nfunction main;\n    unknown-generator;\nmain\n",
    );
    let failed = open_editor_snapshot(&mut engine, &fixture, original, true, false);
    let tool_path = fixture
        .0
        .join("provider/consumer/src/main.trn")
        .display()
        .to_string();
    let diagnostics = engine
        .syntax(&failed.snapshot_id, &app_uri, None)
        .unwrap()
        .diagnostics;
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.severity == "error"
                && diagnostic.message.contains(&tool_path)
                && diagnostic.span.as_ref().is_some_and(|span| span.start == 0)),
        "{diagnostics:?}"
    );
}

fn editor_files(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut files = Vec::new();
    for entry in fs::read_dir(root).unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_dir() {
            files.extend(editor_files(&entry.path()));
        } else if entry.file_type().unwrap().is_file() {
            files.push((entry.path(), fs::read(entry.path()).unwrap()));
        }
    }
    files.sort();
    files
}

#[cfg(unix)]
#[test]
fn symlinked_encoded_workspace_keeps_authored_rename_identity() {
    use terrane_compiler::tooling::{SnapshotOptions, SourceInput, ToolingEngine};
    let fixture = Fixture::new();
    let text = "namespace alias-app\nfunction answer int;\n    return 42\nfunction main;\n    print; (answer;)\n";
    fixture.write(
        "real/package.toml",
        "package = 'alias-app'\n[namespaces]\nalias-app = 'src'\n",
    );
    fixture.write("real/src/main.trn", text);
    std::os::unix::fs::symlink(fixture.0.join("real"), fixture.0.join("alias space #")).unwrap();
    let uri = format!(
        "file://{}",
        fixture.0.join("alias space #/src/main.trn").display()
    )
    .replace(' ', "%20")
    .replace('#', "%23");
    let manifest_uri = format!(
        "file://{}",
        fixture.0.join("alias space #/package.toml").display()
    )
    .replace(' ', "%20")
    .replace('#', "%23");
    let mut engine = ToolingEngine::default();
    let snapshot = engine
        .open_snapshot(
            vec![SourceInput {
                uri: uri.clone(),
                text: text.to_owned(),
            }],
            Some(SourceInput {
                uri: manifest_uri,
                text: fs::read_to_string(fixture.0.join("real/package.toml")).unwrap(),
            }),
            None,
            SnapshotOptions {
                semantic: true,
                ..SnapshotOptions::default()
            },
        )
        .unwrap();
    assert_eq!(
        snapshot
            .sources
            .iter()
            .filter(|source| source.uri.ends_with("/src/main.trn"))
            .count(),
        1
    );
    let proposal = engine
        .propose_rename(
            &snapshot.snapshot_id,
            &uri,
            text.find("answer").unwrap() + 1,
            "renamed",
        )
        .unwrap();
    assert!(
        proposal.preview_diagnostics.is_empty(),
        "{:?}",
        proposal.preview_diagnostics
    );
    assert_eq!(proposal.replacements.len(), 2);
    assert!(
        proposal
            .replacements
            .iter()
            .all(|replacement| replacement.uri == uri)
    );
}

#[test]
fn editor_collection_preserves_live_engines_and_untracked_files() {
    use terrane_compiler::tooling::{Availability, ToolingEngine};
    let (fixture, original) = editor_fixture();
    let uri = format!("file://{}", fixture.0.join("app/src/main.trn").display());
    let mut first = ToolingEngine::default();
    let mut second = ToolingEngine::default();
    let first_snapshot = open_editor_snapshot(&mut first, &fixture, original, true, false);
    let second_snapshot = open_editor_snapshot(&mut second, &fixture, original, true, false);
    let definition_path = |engine: &ToolingEngine, snapshot: &str| {
        let Availability::Known(definition) = engine
            .definition(snapshot, &uri, original.rfind("answer").unwrap() + 1)
            .unwrap()
        else {
            panic!("generated definition resolves");
        };
        PathBuf::from(definition.uri.strip_prefix("file://").unwrap())
    };
    let first_path = definition_path(&first, &first_snapshot.snapshot_id);
    let second_path = definition_path(&second, &second_snapshot.snapshot_id);
    assert_ne!(first_path, second_path);
    let user_file = first_path.with_file_name("user.txt");
    fs::write(&user_file, "preserve me").unwrap();
    first.close_snapshot(&first_snapshot.snapshot_id).unwrap();
    assert!(!first_path.exists());
    assert_eq!(fs::read_to_string(&user_file).unwrap(), "preserve me");
    assert!(second_path.is_file());
    drop(second);
    assert!(!second_path.exists());
    assert_eq!(fs::read_to_string(&user_file).unwrap(), "preserve me");
}

#[test]
fn editor_previews_validate_generated_types_without_publishing() {
    use terrane_compiler::tooling::ToolingEngine;
    let (fixture, original) = editor_fixture();
    let app_uri = format!("file://{}", fixture.0.join("app/src/main.trn").display());
    let mut engine = ToolingEngine::default();
    let accepted = open_editor_snapshot(&mut engine, &fixture, original, true, false);
    let before_preview = editor_files(&fixture.0.join("app/.trn/editor-generated"));
    let metadata_start = original.find("@[doc; integer]").unwrap();
    let preview = engine
        .propose_edits(
            &accepted.snapshot_id,
            vec![terrane_compiler::tooling::Replacement {
                uri: app_uri.clone(),
                span: terrane_compiler::tooling::PublicSpan {
                    start: metadata_start,
                    end: metadata_start + "@[doc; integer]".len(),
                },
                text: "@[doc; text]".to_owned(),
            }],
        )
        .unwrap();
    assert!(
        preview
            .preview_diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "T0012")
    );
    assert_eq!(
        editor_files(&fixture.0.join("app/.trn/editor-generated")),
        before_preview
    );
}

#[test]
fn editor_preview_reports_rejected_external_declaration_origin() {
    // The editor must run in the caller's root without changing other tests' cwd.
    const CHILD: &str = "TERRANE_TEST_EXTERNAL_ORIGIN_CHILD";
    const COMPLETED: &str = "checked publisher-relative diagnostic in caller root";
    if std::env::var_os(CHILD).is_none() {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "editor_preview_reports_rejected_external_declaration_origin",
                "--nocapture",
            ])
            .env(CHILD, "1")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            String::from_utf8_lossy(&output.stdout)
                .lines()
                .any(|line| line == COMPLETED),
            "child exited without exercising the regression: {}",
            String::from_utf8_lossy(&output.stdout)
        );
        return;
    }
    check_external_origin_in_caller_root();
    println!("{COMPLETED}");
}

fn external_origin_fixture() -> (Fixture, &'static str) {
    let fixture = Fixture::new();
    write_editor_tool_provider(
        &fixture,
        r#"namespace editor-tool
from /core/build/consumer import at, emit-error, get, read-request, text

function main;
    request = read-request;
    declarations = get; request, 'declarations'
    caller = at; declarations, 0
    if (text; (get; caller, 'documentation')) == 'reject'
        published = at; declarations, 1
        emit-error; published, 'published model rejected'
    else
        print; '{"format":1,"generated_sources":[],"diagnostics":[]}'
main
"#,
    );
    fixture.write(
        "published/package.toml",
        r#"package = "published"
artifact = "library"
[namespaces]
published = "src"
"#,
    );
    fixture.write(
        "published/src/main.trn",
        "namespace published\n@[doc; Published model]\npublic class model\n    value string\n",
    );
    let published = Package::load(fixture.0.join("published/package.toml")).unwrap();
    let interface = terrane_compiler::declaration_interface(&published).unwrap();
    fixture.write("app/published.json", &interface.to_json().unwrap());
    fixture.write(
        "app/package.toml",
        r#"package = "consumer-app"
[namespaces]
consumer-app = "src"
[terrane-dependencies.example.provider]
path = "../provider"
[consumers.generate]
tool = "example/provider::generate"
declarations = ["/consumer-app::main", "/published::model"]
interfaces = ["published.json"]
"#,
    );
    let original = "namespace consumer-app\n@[doc; accept]\nfunction main;\nmain\n";
    fixture.write("app/src/main.trn", original);
    (fixture, original)
}

fn check_external_origin_in_caller_root() {
    use terrane_compiler::tooling::{PublicSpan, Replacement, ToolingEngine};

    let (fixture, original) = external_origin_fixture();
    std::env::set_current_dir(fixture.0.join("app")).unwrap();
    let app_uri = format!("file://{}", fixture.0.join("app/src/main.trn").display());
    let mut engine = ToolingEngine::default();
    let accepted = open_editor_snapshot(&mut engine, &fixture, original, true, false);
    let diagnostics = engine
        .syntax(&accepted.snapshot_id, &app_uri, None)
        .unwrap()
        .diagnostics;
    assert!(diagnostics.is_empty(), "{diagnostics:?}");

    let start = original.find("accept").unwrap();
    let preview = engine
        .propose_edits(
            &accepted.snapshot_id,
            vec![Replacement {
                uri: app_uri.clone(),
                span: PublicSpan {
                    start,
                    end: start + "accept".len(),
                },
                text: "reject".to_owned(),
            }],
        )
        .unwrap();
    let [diagnostic] = preview.preview_diagnostics.as_slice() else {
        panic!(
            "expected one rejection, got {:?}",
            preview.preview_diagnostics
        );
    };
    assert_eq!(diagnostic.code, "S2061");
    assert_eq!(
        diagnostic.message,
        "in `src/main.trn`: published model rejected"
    );
    assert_eq!(diagnostic.span, None);
    assert!(!preview.semantic_reanalysis);

    let rejected = open_editor_snapshot(
        &mut engine,
        &fixture,
        &original.replace("accept", "reject"),
        true,
        false,
    );
    let snapshot = engine
        .syntax(&rejected.snapshot_id, &app_uri, None)
        .unwrap();
    assert!(
        snapshot
            .diagnostics
            .iter()
            .any(|d| d.code == diagnostic.code
                && d.message == diagnostic.message
                && d.span.is_none()),
        "{:?}",
        snapshot.diagnostics
    );
}
