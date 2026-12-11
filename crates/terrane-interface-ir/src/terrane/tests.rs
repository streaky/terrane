use crate::{Kind, Receiver, Type};

use super::{read_terrane, render_terrane};

#[test]
fn preserves_contracts_dependencies_and_raw_documentation() {
    let source = concat!(
        "namespace db/query\r\n",
        "from ../model import\r\n\tRow as RemoteRow,\r\n\tRecords\r\n",
        "from /db/query import Storage as Store\r\n\r\n",
        "@[doc; Keeps [nested brackets] and # markers.]\r\n",
        "public interface Storage of (DB)\r\n",
        "\tassociated type Row\r\n",
        "\t@[doc;\r\n\t\tFirst line  \r\n \t\r\n\t\t] is payload\r\n\t]\r\n",
        "\tpublic mutable async function query of (T implements Records) list of (DB.Row|none) throws /db/model/Error; (\r\n",
        "\t\trow mutable ref T.Row, histories History of (T.Row, list of RemoteRow)\r\n",
        "\t)\r\n",
        "\tconsuming function release;\r\n\r\n",
        "public class Error implements throwable, Store of (RemoteRow)\r\n",
        "    public static function create Error; message string\r\n",
        "namespace db/model\r\npublic function current;\r\n",
    );
    let interface = read_terrane(source).unwrap();
    let namespace = &interface.namespaces["db/query"];
    assert_eq!(namespace.imports["RemoteRow"], "/db/model/Row");
    assert_eq!(namespace.imports["Store"], "/db/query/Storage");
    let storage = &namespace.declarations["Storage"];
    assert_eq!(
        storage.docs.as_deref(),
        Some("Keeps [nested brackets] and # markers.")
    );
    let Kind::Interface(owner) = &storage.kind else {
        panic!("expected an interface")
    };
    assert!(owner.associated.contains("Row"));
    assert_eq!(
        owner.methods["release"].function.receiver,
        Receiver::Consuming
    );
    let query = &owner.methods["query"];
    assert_eq!(
        query.docs.as_deref(),
        Some("First line  \n \t\n] is payload")
    );
    assert_eq!(query.function.receiver, Receiver::Mutable);
    assert!(query.function.is_async);
    assert_eq!(
        query.function.generics[0].bounds,
        vec![Type::Named("Records".into())]
    );
    assert_eq!(
        query.function.throws,
        Some(Type::Named("/db/model/Error".into()))
    );
    assert_eq!(
        query.function.result,
        Some(Type::List(Box::new(Type::Optional(Box::new(
            Type::Associated(Box::new(Type::Named("DB".into())), "Row".into())
        )))))
    );
    let Kind::Class(error) = &namespace.declarations["Error"].kind else {
        panic!("expected a class")
    };
    assert_eq!(
        error.implements,
        vec![
            Type::Named("throwable".into()),
            Type::Apply("Store".into(), vec![Type::Named("RemoteRow".into())])
        ]
    );
    assert_eq!(error.methods["create"].function.receiver, Receiver::Static);

    let rendered = render_terrane(&interface).unwrap();
    assert!(rendered.starts_with("namespace db/model\n"));
    let reopened = read_terrane(&rendered).unwrap();
    assert_eq!(reopened, interface);
    assert_eq!(render_terrane(&reopened).unwrap(), rendered);
}

#[test]
fn preserves_ref_option_and_associated_projection_precedence() {
    let ir = read_terrane(
        "namespace ns\nfunction check (throws); first ref (T|none), second ref T|none, third (ref T).Item, fourth ref Box of (T).Item\n",
    ).unwrap();
    let Kind::Function(f) = &ir.namespaces["ns"].declarations["check"].kind else {
        panic!("expected a function")
    };
    let named_t = || Type::Named("T".into());
    let optional = |t| Type::Optional(Box::new(t));
    let reference = |t| Type::Ref(Box::new(t));
    let item = |t| Type::Associated(Box::new(t), "Item".into());
    assert_eq!(f.params[0].ty, reference(optional(named_t())));
    assert_eq!(f.params[1].ty, optional(reference(named_t())));
    assert_eq!(f.params[2].ty, item(reference(named_t())));
    assert_eq!(
        f.params[3].ty,
        reference(item(Type::Apply("Box".into(), vec![named_t()])))
    );
    assert_eq!(read_terrane(&render_terrane(&ir).unwrap()).unwrap(), ir);
}

