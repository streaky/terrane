// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn main() {
    let old: Legacy;
    let latest: Current;
    let count: terrane_int_support::Int;
    let active: bool;
    let legacy: TerraneNsDepsTerraneVersionedTraitSnapshotIdentity2F646570732F74657272616E652D76657273696F6E65642D747261697400536E617073686F74;
    let current: TerraneNsDepsProviderV2SnapshotIdentity2F646570732F70726F76696465722D763200536E617073686F74;
    let legacy_count: terrane_int_support::Int;
    let current_active: bool;
    let defaults: VisibleDescriptor;
    let extra: TerraneNsDepsTerraneVersionedTraitHiddenIdentity2F646570732F74657272616E652D76657273696F6E65642D74726169740048696464656E;
    let current_extra: TerraneNsDepsProviderV2HiddenIdentity2F646570732F70726F76696465722D76320048696464656E;
    let legacy_field: terrane_int_support::Int;
    let current_field: bool;
    let supplied: VisibleDescriptor;
    old = __terrane_raised(
        terrane_static_trn_4c6567616379_new(),
        0 /* terrane-site: src/main.trn:8:11-8:23 */,
    );
    latest = __terrane_raised(
        terrane_static_trn_43757272656e74_new(),
        1 /* terrane-site: src/main.trn:9:14-9:27 */,
    );
    count = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            <witness::Legacy as terrane_versioned_trait::Versioned>::value(
                                &old,
                            ),
                        )
                    }),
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
        2 /* terrane-site: src/main.trn:10:17-10:27 */,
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
        3 /* terrane-site: src/main.trn:11:19-11:32 */,
    );
    println!("{}", terrane_scalar_support::scalar_text(&count));
    println!("{}", terrane_scalar_support::scalar_text(&active));
    legacy = __terrane_raised(
        legacy_snapshot(),
        4 /* terrane-site: src/main.trn:14:14-14:30 */,
    );
    current = __terrane_raised(
        current_snapshot(),
        5 /* terrane-site: src/main.trn:15:15-15:32 */,
    );
    legacy_count = {
        let __terrane_conversion_input_0 = legacy;
        __terrane_raised(
            read_snapshot_terrane_deps_terrane_versioned_trait(
                __terrane_conversion_input_0,
            ),
            6 /* terrane-site: src/main.trn:16:24-16:43 */,
        )
    };
    current_active = {
        let __terrane_conversion_input_0 = current;
        __terrane_raised(
            read_snapshot_terrane_deps_provider_v2(__terrane_conversion_input_0),
            7 /* terrane-site: src/main.trn:17:27-17:48 */,
        )
    };
    println!("{}", terrane_scalar_support::scalar_text(&legacy_count));
    println!("{}", terrane_scalar_support::scalar_text(&current_active));
    defaults = __terrane_raised(
        VisibleDescriptor::terrane_construct(String::from("defaults"), None),
        8 /* terrane-site: src/main.trn:20:16-20:69 */,
    );
    extra = __terrane_raised(
        hidden(),
        9 /* terrane-site: src/main.trn:21:26-21:33 */,
    );
    current_extra = provider_v2::Hidden { 0: true };
    legacy_field = terrane_int_support::Int::from(i128::from(*&extra.0));
    current_field = current_extra.0;
    println!("{}", terrane_scalar_support::scalar_text(&legacy_field));
    println!("{}", terrane_scalar_support::scalar_text(&current_field));
    supplied = {
        let __terrane_conversion_input_0 = String::from("supplied");
        let __terrane_conversion_input_1 = Some(extra);
        __terrane_raised(
            VisibleDescriptor::terrane_construct(
                __terrane_conversion_input_0,
                __terrane_conversion_input_1,
            ),
            10 /* terrane-site: src/main.trn:27:16-27:84 */,
        )
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0 =
        defaults; __terrane_raised(describe(__terrane_conversion_input_0),
        11 /* terrane-site: src/main.trn:28:13-28:31 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0 =
        supplied; __terrane_raised(describe(__terrane_conversion_input_0),
        12 /* terrane-site: src/main.trn:29:13-29:31 */) })
    );
}
