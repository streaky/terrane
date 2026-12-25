// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
#[derive(Clone)]
pub struct Sub {
    pub native_label: String,
}
impl Sub {
    pub fn terrane_construct() -> Self {
        Self {
            native_label: String::new(),
        }
    }
}
#[derive(Clone)]
pub struct Defaults {}
impl Defaults {
    pub fn terrane_construct() -> Self {
        Self {}
    }
}
pub static TERRANE_STATIC_DERIVED_COUNT: std::sync::LazyLock<
    TerraneSharedCell<terrane_int_support::Int>,
> = std::sync::LazyLock::new(|| TerraneSharedCell::new(
    terrane_int_support::Int::from(3_i128),
));
#[derive(Clone)]
pub struct DerivedStorage {}
impl DerivedStorage {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn code(&self) -> terrane_int_support::Int {
        return terrane_int_support::Int::from_u128(
            terrane_owner_witness::Codes::CODE as u128,
        );
    }
}
#[derive(Clone)]
pub enum Derived {
    Own(DerivedStorage),
    Descendant(Descendant),
    Overriding(Overriding),
}
impl Derived {
    pub fn terrane_construct() -> Self {
        Self::Own(DerivedStorage::terrane_construct())
    }
    pub fn terrane_static_read_code() -> terrane_int_support::Int {
        return terrane_int_support::Int::from_u128(
            terrane_owner_witness::Codes::CODE as u128,
        );
    }
    pub fn terrane_static_read_text() -> String {
        return String::from(terrane_owner_witness::Codes::TEXT);
    }
    pub fn terrane_static_read_count() -> terrane_int_support::Int {
        return {
            let __terrane_value = TERRANE_STATIC_DERIVED_COUNT
                .lock()
                .expect("static field lock poisoned")
                .clone();
            __terrane_value
        };
    }
    pub fn code(&self) -> terrane_int_support::Int {
        match self {
            Self::Own(value) => value.code(),
            Self::Descendant(value) => value.code(),
            Self::Overriding(value) => value.code(),
        }
    }
}
pub static TERRANE_STATIC_DESCENDANT_COUNT: std::sync::LazyLock<
    TerraneSharedCell<terrane_int_support::Int>,
> = std::sync::LazyLock::new(|| TerraneSharedCell::new(
    terrane_int_support::Int::from(7_i128),
));
#[derive(Clone)]
pub struct Descendant {}
impl Descendant {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn code(&self) -> terrane_int_support::Int {
        return terrane_int_support::Int::from_u128(
            terrane_owner_witness::Codes::CODE as u128,
        );
    }
    pub fn terrane_static_read_code() -> terrane_int_support::Int {
        return terrane_int_support::Int::from_u128(
            terrane_owner_witness::Codes::CODE as u128,
        );
    }
    pub fn terrane_static_read_text() -> String {
        return String::from(terrane_owner_witness::Codes::TEXT);
    }
    pub fn terrane_static_read_count() -> terrane_int_support::Int {
        return {
            let __terrane_value = TERRANE_STATIC_DESCENDANT_COUNT
                .lock()
                .expect("static field lock poisoned")
                .clone();
            __terrane_value
        };
    }
}
pub static TERRANE_STATIC_OVERRIDING_COUNT: std::sync::LazyLock<
    TerraneSharedCell<terrane_int_support::Int>,
> = std::sync::LazyLock::new(|| TerraneSharedCell::new(
    terrane_int_support::Int::from(3_i128),
));
pub static TERRANE_STATIC_OVERRIDING___TRN_434F4445: std::sync::LazyLock<
    TerraneSharedCell<terrane_int_support::Int>,
> = std::sync::LazyLock::new(|| TerraneSharedCell::new(
    terrane_int_support::Int::from(99_i128),
));
pub static TERRANE_STATIC_OVERRIDING___TRN_54455854: std::sync::LazyLock<
    TerraneSharedCell<String>,
