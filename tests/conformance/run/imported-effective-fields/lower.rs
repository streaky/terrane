// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/context/main.trn
// Namespace: app/context
fn initial_count() -> terrane_int_support::Int {
    println!("{}", String::from("initializing"));
    return terrane_int_support::Int::from(0_i128);
}
pub static TERRANE_STATIC_PARENT_STEP: std::sync::LazyLock<
    TerraneSharedCell<terrane_int_support::Int>,
> = std::sync::LazyLock::new(|| TerraneSharedCell::new(
    terrane_int_support::Int::from(2_i128),
));
pub static TERRANE_STATIC_PARENT_CALLS: std::sync::LazyLock<
    TerraneSharedCell<terrane_int_support::Int>,
> = std::sync::LazyLock::new(|| TerraneSharedCell::new(initial_count()));
#[derive(Clone)]
pub struct ParentStorage {
    pub origin: String,
}
impl ParentStorage {
    pub fn terrane_construct() -> Self {
        Self {
            origin: String::from("base"),
        }
    }
}
#[derive(Clone)]
pub enum Parent {
    Own(ParentStorage),
    TerraneNsAppMountedApiIdentity2F6170702F6D6F756E74656400617069(
        TerraneNsAppMountedApiIdentity2F6170702F6D6F756E74656400617069,
    ),
}
impl Parent {
    pub fn terrane_construct() -> Self {
        Self::Own(ParentStorage::terrane_construct())
    }
    pub fn terrane_static_record() -> terrane_int_support::Int {
        {
            let __terrane_static_value: terrane_int_support::Int = {
                let __terrane_value = TERRANE_STATIC_PARENT_CALLS
                    .lock()
                    .expect("static field lock poisoned")
                    .clone();
                __terrane_value
            }
                + {
                    let __terrane_value = TERRANE_STATIC_PARENT_STEP
                        .lock()
                        .expect("static field lock poisoned")
                        .clone();
                    __terrane_value
                };
            *TERRANE_STATIC_PARENT_CALLS.lock().expect("static field lock poisoned") = __terrane_static_value;
        }
        return {
            let __terrane_value = TERRANE_STATIC_PARENT_CALLS
                .lock()
                .expect("static field lock poisoned")
                .clone();
            __terrane_value
        };
    }
    pub fn terrane_field_origin(&self) -> &String {
        match self {
            Self::Own(value) => &value.origin,
            Self::TerraneNsAppMountedApiIdentity2F6170702F6D6F756E74656400617069(
                value,
            ) => &value.origin,
        }
    }
    pub fn terrane_field_origin_mut(&mut self) -> &mut String {
        match self {
            Self::Own(value) => &mut value.origin,
            Self::TerraneNsAppMountedApiIdentity2F6170702F6D6F756E74656400617069(
                value,
            ) => &mut value.origin,
        }
    }
}
// Source: src/main.trn
// Namespace: app
pub static TERRANE_STATIC_STATUS_OK: std::sync::LazyLock<
    TerraneSharedCell<terrane_int_support::Int>,
> = std::sync::LazyLock::new(|| TerraneSharedCell::new(
    terrane_int_support::Int::from(201_i128),
));
#[derive(Clone)]
pub struct Status {}
impl Status {
    pub fn terrane_construct() -> Self {
        Self {}
    }
}
pub static TERRANE_STATIC_CUSTOMIZED_STEP: std::sync::LazyLock<
    TerraneSharedCell<terrane_int_support::Int>,
> = std::sync::LazyLock::new(|| TerraneSharedCell::new(
    terrane_int_support::Int::from(7_i128),
));
pub static TERRANE_STATIC_CUSTOMIZED_CALLS: std::sync::LazyLock<
    TerraneSharedCell<terrane_int_support::Int>,
> = std::sync::LazyLock::new(|| TerraneSharedCell::new(
    terrane_int_support::Int::from(10_i128),
));
pub static TERRANE_STATIC_CUSTOMIZED_EXTRA: std::sync::LazyLock<
    TerraneSharedCell<terrane_int_support::Int>,
> = std::sync::LazyLock::new(|| TerraneSharedCell::new(
    terrane_int_support::Int::from(91_i128),
));
pub static TERRANE_STATIC_CUSTOMIZED_MARKER: std::sync::LazyLock<
    TerraneSharedCell<terrane_int_support::Int>,