#[test]
fn rejects_semantics_the_interface_cannot_carry() {
    for (source, location, diagnostic) in [
        (
            "interface I\n    function f;\n        return none",
            "line 4, column 9:",
            "interface methods do not support source bodies",
        ),
        (
            "function f;\n    first;\n  second;",
            "line 4, column 3:",
            "invalid function body dedent",
        ),
        (
            "class C\n    function f;\n        return\n      function g;",
            "line 5, column 7:",
            "invalid function body dedent",
        ),
        (
            "class C\n    associated type Item\n        return",
            "line 4, column 9:",
            "members must align",
        ),
        (
            "function f;\n    return\u{2028}hidden",
            "line 3, column 5:",
            "must use LF line breaks",
        ),
        ("private function f;", "line 2, column 1:", "only public"),
        (
            "class C\n    associated type Item = int",
            "line 3, column 26:",
            "bindings and bounds",
        ),
        (
            "function f; x int = 1",
            "line 2, column 19:",
            "defaults and variadics",
        ),
        (
            "function f A|B;",
            "line 2, column 14:",
            "only optional unions",
        ),
        (
            "function f; x shared ref Row",
            "line 2, column 15:",
            "distinct from `ref`",
        ),
        (
            "@[doc; detached]\n\nfunction f;",
            "line 2, column 1:",
            "immediately precede",
        ),
        (
            "from /a import B as C\nfrom /b import B as C",
            "line 3, column 16:",
            "already bound",
        ),
    ] {
        let err = read_terrane(&format!("namespace ns\n{source}\n")).unwrap_err();
        assert!(
            err.starts_with(location) && err.contains(diagnostic),
            "{err}"
        );
    }
}

#[test]
fn reads_opaque_bodies_after_complete_signatures() {
    let ir = read_terrane(concat!(
        "namespace sample\r\n",
        "function run string; (\r\n",
        "    value string,\r\n",
        "        flag bool\r\n",
        "        )\r\n",
        "    \r\n",
        "      \u{a0}\r\n",
        "    if flag\r\n",
        "        return '/* // #'\r\n",
        "\r\n",
        "    /* @[doc;\r\n",
        "       still a comment */\r\n",
        "    return value  \r\n",
        "    \r\n",
        "\r\n",
        "@[doc; Next declaration]\r\n",
        "function setup;\r\n",
        "class Counter\r\n",
        "\tmutable function advance int;\r\n",
        "\t\t# increment\r\n",
        "\t\treturn 1\r\n",
        "\t@[doc; Peer method]\r\n",
        "\tstatic function make;\r\n",
        "namespace other\r\n",
        "function existing;",
    ))
    .unwrap();

    let declarations = &ir.namespaces["sample"].declarations;
    let Kind::Function(run) = &declarations["run"].kind else {
        panic!("expected a function")
    };
    let Kind::Function(setup) = &declarations["setup"].kind else {
        panic!("expected a function")
    };
    let Kind::Class(counter) = &declarations["Counter"].kind else {
        panic!("expected a class")
    };
    assert_eq!(
        run.body.as_deref(),
        Some(
            "\n  \u{a0}\nif flag\n    return '/* // #'\n\n/* @[doc;\n   still a comment */\nreturn value  "
        )
    );
    assert_eq!(run.params[1].name, "flag");
    assert_eq!(
        declarations["setup"].docs.as_deref(),
        Some("Next declaration")
    );
    assert_eq!(setup.body, None);
    assert_eq!(
        counter.methods["advance"].function.body.as_deref(),
        Some("# increment\nreturn 1")
    );
    assert_eq!(counter.methods["make"].docs.as_deref(), Some("Peer method"));
    assert_eq!(counter.methods["make"].function.body, None);
    assert!(ir.namespaces["other"].declarations.contains_key("existing"));

    let rendered = render_terrane(&ir).unwrap();
    assert!(rendered.contains(
        "    public mutable function advance int;\n        # increment\n        return 1\n    @[doc; Peer method]"
    ));
    assert_eq!(read_terrane(&rendered).unwrap(), ir);
}