> = std::sync::LazyLock::new(|| TerraneSharedCell::new(String::from("own")));
#[derive(Clone)]
pub struct Overriding {}
impl Overriding {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn code(&self) -> terrane_int_support::Int {
        return {
            let __terrane_value = TERRANE_STATIC_OVERRIDING___TRN_434F4445
                .lock()
                .expect("static field lock poisoned")
                .clone();
            __terrane_value
        };
    }
    pub fn terrane_static_read_code() -> terrane_int_support::Int {
        return {
            let __terrane_value = TERRANE_STATIC_OVERRIDING___TRN_434F4445
                .lock()
                .expect("static field lock poisoned")
                .clone();
            __terrane_value
        };
    }
    pub fn terrane_static_read_text() -> String {
        return {
            let __terrane_value = TERRANE_STATIC_OVERRIDING___TRN_54455854
                .lock()
                .expect("static field lock poisoned")
                .clone();
            __terrane_value
        };
    }
    pub fn terrane_static_read_count() -> terrane_int_support::Int {
        return {
            let __terrane_value = TERRANE_STATIC_OVERRIDING_COUNT
                .lock()
                .expect("static field lock poisoned")
                .clone();
            __terrane_value
        };
    }
}
fn show(p: PlainOwner) -> String {
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&p).label()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-owner-witness",
                                "terrane_owner_witness::PlainOwner::label",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        0 /* terrane-site: src/main.trn:28:10-28:18 */,
    );
}
fn main() {
    let plain: PlainOwner;
    let defaulted: terrane_owner_witness::DefaultOwner<String>;
    let options: Options;
    let html: String;
    let selected: Derived;
    let text: String;
    let present: Option<String>;
    let absent: Option<String>;
    let empty: String;
    let code: terrane_int_support::Int;
    let number: Option<terrane_int_support::Int>;
    plain = __terrane_raised(
        terrane_static_trn_506c61696e4f776e6572_standard(),
        1 /* terrane-site: src/main.trn:31:22-31:43 */,
    );
    defaulted = __terrane_raised(
        terrane_static_trn_44656661756c744f776e6572_standard(),
        2 /* terrane-site: src/main.trn:32:15-32:38 */,
    );
    options = __terrane_raised(
        terrane_static_trn_4f7074696f6e73_gfm(),
        3 /* terrane-site: src/main.trn:33:13-33:26 */,
    );
    html = __terrane_raised(
        to_html_with_options("|a|\n|-|\n|b|", &options),
        4 /* terrane-site: src/main.trn:34:17-34:63 */,
    );
    println!(
        "{}{}{}{}", terrane_scalar_support::scalar_text(&show(plain)),
        terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _, crate
        ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok((&defaulted).label()) })) { Ok(result) => result ?,
        Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-owner-witness", "terrane_owner_witness::DefaultOwner::label")) }; Ok:: <
        _, crate ::TerraneForeignError > (value) } } (), 5 /* terrane-site: src/main.trn:35:26-35:42 */)),
        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from_u128(<
        terrane_owner_witness::DefaultOwner < std::string::String > > ::CODE as u128)),
        terrane_scalar_support::scalar_text(&html)
    );
    println!(
        "{}{}",
        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from_u128(<
        terrane_owner_witness::DefaultOwner < std::string::String > > ::CODE as u128)),
        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from_u128(terrane_owner_witness::Codes::CODE
        as u128))
    );
    println!(
        "{}{}{}{}",
        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from_u128(terrane_owner_witness::Codes::CODE
        as u128)),
        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from_u128(terrane_owner_witness::Codes::CODE
        as u128)),
        terrane_scalar_support::scalar_text(&Derived::terrane_static_read_code()),
        terrane_scalar_support::scalar_text(&Descendant::terrane_static_read_code())
    );
    println!(
        "{}{}{}{}", { let __terrane_result = terrane_scalar_support::scalar_text(&*
        TERRANE_STATIC_DERIVED_COUNT.lock().expect("static field lock poisoned"));
        __terrane_result }, { let __terrane_result =
        terrane_scalar_support::scalar_text(&* TERRANE_STATIC_DESCENDANT_COUNT.lock()
        .expect("static field lock poisoned")); __terrane_result },
        terrane_scalar_support::scalar_text(&Derived::terrane_static_read_count()),
        terrane_scalar_support::scalar_text(&Descendant::terrane_static_read_count())
    );
    println!(
        "{}{}{}", { let __terrane_result = terrane_scalar_support::scalar_text(&*
        TERRANE_STATIC_OVERRIDING___TRN_434F4445.lock()
        .expect("static field lock poisoned")); __terrane_result },
        terrane_scalar_support::scalar_text(&Overriding::terrane_static_read_code()),
        terrane_scalar_support::scalar_text(&Overriding::terrane_static_read_count())
    );
    selected = Derived::Overriding(Overriding::terrane_construct());
    println!("{}", terrane_scalar_support::scalar_text(&selected.code()));
    text = String::from(terrane_owner_witness::Codes::TEXT);
    println!(
        "{}{}{}{}", terrane_scalar_support::scalar_text(&text),
        terrane_scalar_support::scalar_text(&Derived::terrane_static_read_text()),
        terrane_scalar_support::scalar_text(&Descendant::terrane_static_read_text()),
        terrane_scalar_support::scalar_text(&Overriding::terrane_static_read_text())
    );
    println!(
        "{}{}{}", &* terrane_owner_witness::Codes::TEXT,
        terrane_scalar_support::scalar_text(&__terrane_raised(terrane_static_trn_436f646573_text_len(&*
        terrane_owner_witness::Codes::TEXT), 6 /* terrane-site: src/main.trn:44:24-44:57 */)), terrane_scalar_support::scalar_text(&{ let
        __terrane_native_lender_1 = { let __terrane_snapshot_0 = (* &*
        TERRANE_STATIC_OVERRIDING___TRN_54455854.lock()
        .expect("static field lock poisoned")).clone(); __terrane_snapshot_0 };
        __terrane_raised(terrane_static_trn_436f646573_text_len(&__terrane_native_lender_1),
        7 /* terrane-site: src/main.trn:44:61-44:94 */) })
    );
    present = terrane_owner_witness::Codes::PRESENT.map(|value| String::from(value));
    absent = terrane_owner_witness::Codes::ABSENT.map(|value| String::from(value));
    if (&present).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&match &present { Some(value) =>
            value, _ => unreachable!("flow-proven storage refinement") })
        );
    }
    empty = String::from(terrane_owner_witness::Codes::EMPTY);
    println!(
        "{}{}", terrane_scalar_support::scalar_text(&(&absent).is_none()),
        terrane_scalar_support::scalar_text(&(empty.as_str() == ""))
    );
    code = terrane_int_support::Int::from_u128(
        terrane_owner_witness::Codes::CODE as u128,
    );
    number = terrane_owner_witness::Codes::NUMBER
        .map(|value| terrane_int_support::Int::from_u128(value as u128));
    println!(
        "{}{}{}{}", terrane_scalar_support::scalar_text(&code), { let mut __terrane_text
        = String::new(); match &number { Some(__terrane_present) => {
        terrane_scalar_support::ScalarDisplay::write_scalar(&__terrane_present, &mut
        __terrane_text); }, None => __terrane_text.push_str("none"), } __terrane_text },
        terrane_scalar_support::scalar_text(&terrane_owner_witness::Codes::FLAG),
        terrane_scalar_support::scalar_text(&terrane_owner_witness::Codes::RATE)
    );
}
