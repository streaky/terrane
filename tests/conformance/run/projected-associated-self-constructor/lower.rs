// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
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
    pub fn terrane_static_read_count() -> terrane_int_support::Int {
        return {
            let __terrane_value = TERRANE_STATIC_DERIVED_COUNT
                .lock()
                .expect("static field lock poisoned")
                .clone();
            __terrane_value
        };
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
    pub fn terrane_static_read_code() -> terrane_int_support::Int {
        return terrane_int_support::Int::from_u128(
            terrane_owner_witness::Codes::CODE as u128,
        );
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
#[derive(Clone)]
pub struct Overriding {}
impl Overriding {
    pub fn terrane_construct() -> Self {
        Self {}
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
fn main() {
    let plain: PlainOwner;
    let defaulted: terrane_owner_witness::DefaultOwner<String>;
    let options: Options;
    let html: String;
    plain = __terrane_raised(
        terrane_static_trn_506c61696e4f776e6572_standard(),
        0 /* terrane-site: src/main.trn:22:11-22:32 */,
    );
    defaulted = __terrane_raised(
        terrane_static_trn_44656661756c744f776e6572_standard(),
        1 /* terrane-site: src/main.trn:23:15-23:38 */,
    );
    options = __terrane_raised(
        terrane_static_trn_4f7074696f6e73_gfm(),
        2 /* terrane-site: src/main.trn:24:13-24:26 */,
    );
    html = __terrane_raised(
        to_html_with_options("|a|\n|-|\n|b|", &options),
        3 /* terrane-site: src/main.trn:25:17-25:63 */,
    );
    println!(
        "{}{}{}{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
        _, crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok((&plain).label()) })) { Ok(result) => result ?,
        Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-owner-witness", "terrane_owner_witness::PlainOwner::label")) }; Ok:: <
        _, crate ::TerraneForeignError > (value) } } (), 4 /* terrane-site: src/main.trn:26:11-26:23 */)),
        terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _, crate
        ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok((&defaulted).label()) })) { Ok(result) => result ?,
        Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-owner-witness", "terrane_owner_witness::DefaultOwner::label")) }; Ok:: <
        _, crate ::TerraneForeignError > (value) } } (), 5 /* terrane-site: src/main.trn:26:27-26:43 */)),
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
}