#[test]
fn indented_body_text_is_not_parsed_as_a_declaration() {
    let ir = read_terrane(concat!(
        "namespace ns\n",
        "function f;\n",
        "    @[doc;\n",
        "    namespace hidden\n",
        "    function hidden;\n",
        "function g;\n",
    ))
    .unwrap();
    let declarations = &ir.namespaces["ns"].declarations;
    let Kind::Function(f) = &declarations["f"].kind else {
        panic!("expected a function")
    };
    assert_eq!(
        f.body.as_deref(),
        Some("@[doc;\nnamespace hidden\nfunction hidden;")
    );
    let rendered = render_terrane(&ir).unwrap();
    assert!(
        rendered.contains("\n    namespace hidden\n    function hidden;\n\npublic function g;")
    );
    assert_eq!(read_terrane(&rendered).unwrap(), ir);
}

#[test]
fn comment_only_lines_do_not_give_interface_methods_bodies() {
    let ir = read_terrane(concat!(
        "namespace ns\n",
        "interface Reader\n",
        "    function read;\n",
        "        # No default implementation.\n",
        "          // More commentary.\n",
        "        /* Not a body.\n",
        "Looks like code here; it is still comment text.\n",
        "        */\n",
        "    function close;\n",
        "        /* No default implementation at EOF either. */\n",
    ))
    .unwrap();
    let Kind::Interface(reader) = &ir.namespaces["ns"].declarations["Reader"].kind else {
        panic!("expected an interface")
    };
    assert_eq!(reader.methods["read"].function.body, None);
    assert_eq!(reader.methods["close"].function.body, None);
}

#[test]
fn finds_bodies_after_multiline_signature_comments() {
    let ir = read_terrane(concat!(
        "namespace ns\n",
        "function first; /* Signature comment\n",
        "            not body text\n",
        "    */\n",
        "      # Keep deeper leading comments.\n",
        "    return '/* # //'\n",
        "# Preserve a comment between lines of body code.\n",
        "    return none\n",
        "    /* Keep a retained block's outdented closing line.\n",
        "*/\n",
        "# This comment is outside the body.\n",
        "function second; /* Another signature comment\n",
        "    */ return 2\n",
        "    /* Last line shares the next declaration's line.\n",
        "*/ function third;\n",
    ))
    .unwrap();
    let declarations = &ir.namespaces["ns"].declarations;
    let Kind::Function(first) = &declarations["first"].kind else {
        panic!("expected a function")
    };
    let Kind::Function(second) = &declarations["second"].kind else {
        panic!("expected a function")
    };
    assert_eq!(
        first.body.as_deref(),
        Some(concat!(
            "  # Keep deeper leading comments.\n",
            "return '/* # //'\n",
            "# Preserve a comment between lines of body code.\n",
            "return none\n",
            "/* Keep a retained block's outdented closing line.\n",
            "*/",
        ))
    );
    assert_eq!(
        second.body.as_deref(),
        Some("return 2\n/* Last line shares the next declaration's line.\n*/")
    );
    assert!(declarations.contains_key("third"));
    assert_eq!(read_terrane(&render_terrane(&ir).unwrap()).unwrap(), ir);
}

