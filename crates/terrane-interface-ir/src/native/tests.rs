use super::*;
use crate::{Kind, read_terrane};
use rustdoc_types::{FunctionHeader, FunctionSignature, Generics};

const NAMESPACE: &str = "/surface";

fn reserve_id() -> DeclarationId {
    DeclarationId::method(NAMESPACE, "HeaderMap", "reserve")
}

fn build() -> ResolvedBuildId {
    ResolvedBuildId::new("native-build-a")
}

fn target() -> NativeTarget {
    NativeTarget::InherentMethod {
        owner: "surface::HeaderMap".into(),
        name: "reserve".into(),
    }
}

fn reserve() -> (PublicCallable, NativeBinding) {
    let oracle = read_terrane(include_str!(
        "../../tests/surfaces/interop/native_sized_mutable_member/expected.trn"
    ))
    .unwrap();
    let Kind::Class(owner) = &oracle.namespaces["surface"].declarations["HeaderMap"].kind else {
        panic!("HeaderMap must be a class");
    };
    let public = PublicCallable::new(reserve_id(), &owner.methods["reserve"].function);
    let rust = rust_reserve();
    let binding = CheckedCallableSurface::from_rust(&rust, &HashMap::new(), true)
        .unwrap()
        .bind_to(&public, build(), target())
        .unwrap();
    (public, binding)
}

fn rust_reserve() -> rustdoc_types::Function {
    rustdoc_types::Function {
        sig: FunctionSignature {
            inputs: vec![
                (
                    "self".into(),
                    RustType::BorrowedRef {
                        lifetime: None,
                        is_mutable: true,
                        type_: Box::new(RustType::Generic("Self".into())),
                    },
                ),
                ("additional".into(), RustType::Primitive("usize".into())),
            ],
            output: None,
            is_c_variadic: false,
        },
        generics: Generics {
            params: Vec::new(),
            where_predicates: Vec::new(),
        },
        header: FunctionHeader {
            is_const: false,
            is_unsafe: false,
            is_async: false,
            abi: Abi::Rust,
        },
        has_body: true,
        default_unstable: None,
    }
}

#[test]
fn reserve_publishes_public_and_native_contracts() {
    let (public, binding) = reserve();
    let validated = public.bind(&build(), Some(&binding)).unwrap();
    assert_eq!(validated.target(), &target());
    assert_eq!(validated.receiver(), Receiver::Mutable);
    assert_eq!(
        validated.arguments(),
        &[ArgumentConversion::CheckedInteger(NativeScalar::Usize)]
    );
    assert_eq!(validated.result(), ResultConversion::Unit);
}

#[test]
fn pairing_rejects_missing_or_stale_bindings() {
    let (public, binding) = reserve();
    assert_eq!(public.bind(&build(), None), Err(BindingError::Missing));
    // Same declaration and signature do not allow a binding from another build.
    assert_eq!(
        public.bind(&ResolvedBuildId::new("native-build-b"), Some(&binding)),
        Err(BindingError::BuildMismatch)
    );
    let mut other = public.clone();
    other.id = DeclarationId::method(NAMESPACE, "OtherMap", "reserve");
    assert_eq!(
        other.bind(&build(), Some(&binding)),
        Err(BindingError::DeclarationMismatch)
    );
    let mut changed = public;
    changed.signature.params[0].ty = Type::Named("uint64".into());
    assert_eq!(
        changed.bind(&build(), Some(&binding)),
        Err(BindingError::SignatureMismatch)
    );
    let rust = rust_reserve();
    assert_eq!(
        CheckedCallableSurface::from_rust(&rust, &HashMap::new(), true)
            .unwrap()
            .bind_to(&changed, build(), target()),
        Err(BindingError::SignatureMismatch)
    );
}

#[test]
fn semantic_pairing_survives_docs_and_body_edits() {
    let initial = crate::Method {
        docs: Some("old docs".into()),
        function: Function {
            receiver: Receiver::Mutable,
            generics: Vec::new(),
            params: vec![Param {
                name: "additional".into(),
                ty: Type::Named("int".into()),
            }],
            result: None,
            throws: None,
            is_async: false,
            body: None,
        },
    };
    let mut edited = initial.clone();
    edited.docs = Some("new docs".into());
    edited.function.body = Some("additional + 1".into());
    let (_, binding) = reserve();
    assert_ne!(initial, edited);
    PublicCallable::new(reserve_id(), &edited.function)
        .bind(&build(), Some(&binding))
        .unwrap();
}