> = std::sync::LazyLock::new(|| TerraneSharedCell::new(
    terrane_int_support::Int::from(41_i128),
));
#[derive(Clone)]
pub struct Customized {
    pub origin: String,
    pub request: Option<String>,
    pub response: terrane_int_support::Int,
    pub local: String,
}
impl Customized {
    pub fn terrane_construct() -> Self {
        Self {
            origin: String::from("base"),
            request: None,
            response: terrane_int_support::Int::from(0_i128),
            local: String::from("instance"),
        }
    }
    pub fn terrane_static_record() -> terrane_int_support::Int {
        {
            let __terrane_static_value: terrane_int_support::Int = {
                let __terrane_value = TERRANE_STATIC_CUSTOMIZED_CALLS
                    .lock()
                    .expect("static field lock poisoned")
                    .clone();
                __terrane_value
            }
                + {
                    let __terrane_value = TERRANE_STATIC_PARENT_STEP
                        .lock()
                        .expect("static field lock poisoned")
                        .clone();
                    __terrane_value
                };
            *TERRANE_STATIC_CUSTOMIZED_CALLS
                .lock()
                .expect("static field lock poisoned") = __terrane_static_value;
        }
        return {
            let __terrane_value = TERRANE_STATIC_CUSTOMIZED_CALLS
                .lock()
                .expect("static field lock poisoned")
                .clone();
            __terrane_value
        };
    }
    pub fn terrane_static_report() {
        println!(
            "{}{}{}{}{}", { let __terrane_result = terrane_scalar_support::scalar_text(&*
            TERRANE_STATIC_CUSTOMIZED_STEP.lock().expect("static field lock poisoned"));
            __terrane_result }, String::from("/"), { let __terrane_result =
            terrane_scalar_support::scalar_text(&* TERRANE_STATIC_CUSTOMIZED_CALLS.lock()
            .expect("static field lock poisoned")); __terrane_result },
            String::from("/"), { let __terrane_result =
            terrane_scalar_support::scalar_text(&* TERRANE_STATIC_CUSTOMIZED_EXTRA.lock()
            .expect("static field lock poisoned")); __terrane_result }
        );
    }
}
fn main() {
    let mut value: TerraneNsAppMountedApiIdentity2F6170702F6D6F756E74656400617069;
    let request: Option<String>;
    let widened: Parent;
    let first: terrane_int_support::Int;
    let second: terrane_int_support::Int;
    value = TerraneNsAppMountedApiIdentity2F6170702F6D6F756E74656400617069::terrane_construct();
    {
        let __terrane_value: Option<String> = Some(String::from("GET"));
        value.request = __terrane_value;
    }
    {
        let __terrane_value: terrane_int_support::Int = {
            let __terrane_value = TERRANE_STATIC_STATUS_OK
                .lock()
                .expect("static field lock poisoned")
                .clone();
            __terrane_value
        };
        value.response = __terrane_value;
    }
    request = value.request.clone();
    if (&request).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&match &request { Some(value) =>
            value, _ => unreachable!("flow-proven storage refinement") })
        );
    }
    println!("{}", terrane_scalar_support::scalar_text(&value.response));
    println!("{}", terrane_scalar_support::scalar_text(&value.origin));
    widened = Parent::TerraneNsAppMountedApiIdentity2F6170702F6D6F756E74656400617069(
        value,
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&widened.terrane_field_origin()
        .clone())
    );
    {
        let __terrane_static_value: terrane_int_support::Int = terrane_int_support::Int::from(
            3_i128,
        );
        *TERRANE_STATIC_PARENT_STEP.lock().expect("static field lock poisoned") = __terrane_static_value;
    }
    first = TerraneNsAppMountedApiIdentity2F6170702F6D6F756E74656400617069::terrane_static_record();
    second = TerraneNsAppMountedApiIdentity2F6170702F6D6F756E74656400617069::terrane_static_record();
    println!(
        "{}{}{}{}{}{}{}{}{}", terrane_scalar_support::scalar_text(&first),
        String::from("/"), terrane_scalar_support::scalar_text(&second),
        String::from("/"), { let __terrane_result =
        terrane_scalar_support::scalar_text(&*
        TERRANE_STATIC_TERRANENSAPPMOUNTEDAPIIDENTITY2F6170702F6D6F756E74656400617069_CALLS
        .lock().expect("static field lock poisoned")); __terrane_result },
        String::from("/"), { let __terrane_result =
        terrane_scalar_support::scalar_text(&*
        TERRANE_STATIC_TERRANENSAPPMOUNTEDAPIIDENTITY2F6170702F6D6F756E74656400617069_STEP
        .lock().expect("static field lock poisoned")); __terrane_result },
        String::from("/"), { let __terrane_result =
        terrane_scalar_support::scalar_text(&*
        TERRANE_STATIC_TERRANENSAPPMOUNTEDAPIIDENTITY2F6170702F6D6F756E74656400617069_EXTRA
        .lock().expect("static field lock poisoned")); __terrane_result }
    );
    println!(
        "{}", { let __terrane_result = terrane_scalar_support::scalar_text(&*
        TERRANE_STATIC_PARENT_CALLS.lock().expect("static field lock poisoned"));
        __terrane_result }
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&Customized::terrane_static_record())
    );
    Customized::terrane_static_report();
    println!(
        "{}", { let __terrane_result = terrane_scalar_support::scalar_text(&*
        TERRANE_STATIC_CUSTOMIZED_MARKER.lock().expect("static field lock poisoned"));
        __terrane_result }
    );
    TerraneNsAppMountedApiIdentity2F6170702F6D6F756E74656400617069::terrane_static_report();
}
// Source: src/mounted/main.trn
// Namespace: app/mounted
pub static TERRANE_STATIC_TERRANENSAPPMOUNTEDAPIIDENTITY2F6170702F6D6F756E74656400617069_STEP: std::sync::LazyLock<
    TerraneSharedCell<terrane_int_support::Int>,