#[test]
fn block_strings_roundtrip_as_raw_body_text() {
    let ir = read_terrane(concat!(
        "namespace ns\n",
        "public function banner string;\n",
        "    heading = >>\n",
        "\n",
        "        # literal heading  \n",
        "        /* literal opener\n",
        "      /* A shallower prefix ends the text block.\n",
        "function hidden;\n",
        "      */\n",
        "    format; \"{label; \"/*\"}\", >>\n",
        "        // literal argument\n",
        "        /* also literal\n",
        "    return >>\n",
        "        first\n",
        "      \n",
        "            # literal indented text\n",
        "        /* not a comment\n",
        "\n",
        "public function following int;\n",
        "    return 1\n",
    ))
    .unwrap();
    let declarations = &ir.namespaces["ns"].declarations;
    assert!(!declarations.contains_key("hidden"));
    let Kind::Function(banner) = &declarations["banner"].kind else {
        panic!("expected a function")
    };
    assert_eq!(
        banner.body.as_deref(),
        Some(concat!(
            "heading = >>\n",
            "\n",
            "    # literal heading  \n",
            "    /* literal opener\n",
            "  /* A shallower prefix ends the text block.\n",
            "function hidden;\n",
            "  */\n",
            "format; \"{label; \"/*\"}\", >>\n",
            "    // literal argument\n",
            "    /* also literal\n",
            "return >>\n",
            "    first\n",
            "  \n",
            "        # literal indented text\n",
            "    /* not a comment",
        ))
    );
    let Kind::Function(following) = &declarations["following"].kind else {
        panic!("expected a function")
    };
    assert_eq!(following.body.as_deref(), Some("return 1"));
    let artifact = crate::write_artifact(&ir).unwrap();
    let reopened = crate::read_artifact(&artifact).unwrap();
    assert_eq!(
        read_terrane(&render_terrane(&reopened).unwrap()).unwrap(),
        ir
    );
}

#[test]
fn block_string_at_eof_roundtrips_as_raw_body_text() {
    let ir = read_terrane(concat!(
        "namespace ns\n",
        "public function banner string;\n",
        "    return (\n",
        "        >>\n",
        "            /* payload\n",
        "    )\n",
        "    return >>\n",
        "        /* payload at EOF",
    ))
    .unwrap();
    let Kind::Function(banner) = &ir.namespaces["ns"].declarations["banner"].kind else {
        panic!("expected a function")
    };
    assert_eq!(
        banner.body.as_deref(),
        Some("return (\n    >>\n        /* payload\n)\nreturn >>\n    /* payload at EOF")
    );
    assert_eq!(read_terrane(&render_terrane(&ir).unwrap()).unwrap(), ir);
}

#[test]
fn multiline_shift_does_not_publish_declarations_from_comments() {
    let ir = read_terrane(concat!(
        "namespace ns\n",
        "public function shifted int;\n",
        "    return (8\n",
        "    >>\n",
        "        /* comment\n",
        "function hidden;\n",
        "    */ 1)\n",
    ))
    .unwrap();
    let declarations = &ir.namespaces["ns"].declarations;
    assert!(!declarations.contains_key("hidden"));
    let Kind::Function(shifted) = &declarations["shifted"].kind else {
        panic!("expected a function")
    };
    assert_eq!(
        shifted.body.as_deref(),
        Some("return (8\n>>\n    /* comment\nfunction hidden;\n*/ 1)")
    );
    assert_eq!(read_terrane(&render_terrane(&ir).unwrap()).unwrap(), ir);
}

#[test]
fn anon_body_block_string_roundtrips() {
    let ir = read_terrane(concat!(
        "namespace ns\n",
        "public function banner string;\n",
        "    operation = (function string;\n",
        "        return >>\n",
        "            /* literal\n",
        "    )\n",
        "    return operation;\n",
    ))
    .unwrap();
    let declarations = &ir.namespaces["ns"].declarations;
    assert_eq!(declarations.keys().collect::<Vec<_>>(), ["banner"]);
    let Kind::Function(banner) = &declarations["banner"].kind else {
        panic!("expected a function")
    };
    assert_eq!(
        banner.body.as_deref(),
        Some(
            "operation = (function string;\n    return >>\n        /* literal\n)\nreturn operation;"
        )
    );
    assert_eq!(read_terrane(&render_terrane(&ir).unwrap()).unwrap(), ir);
}