#[test]
fn checked_arguments_keep_native_slot_order() {
    let mut rust = rust_reserve();
    rust.sig.inputs = [("signed", "isize"), ("enabled", "bool"), ("count", "u16")]
        .map(|(name, ty)| (name.into(), RustType::Primitive(ty.into())))
        .into();
    rust.sig.output = Some(RustType::Primitive("usize".into()));
    let oracle = read_terrane(
        "namespace surface\npublic function adjust int; signed int, enabled bool, count int\n",
    )
    .unwrap();
    let Kind::Function(function) = &oracle.namespaces["surface"].declarations["adjust"].kind else {
        panic!("adjust must be a free function");
    };
    let public = PublicCallable::new(DeclarationId::function(NAMESPACE, "adjust"), function);
    let binding = CheckedCallableSurface::from_rust(&rust, &HashMap::new(), false)
        .unwrap()
        .bind_to(
            &public,
            build(),
            NativeTarget::Function("surface::adjust".into()),
        )
        .unwrap();
    assert_eq!(
        public.bind(&build(), Some(&binding)).unwrap().arguments(),
        &[
            ArgumentConversion::CheckedInteger(NativeScalar::Isize),
            ArgumentConversion::Identity,
            ArgumentConversion::CheckedInteger(NativeScalar::U16),
        ]
    );
    assert_eq!(
        binding.result(),
        ResultConversion::WidenInteger(NativeScalar::Usize)
    );
    rust.sig.output = Some(RustType::Primitive("bool".into()));
    assert_eq!(
        CheckedCallableSurface::from_rust(&rust, &HashMap::new(), false)
            .unwrap()
            .bind_to(
                &public,
                build(),
                NativeTarget::Function("surface::adjust".into())
            ),
        Err(BindingError::SignatureMismatch)
    );
}

#[test]
fn checked_surface_does_not_erase_effects_or_loans() {
    let paths = HashMap::new();
    let mut asynchronous = rust_reserve();
    asynchronous.header.is_async = true;
    assert!(CheckedCallableSurface::from_rust(&asynchronous, &paths, true).is_none());

    let mut borrowed_result = rust_reserve();
    borrowed_result.sig.output = Some(RustType::BorrowedRef {
        lifetime: None,
        is_mutable: false,
        type_: Box::new(RustType::Primitive("usize".into())),
    });
    assert!(CheckedCallableSurface::from_rust(&borrowed_result, &paths, true).is_none());

    let mut loan = rust_reserve();
    loan.sig.inputs[1].1 = RustType::BorrowedRef {
        lifetime: None,
        is_mutable: false,
        type_: Box::new(RustType::Primitive("usize".into())),
    };
    assert!(CheckedCallableSurface::from_rust(&loan, &paths, true).is_none());
}

#[test]
fn pairing_rejects_malformed_serialized_call_plans() {
    use serde_json::{from_value, json, to_value};

    let (public, binding) = reserve();
    let encode = to_value(&binding).unwrap();
    let decoded = from_value(encode.clone()).unwrap();
    assert_eq!(public.bind(&build(), Some(&decoded)), Ok(&binding));

    for (field, value) in [
        ("arguments", json!([])),
        ("arguments", json!(["identity"])),
        ("arguments", json!([{"checked-integer": "f64"}])),
        ("result", json!({"widen-integer": "u64"})),
        ("target", json!({"function": "surface::reserve"})),
    ] {
        let mut corrupt = encode.clone();
        corrupt["plan"][field] = value;
        let decoded = from_value(corrupt).unwrap();
        assert_eq!(
            public.bind(&build(), Some(&decoded)),
            Err(BindingError::Unsupported)
        );
    }
}

#[test]
fn typed_pairing_retains_dependent_result_identity() {
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    struct LoanSignature {
        params: [Type; 2],
        result_lender: usize,
    }

    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    struct LoanPlan {
        result_lender: usize,
    }

    impl NativePlan<LoanSignature> for LoanPlan {
        fn supports_declaration(&self, public: &PublicCallable<LoanSignature>) -> bool {
            self.result_lender == public.signature.result_lender
                && matches!(
                    public.signature.params.get(self.result_lender),
                    Some(Type::Ref(_))
                )
        }
    }

    let public = PublicCallable::from_signature(
        DeclarationId::function(NAMESPACE, "select-text"),
        LoanSignature {
            params: std::array::from_fn(|_| Type::Ref(Box::new(Type::Named("string".into())))),
            result_lender: 1,
        },
    );
    let stored = NativeBinding::from_plan(&public, build(), LoanPlan { result_lender: 1 }).unwrap();
    let payload = serde_json::to_vec(&stored).unwrap();
    let decoded = serde_json::from_slice(&payload).unwrap();
    assert_eq!(public.bind_plan(&build(), Some(&decoded)), Ok(&stored));

    let mut changed = public;
    changed.signature.result_lender = 0;
    assert_eq!(
        changed.bind_plan(&build(), Some(&decoded)),
        Err(BindingError::SignatureMismatch)
    );
}