> = std::sync::LazyLock::new(|| TerraneSharedCell::new(
    terrane_int_support::Int::from(2_i128),
));
pub static TERRANE_STATIC_TERRANENSAPPMOUNTEDAPIIDENTITY2F6170702F6D6F756E74656400617069_CALLS: std::sync::LazyLock<
    TerraneSharedCell<terrane_int_support::Int>,
> = std::sync::LazyLock::new(|| TerraneSharedCell::new(initial_count()));
pub static TERRANE_STATIC_TERRANENSAPPMOUNTEDAPIIDENTITY2F6170702F6D6F756E74656400617069_EXTRA: std::sync::LazyLock<
    TerraneSharedCell<terrane_int_support::Int>,
> = std::sync::LazyLock::new(|| TerraneSharedCell::new(
    terrane_int_support::Int::from(90_i128),
));
#[derive(Clone)]
pub struct TerraneNsAppMountedApiIdentity2F6170702F6D6F756E74656400617069 {
    pub origin: String,
    pub request: Option<String>,
    pub response: terrane_int_support::Int,
    pub local: String,
}
impl TerraneNsAppMountedApiIdentity2F6170702F6D6F756E74656400617069 {
    pub fn terrane_construct() -> Self {
        Self {
            origin: String::from("base"),
            request: None,
            response: terrane_int_support::Int::from(0_i128),
            local: String::from("instance"),
        }
    }
    pub fn terrane_static_record() -> terrane_int_support::Int {
        {
            let __terrane_static_value: terrane_int_support::Int = {
                let __terrane_value = TERRANE_STATIC_TERRANENSAPPMOUNTEDAPIIDENTITY2F6170702F6D6F756E74656400617069_CALLS
                    .lock()
                    .expect("static field lock poisoned")
                    .clone();
                __terrane_value
            }
                + {
                    let __terrane_value = TERRANE_STATIC_PARENT_STEP
                        .lock()
                        .expect("static field lock poisoned")
                        .clone();
                    __terrane_value
                };
            *TERRANE_STATIC_TERRANENSAPPMOUNTEDAPIIDENTITY2F6170702F6D6F756E74656400617069_CALLS
                .lock()
                .expect("static field lock poisoned") = __terrane_static_value;
        }
        return {
            let __terrane_value = TERRANE_STATIC_TERRANENSAPPMOUNTEDAPIIDENTITY2F6170702F6D6F756E74656400617069_CALLS
                .lock()
                .expect("static field lock poisoned")
                .clone();
            __terrane_value
        };
    }
    pub fn terrane_static_report() {
        println!(
            "{}{}{}{}{}", { let __terrane_result = terrane_scalar_support::scalar_text(&*
            TERRANE_STATIC_TERRANENSAPPMOUNTEDAPIIDENTITY2F6170702F6D6F756E74656400617069_STEP
            .lock().expect("static field lock poisoned")); __terrane_result },
            String::from("/"), { let __terrane_result =
            terrane_scalar_support::scalar_text(&*
            TERRANE_STATIC_TERRANENSAPPMOUNTEDAPIIDENTITY2F6170702F6D6F756E74656400617069_CALLS
            .lock().expect("static field lock poisoned")); __terrane_result },
            String::from("/"), { let __terrane_result =
            terrane_scalar_support::scalar_text(&*
            TERRANE_STATIC_TERRANENSAPPMOUNTEDAPIIDENTITY2F6170702F6D6F756E74656400617069_EXTRA
            .lock().expect("static field lock poisoned")); __terrane_result }
        );
    }
}