#[test]
fn rust_body_then_block_string_roundtrips() {
    let ir = read_terrane(concat!(
        "namespace ns\n",
        "public function banner string;\n",
        "    ignored string = rust\n",
        "        String::from(std::any::type_name::<&'static str>())\n",
        "    return >>\n",
        "        /* literal\n",
    ))
    .unwrap();
    let declarations = &ir.namespaces["ns"].declarations;
    assert_eq!(declarations.keys().collect::<Vec<_>>(), ["banner"]);
    let Kind::Function(banner) = &declarations["banner"].kind else {
        panic!("expected a function")
    };
    assert_eq!(
        banner.body.as_deref(),
        Some(concat!(
            "ignored string = rust\n",
            "    String::from(std::any::type_name::<&'static str>())\n",
            "return >>\n",
            "    /* literal"
        ))
    );
    assert_eq!(read_terrane(&render_terrane(&ir).unwrap()).unwrap(), ir);
}

#[test]
fn argument_shift_does_not_publish_comment() {
    let ir = read_terrane(concat!(
        "namespace ns\n",
        "function identity int; value int\n",
        "    return value\n",
        "\n",
        "public function shifted int;\n",
        "    return identity;\n",
        "        8\n",
        "        >>\n",
        "            /* comment\n",
        "function hidden;\n",
        "        */ 1\n",
    ))
    .unwrap();
    let declarations = &ir.namespaces["ns"].declarations;
    assert_eq!(
        declarations.keys().collect::<Vec<_>>(),
        ["identity", "shifted"]
    );
    let Kind::Function(shifted) = &declarations["shifted"].kind else {
        panic!("expected a function")
    };
    assert_eq!(
        shifted.body.as_deref(),
        Some("return identity;\n    8\n    >>\n        /* comment\nfunction hidden;\n    */ 1")
    );
    assert_eq!(read_terrane(&render_terrane(&ir).unwrap()).unwrap(), ir);
}

#[test]
fn non_string_suffixes_do_not_hide_block_comments() {
    for line in [
        "value >>",
        "return >tail >>",
        "trace; \"quoted >>\" # >>",
        "return >> ",
    ] {
        let ir = read_terrane(&format!(
            concat!(
                "namespace ns\n",
                "function first;\n",
                "    {}\n",
                "        /* A real block comment.\n",
                "function hidden;\n",
                "*/ function last;\n",
            ),
            line,
        ))
        .unwrap();
        let declarations = &ir.namespaces["ns"].declarations;
        assert!(declarations.contains_key("last"), "{line}");
        assert!(!declarations.contains_key("hidden"), "{line}");
        assert_eq!(read_terrane(&render_terrane(&ir).unwrap()).unwrap(), ir);
    }
}

#[test]
fn reports_interface_bodies_after_multiline_signature_comments() {
    let error = read_terrane(concat!(
        "namespace ns\n",
        "interface Reader\n",
        "    function read; /* No implementation allowed.\n",
        "    */\n",
        "        # This alone is not a body.\n",
        "        return 1\n",
    ))
    .unwrap_err();
    assert_eq!(
        error,
        "line 6, column 9: interface methods do not support source bodies"
    );
}

#[test]
fn refuses_to_render_additional_generic_bounds_as_a_union() {
    let mut ir = read_terrane("namespace ns\nfunction f of (T implements Read); x T").unwrap();
    let Kind::Function(f) = &mut ir
        .namespaces
        .get_mut("ns")
        .unwrap()
        .declarations
        .get_mut("f")
        .unwrap()
        .kind
    else {
        panic!("expected a function")
    };
    f.generics[0].bounds.push(Type::Named("Write".into()));
    let err = render_terrane(&ir).unwrap_err();
    assert!(
        err.contains("/ns/f") && err.contains("multiple bounds for `T`"),
        "{err}"
    );
}
