// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn main() {
    let old: Legacy;
    let latest: Current;
    let count: terrane_int_support::Int;
    let active: bool;
    old = __terrane_raised(
        terrane_static_trn_4c6567616379_new(),
        0 /* terrane-site: src/main.trn:6:11-6:23 */,
    );
    latest = __terrane_raised(
        terrane_static_trn_43757272656e74_new(),
        1 /* terrane-site: src/main.trn:7:14-7:27 */,
    );
    count = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(<witness::Legacy as provider_v1::Versioned>::value(&old)) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-versioned-trait-witness",
                                "witness::Legacy::value",
                            ),
                        );
                    }
                };
                Ok::<
                    _,
                    crate::TerraneForeignError,
                >(terrane_int_support::Int::from(i128::from(value)))
            }
        }(),
        2 /* terrane-site: src/main.trn:8:17-8:27 */,
    );
    active = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(<witness::Current as provider_v2::Versioned>::value(&latest))
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-versioned-trait-witness",
                                "witness::Current::value",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        3 /* terrane-site: src/main.trn:9:19-9:32 */,
    );
    println!("{}", terrane_scalar_support::scalar_text(&count));
    println!("{}", terrane_scalar_support::scalar_text(&active));
}
