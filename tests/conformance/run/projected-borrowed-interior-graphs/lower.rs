// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: callbacks/header.trn
// Namespace: callbacks
fn mark_sensitive(header: &mut HeaderValue) -> bool {
    {
        let __terrane_conversion_input_0 = true;
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let _ = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok({
                                let _ = (*header)
                                    .set_sensitive(__terrane_conversion_input_0);
                            })
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "http",
                                    "http::HeaderValue::set_sensitive",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(())
                }
            }(),
            0 /* terrane-site: callbacks/header.trn:6:5-6:31 */,
        )
    };
    return true;
}
fn clear_sensitive(header: &mut HeaderValue) -> bool {
    {
        let __terrane_conversion_input_0 = false;
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let _ = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok({
                                let _ = (*header)
                                    .set_sensitive(__terrane_conversion_input_0);
                            })
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "http",
                                    "http::HeaderValue::set_sensitive",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(())
                }
            }(),
            1 /* terrane-site: callbacks/header.trn:10:5-10:32 */,
        )
    };
    return true;
}
fn read_sensitive(header: &HeaderValue) -> bool {
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&*header).is_sensitive()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "http",
                                "http::HeaderValue::is_sensitive",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        2 /* terrane-site: callbacks/header.trn:14:12-14:32 */,
    );
}
fn clear_sensitive_optional(header: &mut HeaderValue) -> Option<bool> {
    {
        let __terrane_conversion_input_0 = false;
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let _ = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok({
                                let _ = (*header)
                                    .set_sensitive(__terrane_conversion_input_0);
                            })
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "http",
                                    "http::HeaderValue::set_sensitive",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(())
                }
            }(),
            3 /* terrane-site: callbacks/header.trn:17:5-17:32 */,
        )
    };
    return None;
}
// Source: src/main.trn
// Namespace: app
fn entry_value(entry: &Entry) -> terrane_int_support::Int {
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&*entry).value()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-borrowed-interior-witness",
                                "witness::Entry::value",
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
        4 /* terrane-site: src/main.trn:17:12-17:24 */,
    );
}
fn mapped_entry(
    request: &TerraneNsDepsWitnessRequestIdentity2F646570732F7769746E6573730052657175657374,
) -> Option<terrane_int_support::Int> {
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            (&*request)
                                .extensions()
                                .get::<witness::Entry>()
                                .map({
                                    move |borrowed_argument_0| {
                                        match || -> Result<_, crate::TerraneForeignError> {
                                            let callback_value = entry_value(borrowed_argument_0);
                                            Ok(
                                                terrane_int_support::coerce::<i64>(&callback_value)
                                                    .map_err(|error| crate::TerraneForeignError(
                                                        crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
                                                    ))?,
                                            )
                                        }() {
                                            Ok(value) => value,
                                            Err(error) => std::panic::panic_any(error.0),
                                        }
                                    }
                                }),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "std",
                                "std::option::Option::map",
                            ),
                        );
                    }
                };
                Ok::<
                    _,
                    crate::TerraneForeignError,
                >(value.map(|value| terrane_int_support::Int::from(i128::from(value))))
            }
        }(),
        5 /* terrane-site: src/main.trn:20:12-22:26 */,
    );
}
fn request_view<'view>(
    request: &'view TerraneNsDepsWitnessRequestIdentity2F646570732F7769746E6573730052657175657374,
) -> witness::View<'view> {
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(witness::make_view(&(&*request).extensions().entry())) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-borrowed-interior-witness",
                                "witness::make_view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        6 /* terrane-site: src/main.trn:25:12-25:53 */,
    );
}
fn observe_header(
    action: std::sync::Arc<dyn Fn(&HeaderValue) -> bool + Send + Sync>,
    header: &HeaderValue,
) -> bool {
    return action(header);
}
#[derive(Clone)]
pub struct TerraneNsAppRootAliasIdentity2F61707000726F6F742D616C696173 {
    pub value: terrane_int_support::Int,
}
impl TerraneNsAppRootAliasIdentity2F61707000726F6F742D616C696173 {
    pub fn terrane_construct() -> Self {
        Self {
            value: terrane_int_support::Int::from(79_i128),
        }
    }
}
fn root_value(
    root: &mut witness::RootAlias<witness::Entry>,
) -> terrane_int_support::Int {
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&*root).view().value()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-borrowed-interior-witness",
                                "witness::Entry::value",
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
        7 /* terrane-site: src/main.trn:34:13-34:32 */,
    );
}
fn http_request_body(
    request: &mut TerraneNsDepsHttpRequestIdentity2F646570732F687474700052657175657374<
        String,
    >,
) -> String {
    let value: String;
    value = request.body().clone();
    return value;
}
fn http_response_body(
    response: &mut TerraneNsDepsHttpResponseIdentity2F646570732F6874747000526573706F6E7365<
        String,
    >,
) -> String {
    let value: String;
    value = response.body().clone();
    return value;
}
fn default_http_method(
    request: &mut axum_core::extract::Request<axum_core::body::Body>,
) -> String {
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&*request).method().as_str()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "http",
                                "http::Method::as_str",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value.to_owned())
            }
        }(),
        8 /* terrane-site: src/main.trn:47:13-47:38 */,
    );
}
fn default_http_status(
    response: &mut axum_core::response::Response<axum_core::body::Body>,
) -> Result<u16, TerraneError> {
    return Ok(
        __terrane_raised_err(
            terrane_int_support::coerce::<
                u16,
            >(
                &{
                    let __terrane_receiver_value_0 = &__terrane_raised_err(
                        || -> Result<_, crate::TerraneForeignError> {
                            {
                                let value = match std::panic::catch_unwind(
                                    std::panic::AssertUnwindSafe(|| -> Result<
                                        _,
                                        crate::TerraneForeignError,
                                    > { Ok((&*response).status()) }),
                                ) {
                                    Ok(result) => result?,
                                    Err(payload) => {
                                        return Err(
                                            crate::__terrane_dependency_panic(
                                                payload,
                                                "axum-core",
                                                "axum_core::response::Response::status",
                                            ),
                                        );
                                    }
                                };
                                Ok::<_, crate::TerraneForeignError>(value)
                            }
                        }(),
                        9 /* terrane-site: src/main.trn:50:14-50:30 */,
                    )?;
                    let __terrane_native_input_0 = &__terrane_receiver_value_0;
                    __terrane_raised_err(
                        || -> Result<_, crate::TerraneForeignError> {
                            {
                                let value = match std::panic::catch_unwind(
                                    std::panic::AssertUnwindSafe(|| -> Result<
                                        _,
                                        crate::TerraneForeignError,
                                    > { Ok(__terrane_native_input_0.as_u16()) }),
                                ) {
                                    Ok(result) => result?,
                                    Err(payload) => {
                                        return Err(
                                            crate::__terrane_dependency_panic(
                                                payload,
                                                "http",
                                                "http::StatusCode::as_u16",
                                            ),
                                        );
                                    }
                                };
                                Ok::<
                                    _,
                                    crate::TerraneForeignError,
                                >(terrane_int_support::Int::from_u128(value as u128))
                            }
                        }(),
                        10 /* terrane-site: src/main.trn:50:13-50:39 */,
                    )?
                },
            ),
            10 /* terrane-site: src/main.trn:50:13-50:39 */,
        )?,
    );
}
fn http_peer_ip(peer: &axum::extract::ConnectInfo<std::net::SocketAddr>) -> String {
    let payload: NativeSocketAddress;
    let value: String;
    payload = {
        let __terrane_snapshot = peer.0.clone();
        __terrane_snapshot
    };
    value = payload.ip().to_string();
    return value;
}
fn default_http_peer(
    request: &axum_core::extract::Request<axum_core::body::Body>,
) -> Option<String> {
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            (&*request)
                                .extensions()
                                .get::<axum::extract::ConnectInfo<std::net::SocketAddr>>()
                                .map({
                                    move |borrowed_argument_0| {
                                        match || -> Result<_, crate::TerraneForeignError> {
                                            let callback_value = http_peer_ip(borrowed_argument_0);
                                            Ok(callback_value)
                                        }() {
                                            Ok(value) => value,
                                            Err(error) => std::panic::panic_any(error.0),
                                        }
                                    }
                                }),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "std",
                                "std::option::Option::map",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        11 /* terrane-site: src/main.trn:59:12-61:27 */,
    );
}
fn main() {
    let request: TerraneNsDepsWitnessRequestIdentity2F646570732F7769746E6573730052657175657374;
    let selected: Option<Entry>;
    let mapped: Option<terrane_int_support::Int>;
    let returned: Option<terrane_int_support::Int>;
    let inferred: Option<terrane_int_support::Int>;
    let mut host: Host;
    let mut failure: Option<TerraneError> = None;
    let mut message: Option<String> = None;
    let mut headers: http::HeaderMap<http::HeaderValue>;
    let missing: Option<bool>;
    let name: HeaderName;
    let value: HeaderValue;
    let before: Option<bool>;
    let marked: Option<bool>;
    let anonymous_reset: Option<bool>;
    let anonymous_update: std::sync::Arc<dyn Fn(&mut HeaderValue) -> bool + Send + Sync>;
    let anonymous_result: Option<bool>;
    let anonymous_observed: Option<bool>;
    let mut snapshot: Option<HeaderValue>;
    let cleared: Option<bool>;
    let after: Option<bool>;
    let anonymous_read: std::sync::Arc<dyn Fn(&HeaderValue) -> bool + Send + Sync>;
    let anonymous_read_result: Option<bool>;
    let mutable_read: Option<bool>;
    let empty: Option<bool>;
    let __trn_66696e616c: Option<bool>;
    let mut direct: HeaderValue;
    let aliased_update: std::sync::Arc<dyn Fn(&mut HeaderValue) -> bool + Send + Sync>;
    let mut aliased: HeaderValue;
    let named_update: std::sync::Arc<dyn Fn(&mut HeaderValue) -> bool + Send + Sync>;
    let mut named_target: HeaderValue;
    let mut observers: terrane_collection_support::List<
        std::sync::Arc<dyn Fn(&HeaderValue) -> bool + Send + Sync>,
    >;
    let mut observer: std::sync::Arc<dyn Fn(&HeaderValue) -> bool + Send + Sync>;
    let mut root: witness::RootOnly<witness::Entry>;
    let source_root: TerraneNsAppRootAliasIdentity2F61707000726F6F742D616C696173;
    let mut http_request: http::Request<String>;
    let mut http_response: http::Response<String>;
    let mut default_request: axum_core::extract::Request<axum_core::body::Body>;
    let mut default_response: axum_core::response::Response<axum_core::body::Body>;
    request = {
        let __terrane_conversion_input_0 = terrane_int_support::Int::from(41_i128);
        __terrane_raised(
            terrane_static_trn_54657272616e654e73446570735769746e657373526571756573744964656e74697479324636343635373037333246373736393734364536353733373330303532363537313735363537333734_new(
                __terrane_conversion_input_0,
            ),
            12 /* terrane-site: src/main.trn:64:15-64:31 */,
        )
    };
    (&request).extensions();
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok((&request).extensions().entry().value()) })) {
        Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-borrowed-interior-witness",
        "witness::Entry::value")) }; Ok:: < _, crate ::TerraneForeignError >
        (terrane_int_support::Int::from(i128::from(value))) } } (),
        13 /* terrane-site: src/main.trn:66:13-66:50 */))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(consume(&(&request)
        .extensions().entry()), 14 /* terrane-site: src/main.trn:67:13-67:52 */))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok((&request).headers().length()) })) { Ok(result) =>
        result ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-borrowed-interior-witness", "witness::Header::length")) }; Ok:: < _,
        crate ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value)))
        } } (), 15 /* terrane-site: src/main.trn:68:13-68:39 */))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(clone_count(),
        16 /* terrane-site: src/main.trn:69:13-69:25 */))
    );
    selected = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&request).extensions().get::<witness::Entry>().cloned()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "std",
                                "std::option::Option::cloned",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        17 /* terrane-site: src/main.trn:70:27-70:63 */,
    );
    if (&selected).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(match &selected { Some(value) => value, _
            => unreachable!("flow-proven storage refinement") } .value()) })) {
            Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-borrowed-interior-witness",
            "witness::Entry::value")) }; Ok:: < _, crate ::TerraneForeignError >
            (terrane_int_support::Int::from(i128::from(value))) } } (),
            18 /* terrane-site: src/main.trn:72:17-72:32 */))
        );
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(clone_count(),
        19 /* terrane-site: src/main.trn:73:13-73:25 */))
    );
    mapped = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            (&request)
                                .extensions()
                                .get::<witness::Entry>()
                                .map({
                                    move |borrowed_argument_0| {
                                        match || -> Result<_, crate::TerraneForeignError> {
                                            let callback_value = entry_value(borrowed_argument_0);
                                            Ok(
                                                terrane_int_support::coerce::<i64>(&callback_value)
                                                    .map_err(|error| crate::TerraneForeignError(
                                                        crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
                                                    ))?,
                                            )
                                        }() {
                                            Ok(value) => value,
                                            Err(error) => std::panic::panic_any(error.0),
                                        }
                                    }
                                }),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "std",
                                "std::option::Option::map",
                            ),
                        );
                    }
                };
                Ok::<
                    _,
                    crate::TerraneForeignError,
                >(value.map(|value| terrane_int_support::Int::from(i128::from(value))))
            }
        }(),
        20 /* terrane-site: src/main.trn:74:23-74:79 */,
    );
    if (&mapped).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&match &mapped { Some(value) =>
            value, _ => unreachable!("flow-proven storage refinement") })
        );
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(clone_count(),
        21 /* terrane-site: src/main.trn:77:13-77:25 */))
    );
    returned = mapped_entry(&request);
    if (&returned).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&match &returned { Some(value) =>
            value, _ => unreachable!("flow-proven storage refinement") })
        );
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(clone_count(),
        22 /* terrane-site: src/main.trn:81:13-81:25 */))
    );
    inferred = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            (&request)
                                .extensions()
                                .get::<witness::Entry>()
                                .map({
                                    move |borrowed_argument_0| {
                                        match || -> Result<_, crate::TerraneForeignError> {
                                            let callback_value = entry_value(borrowed_argument_0);
                                            Ok(
                                                terrane_int_support::coerce::<i64>(&callback_value)
                                                    .map_err(|error| crate::TerraneForeignError(
                                                        crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
                                                    ))?,
                                            )
                                        }() {
                                            Ok(value) => value,
                                            Err(error) => std::panic::panic_any(error.0),
                                        }
                                    }
                                }),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "std",
                                "std::option::Option::map",
                            ),
                        );
                    }
                };
                Ok::<
                    _,
                    crate::TerraneForeignError,
                >(value.map(|value| terrane_int_support::Int::from(i128::from(value))))
            }
        }(),
        23 /* terrane-site: src/main.trn:82:25-82:70 */,
    );
    if (&inferred).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&match &inferred { Some(value) =>
            value, _ => unreachable!("flow-proven storage refinement") })
        );
    }
    host = __terrane_raised(
        terrane_static_trn_486f7374_new(),
        24 /* terrane-site: src/main.trn:85:12-85:22 */,
    );
    {
        let __terrane_conversion_input_0 = terrane_int_support::Int::from(7_i128);
        let __terrane_checked_native_input_0 = __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                Ok(
                    terrane_int_support::coerce::<i64>(&__terrane_conversion_input_0)
                        .map_err(|error| crate::TerraneForeignError(
                            crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
                        ))?,
                )
            }(),
            25 /* terrane-site: src/main.trn:86:35-86:36 */,
        );
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let _ = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok({
                                let _ = host
                                    .base_mut()
                                    .draw_circle(__terrane_checked_native_input_0);
                            })
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-borrowed-interior-witness",
                                    "witness::Canvas::draw_circle",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(())
                }
            }(),
            26 /* terrane-site: src/main.trn:86:5-86:36 */,
        )
    };
    {
        let __terrane_conversion_input_0 = terrane_int_support::Int::from(11_i128);
        let __terrane_checked_native_input_0 = __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                Ok(
                    terrane_int_support::coerce::<i64>(&__terrane_conversion_input_0)
                        .map_err(|error| crate::TerraneForeignError(
                            crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
                        ))?,
                )
            }(),
            27 /* terrane-site: src/main.trn:87:35-87:37 */,
        );
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let _ = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok({
                                let _ = host
                                    .base_mut()
                                    .draw_circle(__terrane_checked_native_input_0);
                            })
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-borrowed-interior-witness",
                                    "witness::Canvas::draw_circle",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(())
                }
            }(),
            28 /* terrane-site: src/main.trn:87:5-87:37 */,
        )
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok((&host).total()) })) { Ok(result) => result ?,
        Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-borrowed-interior-witness", "witness::Host::total")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) } }
        (), 29 /* terrane-site: src/main.trn:88:13-88:24 */))
    );
    let __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            {
                let __terrane_conversion_input_0 = terrane_int_support::Int::from(
                    9223372036854775808_i128,
                );
                let __terrane_checked_native_input_0 = __terrane_raised_completion!(
                    | | -> Result < _, crate ::TerraneForeignError > {
                    Ok(terrane_int_support::coerce:: < i64 >
                    (&__terrane_conversion_input_0).map_err(| error | crate
                    ::TerraneForeignError(crate ::TerraneRaised::raised(error, crate
                    ::TERRANE_NO_SITE))) ?) } (), 30 /* terrane-site: src/main.trn:90:39-90:58 */
                );
                __terrane_raised_completion!(
                    | | -> Result < _, crate ::TerraneForeignError > { { let _ = match
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result <
                    _, crate ::TerraneForeignError > { Ok({ let _ = host.base_mut()
                    .draw_circle(__terrane_checked_native_input_0); }) })) { Ok(result)
                    => result ?, Err(payload) => return Err(crate
                    ::__terrane_dependency_panic(payload,
                    "terrane-borrowed-interior-witness", "witness::Canvas::draw_circle"))
                    }; Ok:: < _, crate ::TerraneForeignError > (()) } } (),
                    31 /* terrane-site: src/main.trn:90:9-90:58 */
                )
            };
            TerraneCompletion::Normal
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0
                    && __terrane_error_0.kind
                        == TerraneErrorKind::IntegerConversionOverflow
                {
                    __terrane_handled_0 = true;
                    println!("{}", String::from("narrowing rejected before producer"));
                }
                if !__terrane_handled_0 {
                    return TerraneCompletion::Error(__terrane_error_0);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_0 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    let __terrane_completion_1: TerraneCompletion<()> = (|| {
        let __terrane_try_1: TerraneCompletion<()> = (|| {
            {
                let __terrane_conversion_input_0 = terrane_int_support::Int::from(
                    5_i128,
                );
                let __terrane_checked_native_input_0 = __terrane_raised_completion!(
                    | | -> Result < _, crate ::TerraneForeignError > {
                    Ok(terrane_int_support::coerce:: < i64 >
                    (&__terrane_conversion_input_0).map_err(| error | crate
                    ::TerraneForeignError(crate ::TerraneRaised::raised(error, crate
                    ::TERRANE_NO_SITE))) ?) } (), 32 /* terrane-site: src/main.trn:94:39-94:40 */
                );
                __terrane_raised_completion!(
                    | | -> Result < _, crate ::TerraneForeignError > { { let _ = match
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result <
                    _, crate ::TerraneForeignError > { Ok({ let _ = host.base_mut()
                    .draw_circle(__terrane_checked_native_input_0); }) })) { Ok(result)
                    => result ?, Err(payload) => return Err(crate
                    ::__terrane_dependency_panic(payload,
                    "terrane-borrowed-interior-witness", "witness::Canvas::draw_circle"))
                    }; Ok:: < _, crate ::TerraneForeignError > (()) } } (),
                    33 /* terrane-site: src/main.trn:94:9-94:40 */
                )
            };
            TerraneCompletion::Normal
        })();
        match __terrane_try_1 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_1) => {
                let mut __terrane_handled_1 = false;
                if !__terrane_handled_1
                    && __terrane_error_1.kind
                        == TerraneErrorKind::Custom(DescriptorId(1))
                {
                    __terrane_handled_1 = true;
                    let _ = failure.insert(__terrane_error_1.clone());
                    let _ = message
                        .insert(
                            failure
                                .as_ref()
                                .expect("flow-proven available binding")
                                .message()
                                .to_owned(),
                        );
                    println!(
                        "{}{}", String::from("borrowed producer panic caught: "),
                        terrane_scalar_support::scalar_text(&{ let
                        __terrane_string_argument_0 = "base_mut panic witness"; message
                        .as_ref().expect("flow-proven available binding")
                        .contains(std::convert::AsRef:: < str >
                        ::as_ref(&__terrane_string_argument_0)) })
                    );
                }
                if !__terrane_handled_1 {
                    return TerraneCompletion::Error(__terrane_error_1);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_1 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok((&{ let __terrane_conversion_input_0 =
        terrane_int_support::Int::from(43_i128);
        __terrane_raised(terrane_static_trn_54657272616e654e73446570735769746e657373526571756573744964656e74697479324636343635373037333246373736393734364536353733373330303532363537313735363537333734_new(__terrane_conversion_input_0),
        34 /* terrane-site: src/main.trn:98:16-98:32 */) }).extensions().entry()
        .value()) })) { Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-borrowed-interior-witness",
        "witness::Entry::value")) }; Ok:: < _, crate ::TerraneForeignError >
        (terrane_int_support::Int::from(i128::from(value))) } } (),
        35 /* terrane-site: src/main.trn:98:13-98:61 */))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(root_count(),
        36 /* terrane-site: src/main.trn:99:13-99:24 */))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1 =
        request_view; __terrane_raised(render(&request, __terrane_conversion_input_1),
        37 /* terrane-site: src/main.trn:100:13-100:42 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(clone_count(),
        38 /* terrane-site: src/main.trn:101:13-101:25 */))
    );
    headers = __terrane_raised(
        terrane_static_trn_4865616465724d6170_new(),
        39 /* terrane-site: src/main.trn:103:15-103:30 */,
    );
    missing = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            headers
                                .get_mut(String::from("forwarded"))
                                .map({
                                    move |borrowed_argument_0| {
                                        match || -> Result<_, crate::TerraneForeignError> {
                                            let callback_value = mark_sensitive(borrowed_argument_0);
                                            Ok(callback_value)
                                        }() {
                                            Ok(value) => value,
                                            Err(error) => std::panic::panic_any(error.0),
                                        }
                                    }
                                }),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "std",
                                "std::option::Option::map",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        40 /* terrane-site: src/main.trn:104:25-104:75 */,
    );
    println!("{}", terrane_scalar_support::scalar_text(&(&missing).is_none()));
    name = __terrane_raised(
        terrane_static_trn_4865616465724e616d65_from_str("forwarded"),
        41 /* terrane-site: src/main.trn:106:12-106:45 */,
    );
    value = __terrane_raised(
        terrane_static_trn_48656164657256616c7565_from_str("initial"),
        42 /* terrane-site: src/main.trn:107:13-107:45 */,
    );
    {
        let __terrane_conversion_input_0 = name;
        let __terrane_conversion_input_1 = value;
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let _ = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok({
                                let _ = headers
                                    .insert(
                                        __terrane_conversion_input_0,
                                        __terrane_conversion_input_1,
                                    );
                            })
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "http",
                                    "http::HeaderMap::insert",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(())
                }
            }(),
            43 /* terrane-site: src/main.trn:108:5-108:32 */,
        )
    };
    before = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            (&headers)
                                .get(String::from("forwarded"))
                                .map({
                                    move |borrowed_argument_0| {
                                        match || -> Result<_, crate::TerraneForeignError> {
                                            let callback_value = read_sensitive(borrowed_argument_0);
                                            Ok(callback_value)
                                        }() {
                                            Ok(value) => value,
                                            Err(error) => std::panic::panic_any(error.0),
                                        }
                                    }
                                }),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "std",
                                "std::option::Option::map",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        44 /* terrane-site: src/main.trn:109:24-109:70 */,
    );
    if (&before).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&* match &before { Some(value) =>
            value, _ => unreachable!("flow-proven storage refinement") })
        );
    }
    marked = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            headers
                                .get_mut(String::from("forwarded"))
                                .map({
                                    move |borrowed_argument_0| {
                                        match || -> Result<_, crate::TerraneForeignError> {
                                            let callback_value = mark_sensitive(borrowed_argument_0);
                                            Ok(callback_value)
                                        }() {
                                            Ok(value) => value,
                                            Err(error) => std::panic::panic_any(error.0),
                                        }
                                    }
                                }),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "std",
                                "std::option::Option::map",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        45 /* terrane-site: src/main.trn:112:24-112:74 */,
    );
    if (&marked).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&* match &marked { Some(value) =>
            value, _ => unreachable!("flow-proven storage refinement") })
        );
    }
    anonymous_reset = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            headers
                                .get_mut(String::from("forwarded"))
                                .map({
                                    move |borrowed_argument_0| {
                                        match || -> Result<_, crate::TerraneForeignError> {
                                            let callback_value = clear_sensitive(borrowed_argument_0);
                                            Ok(callback_value)
                                        }() {
                                            Ok(value) => value,
                                            Err(error) => std::panic::panic_any(error.0),
                                        }
                                    }
                                }),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "std",
                                "std::option::Option::map",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        46 /* terrane-site: src/main.trn:115:33-115:84 */,
    );
    if (&anonymous_reset).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&* match &anonymous_reset {
            Some(value) => value, _ => unreachable!("flow-proven storage refinement") })
        );
    }
    anonymous_update = {
        std::sync::Arc::new(move |header: &mut HeaderValue| -> bool {
            {
                let __terrane_conversion_input_0 = true;
                __terrane_raised(
                    || -> Result<_, crate::TerraneForeignError> {
                        {
                            let _ = match std::panic::catch_unwind(
                                std::panic::AssertUnwindSafe(|| -> Result<
                                    _,
                                    crate::TerraneForeignError,
                                > {
                                    Ok({
                                        let _ = (*header)
                                            .set_sensitive(__terrane_conversion_input_0);
                                    })
                                }),
                            ) {
                                Ok(result) => result?,
                                Err(payload) => {
                                    return Err(
                                        crate::__terrane_dependency_panic(
                                            payload,
                                            "http",
                                            "http::HeaderValue::set_sensitive",
                                        ),
                                    );
                                }
                            };
                            Ok::<_, crate::TerraneForeignError>(())
                        }
                    }(),
                    47 /* terrane-site: src/main.trn:119:9-119:35 */,
                )
            };
            return true;
        })
    };
    anonymous_result = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            headers
                                .get_mut(String::from("forwarded"))
                                .map({
                                    let borrowed_callback = &anonymous_update;
                                    move |borrowed_argument_0| {
                                        match || -> Result<_, crate::TerraneForeignError> {
                                            let callback_value = borrowed_callback(borrowed_argument_0);
                                            Ok(callback_value)
                                        }() {
                                            Ok(value) => value,
                                            Err(error) => std::panic::panic_any(error.0),
                                        }
                                    }
                                }),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "std",
                                "std::option::Option::map",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        48 /* terrane-site: src/main.trn:121:34-121:86 */,
    );
    if (&anonymous_result).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&* match &anonymous_result {
            Some(value) => value, _ => unreachable!("flow-proven storage refinement") })
        );
    }
    anonymous_observed = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            (&headers)
                                .get(String::from("forwarded"))
                                .map({
                                    move |borrowed_argument_0| {
                                        match || -> Result<_, crate::TerraneForeignError> {
                                            let callback_value = read_sensitive(borrowed_argument_0);
                                            Ok(callback_value)
                                        }() {
                                            Ok(value) => value,
                                            Err(error) => std::panic::panic_any(error.0),
                                        }
                                    }
                                }),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "std",
                                "std::option::Option::map",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        49 /* terrane-site: src/main.trn:124:36-124:82 */,
    );
    if (&anonymous_observed).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&* match &anonymous_observed {
            Some(value) => value, _ => unreachable!("flow-proven storage refinement") })
        );
    }
    snapshot = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(headers.get_mut(String::from("forwarded")).cloned()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "std",
                                "std::option::Option::cloned",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        50 /* terrane-site: src/main.trn:127:33-127:71 */,
    );
    cleared = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            headers
                                .get_mut(String::from("forwarded"))
                                .map({
                                    move |borrowed_argument_0| {
                                        match || -> Result<_, crate::TerraneForeignError> {
                                            let callback_value = clear_sensitive(borrowed_argument_0);
                                            Ok(callback_value)
                                        }() {
                                            Ok(value) => value,
                                            Err(error) => std::panic::panic_any(error.0),
                                        }
                                    }
                                }),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "std",
                                "std::option::Option::map",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        51 /* terrane-site: src/main.trn:128:25-128:76 */,
    );
    if (&cleared).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&* match &cleared { Some(value) =>
            value, _ => unreachable!("flow-proven storage refinement") })
        );
    }
    after = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            (&headers)
                                .get(String::from("forwarded"))
                                .map({
                                    move |borrowed_argument_0| {
                                        match || -> Result<_, crate::TerraneForeignError> {
                                            let callback_value = read_sensitive(borrowed_argument_0);
                                            Ok(callback_value)
                                        }() {
                                            Ok(value) => value,
                                            Err(error) => std::panic::panic_any(error.0),
                                        }
                                    }
                                }),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "std",
                                "std::option::Option::map",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        52 /* terrane-site: src/main.trn:131:23-131:69 */,
    );
    anonymous_read = {
        std::sync::Arc::new(move |header: &HeaderValue| -> bool {
            return __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > { Ok((&*header).is_sensitive()) }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "http",
                                        "http::HeaderValue::is_sensitive",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),
                53 /* terrane-site: src/main.trn:133:16-133:36 */,
            );
        })
    };
    anonymous_read_result = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            (&headers)
                                .get(String::from("forwarded"))
                                .map({
                                    let borrowed_callback = &anonymous_read;
                                    move |borrowed_argument_0| {
                                        match || -> Result<_, crate::TerraneForeignError> {
                                            let callback_value = borrowed_callback(borrowed_argument_0);
                                            Ok(callback_value)
                                        }() {
                                            Ok(value) => value,
                                            Err(error) => std::panic::panic_any(error.0),
                                        }
                                    }
                                }),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "std",
                                "std::option::Option::map",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        54 /* terrane-site: src/main.trn:134:39-134:85 */,
    );
    if (&anonymous_read_result).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&* match &anonymous_read_result {
            Some(value) => value, _ => unreachable!("flow-proven storage refinement") })
        );
    }
    mutable_read = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            headers
                                .get_mut(String::from("forwarded"))
                                .map({
                                    let borrowed_callback = &anonymous_read;
                                    move |borrowed_argument_0| {
                                        match || -> Result<_, crate::TerraneForeignError> {
                                            let callback_value = borrowed_callback(borrowed_argument_0);
                                            Ok(callback_value)
                                        }() {
                                            Ok(value) => value,
                                            Err(error) => std::panic::panic_any(error.0),
                                        }
                                    }
                                }),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "std",
                                "std::option::Option::map",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        55 /* terrane-site: src/main.trn:137:30-137:80 */,
    );
    if (&mutable_read).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&* match &mutable_read {
            Some(value) => value, _ => unreachable!("flow-proven storage refinement") })
        );
    }
    if (&after).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&* match &after { Some(value) =>
            value, _ => unreachable!("flow-proven storage refinement") })
        );
    }
    if (&snapshot).is_some() {
        {
            let __terrane_conversion_input_0 = false;
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let _ = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > {
                                Ok({
                                    let _ = match &mut snapshot {
                                        Some(value) => value,
                                        _ => unreachable!("flow-proven storage refinement"),
                                    }
                                        .set_sensitive(__terrane_conversion_input_0);
                                })
                            }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "http",
                                        "http::HeaderValue::set_sensitive",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(())
                    }
                }(),
                56 /* terrane-site: src/main.trn:143:9-143:38 */,
            )
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(match &snapshot { Some(value) => value, _
            => unreachable!("flow-proven storage refinement") } .is_sensitive()) })) {
            Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "http",
            "http::HeaderValue::is_sensitive")) }; Ok:: < _, crate ::TerraneForeignError
            > (value) } } (), 57 /* terrane-site: src/main.trn:144:17-144:39 */))
        );
    }
    __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let _ = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok({
                            let _ = headers
                                .get_mut(String::from("forwarded"))
                                .map({
                                    move |borrowed_argument_0| {
                                        match || -> Result<_, crate::TerraneForeignError> {
                                            let callback_value = mark_sensitive(borrowed_argument_0);
                                            Ok(callback_value)
                                        }() {
                                            Ok(value) => value,
                                            Err(error) => std::panic::panic_any(error.0),
                                        }
                                    }
                                });
                        })
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "std",
                                "std::option::Option::map",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(())
            }
        }(),
        58 /* terrane-site: src/main.trn:145:5-145:55 */,
    );
    empty = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            headers
                                .get_mut(String::from("forwarded"))
                                .and_then({
                                    move |borrowed_argument_0| {
                                        match || -> Result<_, crate::TerraneForeignError> {
                                            let callback_value = clear_sensitive_optional(
                                                borrowed_argument_0,
                                            );
                                            Ok(callback_value)
                                        }() {
                                            Ok(value) => value,
                                            Err(error) => std::panic::panic_any(error.0),
                                        }
                                    }
                                }),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "std",
                                "std::option::Option::and_then",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        59 /* terrane-site: src/main.trn:146:23-146:88 */,
    );
    println!("{}", terrane_scalar_support::scalar_text(&(&empty).is_none()));
    __trn_66696e616c = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            (&headers)
                                .get(String::from("forwarded"))
                                .map({
                                    move |borrowed_argument_0| {
                                        match || -> Result<_, crate::TerraneForeignError> {
                                            let callback_value = read_sensitive(borrowed_argument_0);
                                            Ok(callback_value)
                                        }() {
                                            Ok(value) => value,
                                            Err(error) => std::panic::panic_any(error.0),
                                        }
                                    }
                                }),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "std",
                                "std::option::Option::map",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),
        60 /* terrane-site: src/main.trn:148:23-148:69 */,
    );
    if (&__trn_66696e616c).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&* match &__trn_66696e616c {
            Some(value) => value, _ => unreachable!("flow-proven storage refinement") })
        );
    }
    direct = __terrane_raised(
        terrane_static_trn_48656164657256616c7565_from_str("direct"),
        61 /* terrane-site: src/main.trn:152:14-152:45 */,
    );
    anonymous_update(&mut direct);
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok((&direct).is_sensitive()) })) { Ok(result) => result
        ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload, "http",
        "http::HeaderValue::is_sensitive")) }; Ok:: < _, crate ::TerraneForeignError >
        (value) } } (), 62 /* terrane-site: src/main.trn:154:13-154:33 */))
    );
    println!("{}", terrane_scalar_support::scalar_text(&anonymous_read(&direct)));
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&observe_header(std::sync::Arc::new(read_sensitive),
        &direct))
    );
    aliased_update = anonymous_update.clone();
    aliased = __terrane_raised(
        terrane_static_trn_48656164657256616c7565_from_str("aliased"),
        63 /* terrane-site: src/main.trn:158:15-158:47 */,
    );
    aliased_update(&mut aliased);
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok((&aliased).is_sensitive()) })) { Ok(result) =>
        result ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "http", "http::HeaderValue::is_sensitive")) }; Ok:: < _, crate
        ::TerraneForeignError > (value) } } (), 64 /* terrane-site: src/main.trn:160:13-160:34 */))
    );
    named_update = std::sync::Arc::new(mark_sensitive);
    named_target = __terrane_raised(
        terrane_static_trn_48656164657256616c7565_from_str("named"),
        65 /* terrane-site: src/main.trn:162:20-162:50 */,
    );
    named_update(&mut named_target);
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok((&named_target).is_sensitive()) })) { Ok(result) =>
        result ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "http", "http::HeaderValue::is_sensitive")) }; Ok:: < _, crate
        ::TerraneForeignError > (value) } } (), 66 /* terrane-site: src/main.trn:164:13-164:39 */))
    );
    observers = terrane_collection_support::List::<
        std::sync::Arc<dyn Fn(&HeaderValue) -> bool + Send + Sync>,
    >::new(vec![std::sync::Arc::new(read_sensitive)]);
    let __terrane_iterable_0 = observers.clone();
    let mut __terrane_iterator_0 = terrane_collection_support::slice_iterator(
        __terrane_iterable_0.as_slice(),
    );
    loop {
        observer = match __terrane_iterator_0.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!("{}", terrane_scalar_support::scalar_text(&observer(&named_target)));
    }
    {
        let __terrane_collection_argument_0 = std::sync::Arc::new(read_sensitive);
        observers.append(__terrane_collection_argument_0);
    };
    {
        let __terrane_collection_argument_0 = __terrane_raised(
            terrane_collection_support::index_from_int(
                &terrane_int_support::Int::from(0_i128),
            ),
            67 /* terrane-site: src/main.trn:169:5-169:37 */,
        );
        let __terrane_collection_argument_1 = std::sync::Arc::new(read_sensitive);
        __terrane_raised(
            observers
                .set(__terrane_collection_argument_0, __terrane_collection_argument_1),
            67 /* terrane-site: src/main.trn:169:5-169:37 */,
        );
    };
    {
        let __terrane_index = __terrane_raised(
            terrane_collection_support::index_from_int(
                &terrane_int_support::Int::from(0_i128),
            ),
            68 /* terrane-site: src/main.trn:170:5-170:34 */,
        );
        let __terrane_value = std::sync::Arc::new(read_sensitive);
        let _ = __terrane_raised(
            observers.set(__terrane_index, __terrane_value),
            68 /* terrane-site: src/main.trn:170:5-170:34 */,
        );
    }
    let __terrane_iterable_1 = observers;
    let mut __terrane_iterator_1 = terrane_collection_support::slice_iterator(
        __terrane_iterable_1.as_slice(),
    );
    loop {
        observer = match __terrane_iterator_1.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!("{}", terrane_scalar_support::scalar_text(&observer(&named_target)));
    }
    root = __terrane_raised(
        root_only(),
        69 /* terrane-site: src/main.trn:173:12-173:22 */,
    );
    println!("{}", terrane_scalar_support::scalar_text(&root_value(&mut root)));
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(clone_count(),
        70 /* terrane-site: src/main.trn:175:13-175:25 */))
    );
    source_root = TerraneNsAppRootAliasIdentity2F61707000726F6F742D616C696173::terrane_construct();
    println!("{}", terrane_scalar_support::scalar_text(&source_root.value));
    http_request = ::http::Request::new(String::from("request-body"));
    println!(
        "{}", terrane_scalar_support::scalar_text(&http_request_body(&mut http_request))
    );
    http_response = ::http::Response::new(String::from("response-body"));
    println!(
        "{}", terrane_scalar_support::scalar_text(&http_response_body(&mut
        http_response))
    );
    default_request = {
        let __terrane_conversion_input_0 = __terrane_raised(
            terrane_static_trn_426f6479_empty(),
            71 /* terrane-site: src/main.trn:184:49-184:65 */,
        );
        __terrane_raised(
            terrane_static_trn_54657272616e654e73446570734178756d436f726545787472616374526571756573744964656e746974793246363436353730373332463631373837353644324436333646373236353246363537383734373236313633373430303532363537313735363537333734_new::<
                axum_core::body::Body,
            >(__terrane_conversion_input_0),
            72 /* terrane-site: src/main.trn:184:23-184:66 */,
        )
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&default_http_method(&mut
        default_request))
    );
    default_response = {
        let __terrane_conversion_input_0 = __terrane_raised(
            terrane_static_trn_426f6479_empty(),
            73 /* terrane-site: src/main.trn:186:51-186:67 */,
        );
        __terrane_raised(
            terrane_static_trn_54657272616e654e73446570734178756d436f7265526573706f6e7365526573706f6e73654964656e74697479324636343635373037333246363137383735364432443633364637323635324637323635373337303646364537333635303035323635373337303646364537333635_new::<
                axum_core::body::Body,
            >(__terrane_conversion_input_0),
            74 /* terrane-site: src/main.trn:186:24-186:68 */,
        )
    };
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_traced(default_http_status(&mut
        default_response), 75 /* terrane-site: src/main.trn:187:13-187:50 */))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&default_http_peer(&default_request)
        .is_none())
    );
}
