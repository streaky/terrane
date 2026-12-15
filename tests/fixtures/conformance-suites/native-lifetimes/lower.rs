// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: tests/integration/completion-finally-view-post-read/case.trn
// Namespace: completion-finally-view-post-read
fn test_scenario_terrane_completion_finally_view_post_read() {
    let h: Holder;
    let k: Holder;
    let mut v: Option<terrane_query_witness::View<'_>> = None;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            0 /* terrane-site: tests/integration/completion-finally-view-post-read/case.trn:6:9-6:21 */,
    );
    k = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            1 /* terrane-site: tests/integration/completion-finally-view-post-read/case.trn:7:9-7:21 */,
    );
    let _ = v
        .insert(
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > { Ok((&h).view()) }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-query-witness",
                                        "terrane_query_witness::Holder::view",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),

                    2 /* terrane-site: tests/integration/completion-finally-view-post-read/case.trn:8:9-8:16 */,
            ),
        );
    let mut __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            println!(
                "{}", terrane_scalar_support::scalar_text(&__terrane_raised_completion!(|
                | -> Result < _, crate ::TerraneForeignError > { { let value = match
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
                crate ::TerraneForeignError > { Ok(v.take()
                .expect("flow-proven availability").into_size()) })) { Ok(result) =>
                result ?, Err(payload) => return Err(crate
                ::__terrane_dependency_panic(payload, "terrane-query-witness",
                "terrane_query_witness::View::into_size")) }; Ok:: < _, crate
                ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
                u128)) } } (), 3 /* terrane-site: tests/integration/completion-finally-view-post-read/case.trn:10:17-10:29 */))
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0 {
                    return TerraneCompletion::Error(__terrane_error_0);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    let __terrane_finally_0: TerraneCompletion<()> = (|| {
        let _ = v
            .insert(
                __terrane_raised_completion!(
                    | | -> Result < _, crate ::TerraneForeignError > { { let value =
                    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
                    Result < _, crate ::TerraneForeignError > { Ok((&k).view()) })) {
                    Ok(result) => result ?, Err(payload) => return Err(crate
                    ::__terrane_dependency_panic(payload, "terrane-query-witness",
                    "terrane_query_witness::Holder::view")) }; Ok:: < _, crate
                    ::TerraneForeignError > (value) } } (), 4 /* terrane-site: tests/integration/completion-finally-view-post-read/case.trn:12:13-12:20 */
                ),
            );
        TerraneCompletion::Normal
    })();
    match __terrane_finally_0 {
        TerraneCompletion::Normal => {}
        replacement => __terrane_completion_0 = replacement,
    }
    match __terrane_completion_0 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &v.as_ref()
        .expect("flow-proven available binding") { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.size())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::View::size")), 5 /* terrane-site: tests/integration/completion-finally-view-post-read/case.trn:13:13-13:20 */) } as
        u128) })
    );
}
// Source: tests/integration/completion-native-catch-post-read/case.trn
// Namespace: completion-native-catch-post-read
fn test_scenario_terrane_completion_native_catch_post_read() {
    let mut c: Cl;
    c = __terrane_raised(
        terrane_static_trn_436c_new(),

            6 /* terrane-site: tests/integration/completion-native-catch-post-read/case.trn:6:9-6:17 */,
    );
    let __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            println!(
                "{}", terrane_scalar_support::scalar_text(&__terrane_raised_completion!(|
                | -> Result < _, crate ::TerraneForeignError > { { let value = match
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
                crate ::TerraneForeignError > { Ok(c.clone().into_value()) })) {
                Ok(result) => result ?, Err(payload) => return Err(crate
                ::__terrane_dependency_panic(payload, "terrane-query-witness",
                "terrane_query_witness::Cl::into_value")) }; Ok:: < _, crate
                ::TerraneForeignError >
                (terrane_int_support::Int::from(i128::from(value))) } } (),
                7 /* terrane-site: tests/integration/completion-native-catch-post-read/case.trn:8:17-8:30 */))
            );
            c = __terrane_raised_completion!(
                terrane_static_trn_436c_new(), 8 /* terrane-site: tests/integration/completion-native-catch-post-read/case.trn:9:13-9:21 */
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0 {
                    __terrane_handled_0 = true;
                    println!("{}", terrane_scalar_support::scalar_text(&1));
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
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ terrane_int_support::Int::from(match
        &c { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.value())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Cl::value")), 9 /* terrane-site: tests/integration/completion-native-catch-post-read/case.trn:12:13-12:21 */) } as
        i128) })
    );
}
// Source: tests/integration/completion-native-post-read/case.trn
// Namespace: completion-native-post-read
fn test_scenario_terrane_completion_native_post_read() {
    let mut c: Cl;
    c = __terrane_raised(
        terrane_static_trn_436c_new(),

            10 /* terrane-site: tests/integration/completion-native-post-read/case.trn:6:9-6:17 */,
    );
    let mut __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            println!(
                "{}", terrane_scalar_support::scalar_text(&__terrane_raised_completion!(|
                | -> Result < _, crate ::TerraneForeignError > { { let value = match
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
                crate ::TerraneForeignError > { Ok(c.clone().into_value()) })) {
                Ok(result) => result ?, Err(payload) => return Err(crate
                ::__terrane_dependency_panic(payload, "terrane-query-witness",
                "terrane_query_witness::Cl::into_value")) }; Ok:: < _, crate
                ::TerraneForeignError >
                (terrane_int_support::Int::from(i128::from(value))) } } (),
                11 /* terrane-site: tests/integration/completion-native-post-read/case.trn:8:17-8:30 */))
            );
            c = __terrane_raised_completion!(
                terrane_static_trn_436c_new(), 12 /* terrane-site: tests/integration/completion-native-post-read/case.trn:9:13-9:21 */
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0 {
                    return TerraneCompletion::Error(__terrane_error_0);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    let __terrane_finally_0: TerraneCompletion<()> = (|| {
        println!("{}", terrane_scalar_support::scalar_text(&1));
        TerraneCompletion::Normal
    })();
    match __terrane_finally_0 {
        TerraneCompletion::Normal => {}
        replacement => __terrane_completion_0 = replacement,
    }
    match __terrane_completion_0 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ terrane_int_support::Int::from(match
        &c { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.value())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Cl::value")), 13 /* terrane-site: tests/integration/completion-native-post-read/case.trn:12:13-12:21 */) } as i128)
        })
    );
}
// Source: tests/integration/generic-method-native-explicit/case.trn
// Namespace: generic-method-native-explicit
#[derive(Clone)]
pub struct TerraneNsGenericMethodNativeExplicitBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D6578706C6963697400426F78<
    TerraneType54,
> {
    __terrane_phantom: std::marker::PhantomData<fn(TerraneType54)>,
    pub value: Option<TerraneType54>,
}
impl<
    TerraneType54,
> TerraneNsGenericMethodNativeExplicitBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D6578706C6963697400426F78<
    TerraneType54,
> {
    pub fn terrane_construct(value: TerraneType54) -> Self {
        let mut __terrane_constructed_value = Self {
            __terrane_phantom: std::marker::PhantomData,
            value: None,
        };
        __terrane_constructed_value.construct(value);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, value: TerraneType54) {
        {
            let __terrane_value: TerraneType54 = value;
            self.value = Some(__terrane_value);
        }
    }
    pub fn take(mut self) -> TerraneType54 {
        return self.value.take().expect("required field initialized");
    }
}
#[derive(Clone)]
pub struct TerraneNsGenericMethodNativeExplicitFactoryIdentity2F67656E657269632D6D6574686F642D6E61746976652D6578706C6963697400466163746F7279 {}
impl TerraneNsGenericMethodNativeExplicitFactoryIdentity2F67656E657269632D6D6574686F642D6E61746976652D6578706C6963697400466163746F7279 {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn both<TerraneType42>(
        &self,
        value: TerraneType42,
    ) -> TerraneNsGenericMethodNativeExplicitBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D6578706C6963697400426F78<
        TerraneType42,
    > {
        return TerraneNsGenericMethodNativeExplicitBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D6578706C6963697400426F78::<
            TerraneType42,
        >::terrane_construct(value);
    }
    pub fn direct<TerraneType42>(&self, value: TerraneType42) -> TerraneType42 {
        return value;
    }
    pub fn terrane_static_static_both<TerraneType42>(
        value: TerraneType42,
    ) -> TerraneNsGenericMethodNativeExplicitBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D6578706C6963697400426F78<
        TerraneType42,
    > {
        return TerraneNsGenericMethodNativeExplicitBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D6578706C6963697400426F78::<
            TerraneType42,
        >::terrane_construct(value);
    }
}
fn free_both_terrane_generic_method_native_explicit<TerraneType42>(
    value: TerraneType42,
) -> TerraneNsGenericMethodNativeExplicitBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D6578706C6963697400426F78<
    TerraneType42,
> {
    return TerraneNsGenericMethodNativeExplicitBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D6578706C6963697400426F78::<
        TerraneType42,
    >::terrane_construct(value);
}
fn unbox_terrane_generic_method_native_explicit<TerraneType54>(
    __trn_626f78: TerraneNsGenericMethodNativeExplicitBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D6578706C6963697400426F78<
        TerraneType54,
    >,
) -> TerraneType54 {
    return __trn_626f78.take();
}
fn test_scenario_terrane_generic_method_native_explicit() {
    let free: terrane_query_witness::Holder;
    let factory: TerraneNsGenericMethodNativeExplicitFactoryIdentity2F67656E657269632D6D6574686F642D6E61746976652D6578706C6963697400466163746F7279;
    let __trn_626f78: TerraneNsGenericMethodNativeExplicitBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D6578706C6963697400426F78<
        terrane_query_witness::Holder,
    >;
    let value: terrane_query_witness::Holder;
    free = unbox_terrane_generic_method_native_explicit(
        free_both_terrane_generic_method_native_explicit::<
            Holder,
        >(
            __terrane_raised(
                terrane_static_trn_486f6c646572_new(),

                    14 /* terrane-site: tests/integration/generic-method-native-explicit/case.trn:21:44-21:56 */,
            ),
        ),
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &free { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 15 /* terrane-site: tests/integration/generic-method-native-explicit/case.trn:22:13-22:28 */) } as
        u128) })
    );
    factory = TerraneNsGenericMethodNativeExplicitFactoryIdentity2F67656E657269632D6D6574686F642D6E61746976652D6578706C6963697400466163746F7279::terrane_construct();
    __trn_626f78 = {
        let __terrane_shared_argument_0 = __terrane_raised(
            terrane_static_trn_486f6c646572_new(),

                16 /* terrane-site: tests/integration/generic-method-native-explicit/case.trn:24:38-24:50 */,
        );
        factory.both::<Holder>(__terrane_shared_argument_0)
    };
    value = unbox_terrane_generic_method_native_explicit(__trn_626f78);
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &value { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 17 /* terrane-site: tests/integration/generic-method-native-explicit/case.trn:26:13-26:29 */) } as
        u128) })
    );
}
// Source: tests/integration/generic-method-native-inferred/case.trn
// Namespace: generic-method-native-inferred
#[derive(Clone)]
pub struct TerraneNsGenericMethodNativeInferredBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D696E66657272656400426F78<
    TerraneType54,
> {
    __terrane_phantom: std::marker::PhantomData<fn(TerraneType54)>,
    pub value: Option<TerraneType54>,
}
impl<
    TerraneType54,
> TerraneNsGenericMethodNativeInferredBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D696E66657272656400426F78<
    TerraneType54,
> {
    pub fn terrane_construct(value: TerraneType54) -> Self {
        let mut __terrane_constructed_value = Self {
            __terrane_phantom: std::marker::PhantomData,
            value: None,
        };
        __terrane_constructed_value.construct(value);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, value: TerraneType54) {
        {
            let __terrane_value: TerraneType54 = value;
            self.value = Some(__terrane_value);
        }
    }
    pub fn take(mut self) -> TerraneType54 {
        return self.value.take().expect("required field initialized");
    }
}
#[derive(Clone)]
pub struct TerraneNsGenericMethodNativeInferredFactoryIdentity2F67656E657269632D6D6574686F642D6E61746976652D696E66657272656400466163746F7279 {}
impl TerraneNsGenericMethodNativeInferredFactoryIdentity2F67656E657269632D6D6574686F642D6E61746976652D696E66657272656400466163746F7279 {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn both<TerraneType42>(
        &self,
        value: TerraneType42,
    ) -> TerraneNsGenericMethodNativeInferredBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D696E66657272656400426F78<
        TerraneType42,
    > {
        return TerraneNsGenericMethodNativeInferredBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D696E66657272656400426F78::<
            TerraneType42,
        >::terrane_construct(value);
    }
    pub fn direct<TerraneType42>(&self, value: TerraneType42) -> TerraneType42 {
        return value;
    }
    pub fn terrane_static_static_both<TerraneType42>(
        value: TerraneType42,
    ) -> TerraneNsGenericMethodNativeInferredBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D696E66657272656400426F78<
        TerraneType42,
    > {
        return TerraneNsGenericMethodNativeInferredBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D696E66657272656400426F78::<
            TerraneType42,
        >::terrane_construct(value);
    }
}
fn free_both_terrane_generic_method_native_inferred<TerraneType42>(
    value: TerraneType42,
) -> TerraneNsGenericMethodNativeInferredBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D696E66657272656400426F78<
    TerraneType42,
> {
    return TerraneNsGenericMethodNativeInferredBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D696E66657272656400426F78::<
        TerraneType42,
    >::terrane_construct(value);
}
fn unbox_terrane_generic_method_native_inferred<TerraneType54>(
    __trn_626f78: TerraneNsGenericMethodNativeInferredBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D696E66657272656400426F78<
        TerraneType54,
    >,
) -> TerraneType54 {
    return __trn_626f78.take();
}
fn test_scenario_terrane_generic_method_native_inferred() {
    let free_box: TerraneNsGenericMethodNativeInferredBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D696E66657272656400426F78<
        terrane_query_witness::Holder,
    >;
    let free: terrane_query_witness::Holder;
    let factory: TerraneNsGenericMethodNativeInferredFactoryIdentity2F67656E657269632D6D6574686F642D6E61746976652D696E66657272656400466163746F7279;
    let __trn_626f78: TerraneNsGenericMethodNativeInferredBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D696E66657272656400426F78<
        terrane_query_witness::Holder,
    >;
    let value: terrane_query_witness::Holder;
    free_box = free_both_terrane_generic_method_native_inferred(
        __terrane_raised(
            terrane_static_trn_486f6c646572_new(),

                18 /* terrane-site: tests/integration/generic-method-native-inferred/case.trn:21:28-21:40 */,
        ),
    );
    free = unbox_terrane_generic_method_native_inferred(free_box);
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &free { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 19 /* terrane-site: tests/integration/generic-method-native-inferred/case.trn:23:13-23:28 */) } as
        u128) })
    );
    factory = TerraneNsGenericMethodNativeInferredFactoryIdentity2F67656E657269632D6D6574686F642D6E61746976652D696E66657272656400466163746F7279::terrane_construct();
    __trn_626f78 = {
        let __terrane_shared_argument_0 = __terrane_raised(
            terrane_static_trn_486f6c646572_new(),

                20 /* terrane-site: tests/integration/generic-method-native-inferred/case.trn:25:26-25:38 */,
        );
        factory.both(__terrane_shared_argument_0)
    };
    value = unbox_terrane_generic_method_native_inferred(__trn_626f78);
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &value { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 21 /* terrane-site: tests/integration/generic-method-native-inferred/case.trn:27:13-27:29 */) } as
        u128) })
    );
}
// Source: tests/integration/generic-method-native-inline/case.trn
// Namespace: generic-method-native-inline
#[derive(Clone)]
pub struct TerraneNsGenericMethodNativeInlineBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D696E6C696E6500426F78<
    TerraneType54,
> {
    __terrane_phantom: std::marker::PhantomData<fn(TerraneType54)>,
    pub value: Option<TerraneType54>,
}
impl<
    TerraneType54,
> TerraneNsGenericMethodNativeInlineBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D696E6C696E6500426F78<
    TerraneType54,
> {
    pub fn terrane_construct(value: TerraneType54) -> Self {
        let mut __terrane_constructed_value = Self {
            __terrane_phantom: std::marker::PhantomData,
            value: None,
        };
        __terrane_constructed_value.construct(value);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, value: TerraneType54) {
        {
            let __terrane_value: TerraneType54 = value;
            self.value = Some(__terrane_value);
        }
    }
    pub fn take(mut self) -> TerraneType54 {
        return self.value.take().expect("required field initialized");
    }
}
#[derive(Clone)]
pub struct TerraneNsGenericMethodNativeInlineFactoryIdentity2F67656E657269632D6D6574686F642D6E61746976652D696E6C696E6500466163746F7279 {}
impl TerraneNsGenericMethodNativeInlineFactoryIdentity2F67656E657269632D6D6574686F642D6E61746976652D696E6C696E6500466163746F7279 {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn both<TerraneType42>(
        &self,
        value: TerraneType42,
    ) -> TerraneNsGenericMethodNativeInlineBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D696E6C696E6500426F78<
        TerraneType42,
    > {
        return TerraneNsGenericMethodNativeInlineBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D696E6C696E6500426F78::<
            TerraneType42,
        >::terrane_construct(value);
    }
    pub fn direct<TerraneType42>(&self, value: TerraneType42) -> TerraneType42 {
        return value;
    }
    pub fn terrane_static_static_both<TerraneType42>(
        value: TerraneType42,
    ) -> TerraneNsGenericMethodNativeInlineBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D696E6C696E6500426F78<
        TerraneType42,
    > {
        return TerraneNsGenericMethodNativeInlineBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D696E6C696E6500426F78::<
            TerraneType42,
        >::terrane_construct(value);
    }
}
fn free_both_terrane_generic_method_native_inline<TerraneType42>(
    value: TerraneType42,
) -> TerraneNsGenericMethodNativeInlineBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D696E6C696E6500426F78<
    TerraneType42,
> {
    return TerraneNsGenericMethodNativeInlineBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D696E6C696E6500426F78::<
        TerraneType42,
    >::terrane_construct(value);
}
fn unbox_terrane_generic_method_native_inline<TerraneType54>(
    __trn_626f78: TerraneNsGenericMethodNativeInlineBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D696E6C696E6500426F78<
        TerraneType54,
    >,
) -> TerraneType54 {
    return __trn_626f78.take();
}
fn test_scenario_terrane_generic_method_native_inline() {
    let free: terrane_query_witness::Holder;
    let factory: TerraneNsGenericMethodNativeInlineFactoryIdentity2F67656E657269632D6D6574686F642D6E61746976652D696E6C696E6500466163746F7279;
    let value: terrane_query_witness::Holder;
    free = unbox_terrane_generic_method_native_inline(
        free_both_terrane_generic_method_native_inline(
            __terrane_raised(
                terrane_static_trn_486f6c646572_new(),

                    22 /* terrane-site: tests/integration/generic-method-native-inline/case.trn:21:32-21:44 */,
            ),
        ),
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &free { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 23 /* terrane-site: tests/integration/generic-method-native-inline/case.trn:22:13-22:28 */) } as
        u128) })
    );
    factory = TerraneNsGenericMethodNativeInlineFactoryIdentity2F67656E657269632D6D6574686F642D6E61746976652D696E6C696E6500466163746F7279::terrane_construct();
    value = unbox_terrane_generic_method_native_inline({
        let __terrane_shared_argument_0 = __terrane_raised(
            terrane_static_trn_486f6c646572_new(),

                24 /* terrane-site: tests/integration/generic-method-native-inline/case.trn:24:36-24:48 */,
        );
        factory.both(__terrane_shared_argument_0)
    });
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &value { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 25 /* terrane-site: tests/integration/generic-method-native-inline/case.trn:25:13-25:29 */) } as
        u128) })
    );
}
// Source: tests/integration/generic-method-native-typed/case.trn
// Namespace: generic-method-native-typed
#[derive(Clone)]
pub struct TerraneNsGenericMethodNativeTypedBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D747970656400426F78<
    TerraneType54,
> {
    __terrane_phantom: std::marker::PhantomData<fn(TerraneType54)>,
    pub value: Option<TerraneType54>,
}
impl<
    TerraneType54,
> TerraneNsGenericMethodNativeTypedBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D747970656400426F78<
    TerraneType54,
> {
    pub fn terrane_construct(value: TerraneType54) -> Self {
        let mut __terrane_constructed_value = Self {
            __terrane_phantom: std::marker::PhantomData,
            value: None,
        };
        __terrane_constructed_value.construct(value);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, value: TerraneType54) {
        {
            let __terrane_value: TerraneType54 = value;
            self.value = Some(__terrane_value);
        }
    }
    pub fn take(mut self) -> TerraneType54 {
        return self.value.take().expect("required field initialized");
    }
}
#[derive(Clone)]
pub struct TerraneNsGenericMethodNativeTypedFactoryIdentity2F67656E657269632D6D6574686F642D6E61746976652D747970656400466163746F7279 {}
impl TerraneNsGenericMethodNativeTypedFactoryIdentity2F67656E657269632D6D6574686F642D6E61746976652D747970656400466163746F7279 {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn both<TerraneType42>(
        &self,
        value: TerraneType42,
    ) -> TerraneNsGenericMethodNativeTypedBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D747970656400426F78<
        TerraneType42,
    > {
        return TerraneNsGenericMethodNativeTypedBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D747970656400426F78::<
            TerraneType42,
        >::terrane_construct(value);
    }
    pub fn direct<TerraneType42>(&self, value: TerraneType42) -> TerraneType42 {
        return value;
    }
    pub fn terrane_static_static_both<TerraneType42>(
        value: TerraneType42,
    ) -> TerraneNsGenericMethodNativeTypedBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D747970656400426F78<
        TerraneType42,
    > {
        return TerraneNsGenericMethodNativeTypedBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D747970656400426F78::<
            TerraneType42,
        >::terrane_construct(value);
    }
}
fn free_both_terrane_generic_method_native_typed<TerraneType42>(
    value: TerraneType42,
) -> TerraneNsGenericMethodNativeTypedBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D747970656400426F78<
    TerraneType42,
> {
    return TerraneNsGenericMethodNativeTypedBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D747970656400426F78::<
        TerraneType42,
    >::terrane_construct(value);
}
fn unbox_terrane_generic_method_native_typed<TerraneType54>(
    __trn_626f78: TerraneNsGenericMethodNativeTypedBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D747970656400426F78<
        TerraneType54,
    >,
) -> TerraneType54 {
    return __trn_626f78.take();
}
fn test_scenario_terrane_generic_method_native_typed() {
    let free_box: TerraneNsGenericMethodNativeTypedBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D747970656400426F78<
        Holder,
    >;
    let free: terrane_query_witness::Holder;
    let factory: TerraneNsGenericMethodNativeTypedFactoryIdentity2F67656E657269632D6D6574686F642D6E61746976652D747970656400466163746F7279;
    let __trn_626f78: TerraneNsGenericMethodNativeTypedBoxIdentity2F67656E657269632D6D6574686F642D6E61746976652D747970656400426F78<
        Holder,
    >;
    let value: terrane_query_witness::Holder;
    free_box = free_both_terrane_generic_method_native_typed(
        __terrane_raised(
            terrane_static_trn_486f6c646572_new(),

                26 /* terrane-site: tests/integration/generic-method-native-typed/case.trn:21:42-21:54 */,
        ),
    );
    free = unbox_terrane_generic_method_native_typed(free_box);
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &free { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 27 /* terrane-site: tests/integration/generic-method-native-typed/case.trn:23:13-23:28 */) } as u128)
        })
    );
    factory = TerraneNsGenericMethodNativeTypedFactoryIdentity2F67656E657269632D6D6574686F642D6E61746976652D747970656400466163746F7279::terrane_construct();
    __trn_626f78 = {
        let __terrane_shared_argument_0 = __terrane_raised(
            terrane_static_trn_486f6c646572_new(),

                28 /* terrane-site: tests/integration/generic-method-native-typed/case.trn:25:40-25:52 */,
        );
        factory.both(__terrane_shared_argument_0)
    };
    value = unbox_terrane_generic_method_native_typed(__trn_626f78);
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &value { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 29 /* terrane-site: tests/integration/generic-method-native-typed/case.trn:27:13-27:29 */) } as u128)
        })
    );
}
// Source: tests/integration/native-alias-branch-rebind/case.trn
// Namespace: native-alias-branch-rebind
fn exercise_terrane_native_alias_branch_rebind(flag: bool) {
    let h: Holder;
    let mut k: Holder;
    let a: terrane_query_witness::CopyView<'_>;
    let b: terrane_query_witness::CopyView<'_>;
    let next: terrane_query_witness::CopyView<'_>;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            30 /* terrane-site: tests/integration/native-alias-branch-rebind/case.trn:4:9-4:21 */,
    );
    k = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            31 /* terrane-site: tests/integration/native-alias-branch-rebind/case.trn:5:9-5:21 */,
    );
    a = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).copy_view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::copy_view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            32 /* terrane-site: tests/integration/native-alias-branch-rebind/case.trn:6:9-6:21 */,
    );
    b = a;
    if flag {
        next = __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > { Ok((&k).copy_view()) }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-query-witness",
                                    "terrane_query_witness::Holder::copy_view",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),

                33 /* terrane-site: tests/integration/native-alias-branch-rebind/case.trn:9:16-9:28 */,
        );
        let a = next;
        let _ = &a;
    }
    {
        match &mut k {
            __terrane_receiver => {
                __terrane_raised(
                    std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| __terrane_receiver.bump()),
                        )
                        .map_err(|payload| crate::__terrane_dependency_panic(
                            payload,
                            "terrane-query-witness",
                            "terrane_query_witness::Holder::bump",
                        )),

                        34 /* terrane-site: tests/integration/native-alias-branch-rebind/case.trn:11:5-11:12 */,
                )
            }
        }
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(b.size()) })) { Ok(result) => result ?, Err(payload)
        => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: < _,
        crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
        u128)) } } (), 35 /* terrane-site: tests/integration/native-alias-branch-rebind/case.trn:12:13-12:20 */))
    );
}
fn test_scenario_terrane_native_alias_branch_rebind() {
    exercise_terrane_native_alias_branch_rebind(true);
    exercise_terrane_native_alias_branch_rebind(false);
}
// Source: tests/integration/native-alias-helper-rebind/case.trn
// Namespace: native-alias-helper-rebind
fn test_scenario_terrane_native_alias_helper_rebind() {
    let h: Holder;
    let mut k: Holder;
    let a: terrane_query_witness::CopyView<'_>;
    let b: terrane_query_witness::CopyView<'_>;
    let next: terrane_query_witness::CopyView<'_>;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            36 /* terrane-site: tests/integration/native-alias-helper-rebind/case.trn:4:9-4:21 */,
    );
    k = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            37 /* terrane-site: tests/integration/native-alias-helper-rebind/case.trn:5:9-5:21 */,
    );
    a = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).copy_view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::copy_view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            38 /* terrane-site: tests/integration/native-alias-helper-rebind/case.trn:6:9-6:21 */,
    );
    b = {
        let __terrane_conversion_input_0 = a;
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok(
                                terrane_query_witness::copy_identity(
                                    __terrane_conversion_input_0,
                                ),
                            )
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-query-witness",
                                    "terrane_query_witness::copy_identity",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),

                39 /* terrane-site: tests/integration/native-alias-helper-rebind/case.trn:7:9-7:25 */,
        )
    };
    next = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&k).copy_view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::copy_view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            40 /* terrane-site: tests/integration/native-alias-helper-rebind/case.trn:8:12-8:24 */,
    );
    let a = next;
    let _ = &a;
    {
        match &mut k {
            __terrane_receiver => {
                __terrane_raised(
                    std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| __terrane_receiver.bump()),
                        )
                        .map_err(|payload| crate::__terrane_dependency_panic(
                            payload,
                            "terrane-query-witness",
                            "terrane_query_witness::Holder::bump",
                        )),

                        41 /* terrane-site: tests/integration/native-alias-helper-rebind/case.trn:10:5-10:12 */,
                )
            }
        }
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(b.size()) })) { Ok(result) => result ?, Err(payload)
        => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: < _,
        crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
        u128)) } } (), 42 /* terrane-site: tests/integration/native-alias-helper-rebind/case.trn:11:13-11:20 */))
    );
}
// Source: tests/integration/native-alias-local-rebind/case.trn
// Namespace: native-alias-local-rebind
fn test_scenario_terrane_native_alias_local_rebind() {
    let h: Holder;
    let mut k: Holder;
    let a: terrane_query_witness::CopyView<'_>;
    let b: terrane_query_witness::CopyView<'_>;
    let next: terrane_query_witness::CopyView<'_>;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            43 /* terrane-site: tests/integration/native-alias-local-rebind/case.trn:4:9-4:21 */,
    );
    k = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            44 /* terrane-site: tests/integration/native-alias-local-rebind/case.trn:5:9-5:21 */,
    );
    a = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).copy_view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::copy_view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            45 /* terrane-site: tests/integration/native-alias-local-rebind/case.trn:6:9-6:21 */,
    );
    b = a;
    next = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&k).copy_view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::copy_view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            46 /* terrane-site: tests/integration/native-alias-local-rebind/case.trn:8:12-8:24 */,
    );
    let a = next;
    let _ = &a;
    {
        match &mut k {
            __terrane_receiver => {
                __terrane_raised(
                    std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| __terrane_receiver.bump()),
                        )
                        .map_err(|payload| crate::__terrane_dependency_panic(
                            payload,
                            "terrane-query-witness",
                            "terrane_query_witness::Holder::bump",
                        )),

                        47 /* terrane-site: tests/integration/native-alias-local-rebind/case.trn:10:5-10:12 */,
                )
            }
        }
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(b.size()) })) { Ok(result) => result ?, Err(payload)
        => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: < _,
        crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
        u128)) } } (), 48 /* terrane-site: tests/integration/native-alias-local-rebind/case.trn:11:13-11:20 */))
    );
}
// Source: tests/integration/native-alias-opposite-branch-helper/case.trn
// Namespace: native-alias-opposite-branch-helper
fn exercise_terrane_native_alias_opposite_branch_helper(flag: bool) {
    let h: Holder;
    let mut k: Holder;
    let a: terrane_query_witness::CopyView<'_>;
    let mut b: terrane_query_witness::CopyView<'_>;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            49 /* terrane-site: tests/integration/native-alias-opposite-branch-helper/case.trn:5:9-5:21 */,
    );
    k = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            50 /* terrane-site: tests/integration/native-alias-opposite-branch-helper/case.trn:6:9-6:21 */,
    );
    a = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).copy_view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::copy_view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            51 /* terrane-site: tests/integration/native-alias-opposite-branch-helper/case.trn:7:9-7:21 */,
    );
    b = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).copy_view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::copy_view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            52 /* terrane-site: tests/integration/native-alias-opposite-branch-helper/case.trn:8:9-8:21 */,
    );
    if flag {
        let a = __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > { Ok((&k).copy_view()) }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-query-witness",
                                    "terrane_query_witness::Holder::copy_view",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),

                53 /* terrane-site: tests/integration/native-alias-opposite-branch-helper/case.trn:10:13-10:25 */,
        );
        let _ = &a;
    } else {
        b = {
            let __terrane_conversion_input_0 = a;
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > {
                                Ok(
                                    terrane_query_witness::copy_identity(
                                        __terrane_conversion_input_0,
                                    ),
                                )
                            }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-query-witness",
                                        "terrane_query_witness::copy_identity",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),

                    54 /* terrane-site: tests/integration/native-alias-opposite-branch-helper/case.trn:12:13-12:26 */,
            )
        };
    }
    {
        match &mut k {
            __terrane_receiver => {
                __terrane_raised(
                    std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| __terrane_receiver.bump()),
                        )
                        .map_err(|payload| crate::__terrane_dependency_panic(
                            payload,
                            "terrane-query-witness",
                            "terrane_query_witness::Holder::bump",
                        )),

                        55 /* terrane-site: tests/integration/native-alias-opposite-branch-helper/case.trn:13:5-13:12 */,
                )
            }
        }
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(b.size()) })) { Ok(result) => result ?, Err(payload)
        => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: < _,
        crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
        u128)) } } (), 56 /* terrane-site: tests/integration/native-alias-opposite-branch-helper/case.trn:14:13-14:20 */))
    );
}
fn test_scenario_terrane_native_alias_opposite_branch_helper() {
    exercise_terrane_native_alias_opposite_branch_helper(true);
    exercise_terrane_native_alias_opposite_branch_helper(false);
}
// Source: tests/integration/native-alias-opposite-branch-ordinary/case.trn
// Namespace: native-alias-opposite-branch-ordinary
fn exercise_terrane_native_alias_opposite_branch_ordinary(flag: bool) {
    let h: Holder;
    let mut k: Holder;
    let a: terrane_query_witness::CopyView<'_>;
    let mut b: terrane_query_witness::CopyView<'_>;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            57 /* terrane-site: tests/integration/native-alias-opposite-branch-ordinary/case.trn:4:9-4:21 */,
    );
    k = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            58 /* terrane-site: tests/integration/native-alias-opposite-branch-ordinary/case.trn:5:9-5:21 */,
    );
    a = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).copy_view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::copy_view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            59 /* terrane-site: tests/integration/native-alias-opposite-branch-ordinary/case.trn:6:9-6:21 */,
    );
    b = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).copy_view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::copy_view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            60 /* terrane-site: tests/integration/native-alias-opposite-branch-ordinary/case.trn:7:9-7:21 */,
    );
    if flag {
        let a = __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > { Ok((&k).copy_view()) }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-query-witness",
                                    "terrane_query_witness::Holder::copy_view",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),

                61 /* terrane-site: tests/integration/native-alias-opposite-branch-ordinary/case.trn:9:13-9:25 */,
        );
        let _ = &a;
    } else {
        b = a;
    }
    {
        match &mut k {
            __terrane_receiver => {
                __terrane_raised(
                    std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| __terrane_receiver.bump()),
                        )
                        .map_err(|payload| crate::__terrane_dependency_panic(
                            payload,
                            "terrane-query-witness",
                            "terrane_query_witness::Holder::bump",
                        )),

                        62 /* terrane-site: tests/integration/native-alias-opposite-branch-ordinary/case.trn:12:5-12:12 */,
                )
            }
        }
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(b.size()) })) { Ok(result) => result ?, Err(payload)
        => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: < _,
        crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
        u128)) } } (), 63 /* terrane-site: tests/integration/native-alias-opposite-branch-ordinary/case.trn:13:13-13:20 */))
    );
}
fn test_scenario_terrane_native_alias_opposite_branch_ordinary() {
    exercise_terrane_native_alias_opposite_branch_ordinary(true);
    exercise_terrane_native_alias_opposite_branch_ordinary(false);
}
// Source: tests/integration/native-alias-transitive-rebind/case.trn
// Namespace: native-alias-transitive-rebind
fn test_scenario_terrane_native_alias_transitive_rebind() {
    let h: Holder;
    let mut k: Holder;
    let a: terrane_query_witness::CopyView<'_>;
    let b: terrane_query_witness::CopyView<'_>;
    let c: terrane_query_witness::CopyView<'_>;
    let x: terrane_query_witness::CopyView<'_>;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            64 /* terrane-site: tests/integration/native-alias-transitive-rebind/case.trn:4:9-4:21 */,
    );
    k = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            65 /* terrane-site: tests/integration/native-alias-transitive-rebind/case.trn:5:9-5:21 */,
    );
    a = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).copy_view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::copy_view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            66 /* terrane-site: tests/integration/native-alias-transitive-rebind/case.trn:6:9-6:21 */,
    );
    b = a;
    c = b;
    x = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&k).copy_view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::copy_view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            67 /* terrane-site: tests/integration/native-alias-transitive-rebind/case.trn:9:9-9:21 */,
    );
    let a = x;
    let _ = &a;
    {
        match &mut k {
            __terrane_receiver => {
                __terrane_raised(
                    std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| __terrane_receiver.bump()),
                        )
                        .map_err(|payload| crate::__terrane_dependency_panic(
                            payload,
                            "terrane-query-witness",
                            "terrane_query_witness::Holder::bump",
                        )),

                        68 /* terrane-site: tests/integration/native-alias-transitive-rebind/case.trn:11:5-11:12 */,
                )
            }
        }
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(c.size()) })) { Ok(result) => result ?, Err(payload)
        => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: < _,
        crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
        u128)) } } (), 69 /* terrane-site: tests/integration/native-alias-transitive-rebind/case.trn:12:13-12:20 */))
    );
}
// Source: tests/integration/native-borrowed-byte-ranges/case.trn
// Namespace: native-borrowed-byte-ranges
fn nonzero_octet(octet: u8) -> bool {
    return octet != 0;
}
fn keep_octet(octet: u8) -> bool {
    return octet != 33;
}
fn native_ranges(source: &Octets) -> String {
    return {
        terrane_string_support::append_utf8_ranges(
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > { Ok((&*source).bytes()) }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-query-witness",
                                        "terrane_query_witness::Octets::bytes",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),

                    70 /* terrane-site: tests/integration/native-borrowed-byte-ranges/case.trn:12:13-12:26 */,
            ),
            String::from(""),
            0,
            "|",
            nonzero_octet,
        )
    };
}
fn source_ranges(
    source: &Vec<u8>,
    accepts: std::sync::Arc<dyn Fn(u8) -> bool + Send + Sync>,
) -> String {
    let prefix: String;
    prefix = String::from("prefix");
    return {
        terrane_string_support::append_utf8_ranges(
            &*source,
            prefix,
            44,
            "::",
            {
                let predicate = accepts.clone();
                move |byte| predicate(byte)
            },
        )
    };
}
fn shared_ranges() -> String {
    let original: std::sync::Arc<TerraneSharedCell<Vec<u8>>>;
    let data: std::sync::Arc<TerraneSharedCell<Vec<u8>>>;
    let accepts: std::sync::Arc<dyn Fn(u8) -> bool + Send + Sync>;
    original = std::sync::Arc::new(
        TerraneSharedCell::new(Vec::<u8>::from([97, 44, 98])),
    );
    data = original.clone();
    accepts = {
        let data = data.clone();
        std::sync::Arc::new(move |octet: u8| -> bool {
            return terrane_int_support::Int::from(
                {
                    let __terrane_value = data
                        .lock()
                        .expect("shared reference lock poisoned")
                        .clone();
                    __terrane_value
                }
                    .len() as i128,
            ) == terrane_int_support::Int::from(3_i128) && octet != 0;
        })
    };
    return {
        terrane_string_support::append_utf8_ranges(
            &{
                let __terrane_owner_0 = &data;
                let __terrane_snapshot_1 = (*&*__terrane_owner_0
                    .lock()
                    .expect("shared reference lock poisoned"))
                    .clone();
                __terrane_snapshot_1
            },
            String::from(""),
            44,
            "|",
            {
                let predicate = accepts.clone();
                move |byte| predicate(byte)
            },
        )
    };
}
fn test_scenario_terrane_native_borrowed_byte_ranges() {
    let source: Octets;
    let data: Vec<u8>;
    source = __terrane_raised(
        terrane_static_trn_4f6374657473_new(),

            71 /* terrane-site: tests/integration/native-borrowed-byte-ranges/case.trn:26:14-26:26 */,
    );
    println!("{}", terrane_scalar_support::scalar_text(&native_ranges(&source)));
    data = Vec::<
        u8,
    >::from([
        99, 97, 102, 195, 169, 44, 44, 100, 105, 115, 33, 99, 97, 114, 100, 44, 255, 44,
        101, 110, 100,
    ]);
    println!(
        "{}", terrane_scalar_support::scalar_text(&source_ranges(&data,
        std::sync::Arc::new(keep_octet)))
    );
    println!("{}", terrane_scalar_support::scalar_text(&shared_ranges()));
}
// Source: tests/integration/native-borrowed-bytes/case.trn
// Namespace: native-borrowed-bytes
fn test_scenario_terrane_native_borrowed_bytes() -> Result<(), TerraneError> {
    let source: std::sync::Arc<TerraneSharedCell<Octets>>;
    let all: Vec<u8>;
    let selected: Option<Vec<u8>>;
    let absent: Option<Vec<u8>>;
    source = std::sync::Arc::new(
        TerraneSharedCell::new(
            __terrane_raised_err(
                terrane_static_trn_4f6374657473_new(),

                    72 /* terrane-site: tests/integration/native-borrowed-bytes/case.trn:6:26-6:38 */,
            )?,
        ),
    );
    all = {
        let __terrane_owner_1 = &source;
        let __terrane_native_guard_2 = __terrane_owner_1
            .lock()
            .expect("shared reference lock poisoned");
        let __terrane_call_result = __terrane_raised_err(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > { Ok(__terrane_native_guard_2.bytes()) }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-query-witness",
                                    "terrane_query_witness::Octets::bytes",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value.to_owned())
                }
            }(),

                73 /* terrane-site: tests/integration/native-borrowed-bytes/case.trn:7:17-7:30 */,
        )?;
        __terrane_call_result
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&(all == Vec:: < u8 > ::from([241, 0,
        97])))
    );
    selected = {
        let __terrane_owner_4 = &source;
        let __terrane_native_guard_5 = __terrane_owner_4
            .lock()
            .expect("shared reference lock poisoned");
        let __terrane_conversion_input_0 = terrane_int_support::Int::from(1_i128);
        let __terrane_checked_native_input_0 = __terrane_raised_err(
            || -> Result<_, crate::TerraneForeignError> {
                Ok(
                    terrane_int_support::coerce::<usize>(&__terrane_conversion_input_0)
                        .map_err(|error| crate::TerraneForeignError(
                            crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
                        ))?,
                )
            }(),

                74 /* terrane-site: tests/integration/native-borrowed-bytes/case.trn:9:42-9:43 */,
        )?;
        let __terrane_shared_argument_0 = __terrane_checked_native_input_0;
        let __terrane_call_result = __terrane_raised_err(
            || -> Result<_, crate::TerraneForeignError> {
                match match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(__terrane_native_guard_5.select(__terrane_shared_argument_0))
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Octets::select",
                            ),
                        );
                    }
                } {
                    Ok(value) => Ok(value.map(|value| value.to_owned())),
                    Err(error) => {
                        Err(
                            crate::TerraneForeignError(
                                crate::TerraneError::custom_raised(
                                    crate::TERRANE_DEPENDENCY_ERROR,
                                    format!(
                                        "Rust dependency `{}` member `{}` failed: {error}",
                                        "terrane-query-witness",
                                        "terrane_query_witness::Octets::select"
                                    ),
                                    crate::TERRANE_NO_SITE,
                                ),
                            ),
                        )
                    }
                }
            }(),

                75 /* terrane-site: tests/integration/native-borrowed-bytes/case.trn:9:27-9:43 */,
        )?;
        __terrane_call_result
    };
    if (&selected).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&(match &selected { Some(value) =>
            value, _ => unreachable!("flow-proven storage refinement") } .len() as i128))
        );
    }
    absent = {
        let __terrane_owner_7 = &source;
        let __terrane_native_guard_8 = __terrane_owner_7
            .lock()
            .expect("shared reference lock poisoned");
        let __terrane_conversion_input_0 = terrane_int_support::Int::from(3_i128);
        let __terrane_checked_native_input_0 = __terrane_raised_err(
            || -> Result<_, crate::TerraneForeignError> {
                Ok(
                    terrane_int_support::coerce::<usize>(&__terrane_conversion_input_0)
                        .map_err(|error| crate::TerraneForeignError(
                            crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
                        ))?,
                )
            }(),

                76 /* terrane-site: tests/integration/native-borrowed-bytes/case.trn:12:40-12:41 */,
        )?;
        let __terrane_shared_argument_0 = __terrane_checked_native_input_0;
        let __terrane_call_result = __terrane_raised_err(
            || -> Result<_, crate::TerraneForeignError> {
                match match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(__terrane_native_guard_8.select(__terrane_shared_argument_0))
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Octets::select",
                            ),
                        );
                    }
                } {
                    Ok(value) => Ok(value.map(|value| value.to_owned())),
                    Err(error) => {
                        Err(
                            crate::TerraneForeignError(
                                crate::TerraneError::custom_raised(
                                    crate::TERRANE_DEPENDENCY_ERROR,
                                    format!(
                                        "Rust dependency `{}` member `{}` failed: {error}",
                                        "terrane-query-witness",
                                        "terrane_query_witness::Octets::select"
                                    ),
                                    crate::TERRANE_NO_SITE,
                                ),
                            ),
                        )
                    }
                }
            }(),

                77 /* terrane-site: tests/integration/native-borrowed-bytes/case.trn:12:25-12:41 */,
        )?;
        __terrane_call_result
    };
    println!("{}", terrane_scalar_support::scalar_text(&(&absent).is_none()));
    let __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            {
                let __terrane_owner_10 = &source;
                let __terrane_native_guard_11 = __terrane_owner_10
                    .lock()
                    .expect("shared reference lock poisoned");
                let __terrane_conversion_input_0 = terrane_int_support::Int::from(
                    4_i128,
                );
                let __terrane_checked_native_input_0 = __terrane_raised_completion!(
                    | | -> Result < _, crate ::TerraneForeignError > {
                    Ok(terrane_int_support::coerce:: < usize >
                    (&__terrane_conversion_input_0).map_err(| error | crate
                    ::TerraneForeignError(crate ::TerraneRaised::raised(error, crate
                    ::TERRANE_NO_SITE))) ?) } (), 78 /* terrane-site: tests/integration/native-borrowed-bytes/case.trn:15:24-15:25 */
                );
                let __terrane_shared_argument_0 = __terrane_checked_native_input_0;
                let __terrane_call_result = __terrane_raised_completion!(
                    | | -> Result < _, crate ::TerraneForeignError > { match match
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result <
                    _, crate ::TerraneForeignError > { Ok(__terrane_native_guard_11
                    .select(__terrane_shared_argument_0)) })) { Ok(result) => result ?,
                    Err(payload) => return Err(crate
                    ::__terrane_dependency_panic(payload, "terrane-query-witness",
                    "terrane_query_witness::Octets::select")) } { Ok(value) => Ok(value
                    .map(| value | value.to_owned())), Err(error) => Err(crate
                    ::TerraneForeignError(crate ::TerraneError::custom_raised(crate
                    ::TERRANE_DEPENDENCY_ERROR,
                    format!("Rust dependency `{}` member `{}` failed: {error}",
                    "terrane-query-witness", "terrane_query_witness::Octets::select"),
                    crate ::TERRANE_NO_SITE))) } } (), 79 /* terrane-site: tests/integration/native-borrowed-bytes/case.trn:15:9-15:25 */
                );
                __terrane_call_result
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
                        == TerraneErrorKind::Custom(DescriptorId(0))
                {
                    __terrane_handled_0 = true;
                    println!("{}", String::from("native error"));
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
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    Ok(())
}
// Source: tests/integration/native-borrowed-iterator/case.trn
// Namespace: native-borrowed-iterator
fn nonempty(value: &MetadataText) -> Option<String> {
    let text: String;
    text = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&*value).searched_contents()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::MetadataText::searched_contents",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value.to_owned())
            }
        }(),

            80 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:5:12-5:36 */,
    );
    if text.as_str() == "" {
        return None;
    }
    return Some(text);
}
fn first_text(records: std::sync::Arc<TerraneSharedCell<Records>>) -> Option<String> {
    return {
        let __terrane_owner_6 = &records;
        let __terrane_native_guard_7 = __terrane_owner_6
            .lock()
            .expect("shared reference lock poisoned");
        let __terrane_native_view_316 = __terrane_raised(
            std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(__terrane_native_guard_7.values()) }),
                )
                .unwrap_or_else(|payload| Err(
                    crate::__terrane_dependency_panic(
                        payload,
                        "terrane-query-witness",
                        "terrane_query_witness::Records::values",
                    ),
                )),

                81 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:11:14-11:29 */,
        );
        let mut __terrane_native_view_315 = __terrane_raised(
            std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(__terrane_native_view_316.iter()) }),
                )
                .unwrap_or_else(|payload| Err(
                    crate::__terrane_dependency_panic(
                        payload,
                        "terrane-query-witness",
                        "terrane_query_witness::RecordValues::iter",
                    ),
                )),

                82 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:11:13-11:36 */,
        );
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok(
                                std::iter::Iterator::find_map(
                                    &mut __terrane_native_view_315,
                                    {
                                        move |borrowed_argument_0| { nonempty(borrowed_argument_0) }
                                    },
                                ),
                            )
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "std",
                                    "std::iter::Iterator::find_map",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),

                83 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:11:12-11:56 */,
        )
    };
}
fn first_text_borrowed(records: &Records) -> Option<String> {
    return {
        let __terrane_native_view_435 = __terrane_raised(
            std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&*records).values()) }),
                )
                .unwrap_or_else(|payload| Err(
                    crate::__terrane_dependency_panic(
                        payload,
                        "terrane-query-witness",
                        "terrane_query_witness::Records::values",
                    ),
                )),

                84 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:14:14-14:29 */,
        );
        let __terrane_receiver_value_10 = &__terrane_native_view_435;
        let __terrane_native_input_0 = &__terrane_receiver_value_10;
        let mut __terrane_native_view_434 = __terrane_raised(
            std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(__terrane_native_input_0.iter()) }),
                )
                .unwrap_or_else(|payload| Err(
                    crate::__terrane_dependency_panic(
                        payload,
                        "terrane-query-witness",
                        "terrane_query_witness::RecordValues::iter",
                    ),
                )),

                85 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:14:13-14:36 */,
        );
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok(
                                std::iter::Iterator::find_map(
                                    &mut __terrane_native_view_434,
                                    {
                                        move |borrowed_argument_0| { nonempty(borrowed_argument_0) }
                                    },
                                ),
                            )
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "std",
                                    "std::iter::Iterator::find_map",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),

                86 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:14:12-14:56 */,
        )
    };
}
fn first_text_owned() -> Option<String> {
    let records: Records;
    records = {
        let __terrane_conversion_input_0 = true;
        __terrane_raised(
            terrane_static_trn_5265636f726473_new(__terrane_conversion_input_0),

                87 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:17:15-17:33 */,
        )
    };
    return {
        let __terrane_native_view_564 = __terrane_raised(
            std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&records).values()) }),
                )
                .unwrap_or_else(|payload| Err(
                    crate::__terrane_dependency_panic(
                        payload,
                        "terrane-query-witness",
                        "terrane_query_witness::Records::values",
                    ),
                )),

                88 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:18:14-18:29 */,
        );
        let __terrane_receiver_value_12 = &__terrane_native_view_564;
        let __terrane_native_input_0 = &__terrane_receiver_value_12;
        let mut __terrane_native_view_563 = __terrane_raised(
            std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(__terrane_native_input_0.iter()) }),
                )
                .unwrap_or_else(|payload| Err(
                    crate::__terrane_dependency_panic(
                        payload,
                        "terrane-query-witness",
                        "terrane_query_witness::RecordValues::iter",
                    ),
                )),

                89 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:18:13-18:36 */,
        );
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok(
                                std::iter::Iterator::find_map(
                                    &mut __terrane_native_view_563,
                                    {
                                        move |borrowed_argument_0| { nonempty(borrowed_argument_0) }
                                    },
                                ),
                            )
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "std",
                                    "std::iter::Iterator::find_map",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),

                90 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:18:12-18:56 */,
        )
    };
}
fn collected_text(records: &Records) -> terrane_collection_support::List<String> {
    return {
        let __terrane_native_view_681 = __terrane_raised(
            std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&*records).values()) }),
                )
                .unwrap_or_else(|payload| Err(
                    crate::__terrane_dependency_panic(
                        payload,
                        "terrane-query-witness",
                        "terrane_query_witness::Records::values",
                    ),
                )),

                91 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:21:14-21:29 */,
        );
        let __terrane_receiver_value_14 = &__terrane_native_view_681;
        let __terrane_native_input_0 = &__terrane_receiver_value_14;
        let mut __terrane_native_view_680 = __terrane_raised(
            std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(__terrane_native_input_0.iter()) }),
                )
                .unwrap_or_else(|payload| Err(
                    crate::__terrane_dependency_panic(
                        payload,
                        "terrane-query-witness",
                        "terrane_query_witness::RecordValues::iter",
                    ),
                )),

                92 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:21:13-21:36 */,
        );
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok(
                                terrane_collection_support::filter_map_collect_borrowed(
                                    &mut __terrane_native_view_680,
                                    {
                                        move |borrowed_argument_0| {
                                            nonempty_entry(borrowed_argument_0)
                                        }
                                    },
                                ),
                            )
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane_collection_support",
                                    "terrane_collection_support::filter_map_collect_borrowed",
                                ),
                            );
                        }
                    };
                    Ok::<
                        _,
                        crate::TerraneForeignError,
                    >(terrane_collection_support::List::new(value))
                }
            }(),

                93 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:21:12-21:72 */,
        )
    };
}
fn mapped_text() -> terrane_collection_support::List<String> {
    let records: Records;
    records = {
        let __terrane_conversion_input_0 = true;
        __terrane_raised(
            terrane_static_trn_5265636f726473_new(__terrane_conversion_input_0),

                94 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:24:15-24:33 */,
        )
    };
    return {
        let __terrane_native_view_824 = __terrane_raised(
            std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&records).values()) }),
                )
                .unwrap_or_else(|payload| Err(
                    crate::__terrane_dependency_panic(
                        payload,
                        "terrane-query-witness",
                        "terrane_query_witness::Records::values",
                    ),
                )),

                95 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:25:14-25:29 */,
        );
        let __terrane_receiver_value_16 = &__terrane_native_view_824;
        let __terrane_native_input_0 = &__terrane_receiver_value_16;
        let mut __terrane_native_view_823 = __terrane_raised(
            std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(__terrane_native_input_0.iter()) }),
                )
                .unwrap_or_else(|payload| Err(
                    crate::__terrane_dependency_panic(
                        payload,
                        "terrane-query-witness",
                        "terrane_query_witness::RecordValues::iter",
                    ),
                )),

                96 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:25:13-25:36 */,
        );
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok(
                                terrane_collection_support::map_collect_borrowed(
                                    &mut __terrane_native_view_823,
                                    {
                                        move |borrowed_argument_0| {
                                            entry_text(borrowed_argument_0)
                                        }
                                    },
                                ),
                            )
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane_collection_support",
                                    "terrane_collection_support::map_collect_borrowed",
                                ),
                            );
                        }
                    };
                    Ok::<
                        _,
                        crate::TerraneForeignError,
                    >(terrane_collection_support::List::new(value))
                }
            }(),

                97 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:25:12-25:61 */,
        )
    };
}
fn entry_text(entry: &MetadataText) -> String {
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&*entry).contents()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::MetadataText::contents",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value.to_owned())
            }
        }(),

            98 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:28:12-28:27 */,
    );
}
fn nonempty_entry(entry: &MetadataText) -> Option<String> {
    let text: String;
    text = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&*entry).contents()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::MetadataText::contents",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value.to_owned())
            }
        }(),

            99 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:31:12-31:27 */,
    );
    if text.as_str() == "" {
        return None;
    }
    return Some(text);
}
fn add_pair(total: u64, first: &MetadataText, second: &MetadataText) -> u64 {
    let first_length: u64;
    let second_length: u64;
    let base: u64;
    let partial: u64;
    first_length = __terrane_raised(
        terrane_int_support::coerce::<
            u64,
        >(
            &(__terrane_raised(
                    || -> Result<_, crate::TerraneForeignError> {
                        {
                            let value = match std::panic::catch_unwind(
                                std::panic::AssertUnwindSafe(|| -> Result<
                                    _,
                                    crate::TerraneForeignError,
                                > { Ok((&*first).contents()) }),
                            ) {
                                Ok(result) => result?,
                                Err(payload) => {
                                    return Err(
                                        crate::__terrane_dependency_panic(
                                            payload,
                                            "terrane-query-witness",
                                            "terrane_query_witness::MetadataText::contents",
                                        ),
                                    );
                                }
                            };
                            Ok::<_, crate::TerraneForeignError>(value)
                        }
                    }(),

                        100 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:37:28-37:43 */,
                )
                .len() as i128),
        ),

            101 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:37:27-37:57 */,
    );
    second_length = __terrane_raised(
        terrane_int_support::coerce::<
            u64,
        >(
            &(__terrane_raised(
                    || -> Result<_, crate::TerraneForeignError> {
                        {
                            let value = match std::panic::catch_unwind(
                                std::panic::AssertUnwindSafe(|| -> Result<
                                    _,
                                    crate::TerraneForeignError,
                                > { Ok((&*second).contents()) }),
                            ) {
                                Ok(result) => result?,
                                Err(payload) => {
                                    return Err(
                                        crate::__terrane_dependency_panic(
                                            payload,
                                            "terrane-query-witness",
                                            "terrane_query_witness::MetadataText::contents",
                                        ),
                                    );
                                }
                            };
                            Ok::<_, crate::TerraneForeignError>(value)
                        }
                    }(),

                        102 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:38:29-38:45 */,
                )
                .len() as i128),
        ),

            103 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:38:28-38:59 */,
    );
    base = terrane_int_support::fixed_multiplication_saturate(total, 10);
    partial = terrane_int_support::fixed_addition_saturate(base, first_length);
    return terrane_int_support::fixed_addition_saturate(partial, second_length);
}
fn pair_score(records: std::sync::Arc<TerraneSharedCell<Records>>) -> u64 {
    let seed: u64;
    seed = 0;
    return {
        let __terrane_owner_20 = &records;
        let __terrane_native_guard_21 = __terrane_owner_20
            .lock()
            .expect("shared reference lock poisoned");
        let mut __terrane_native_view_1523 = __terrane_raised(
            std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(__terrane_native_guard_21.pairs()) }),
                )
                .unwrap_or_else(|payload| Err(
                    crate::__terrane_dependency_panic(
                        payload,
                        "terrane-query-witness",
                        "terrane_query_witness::Records::pairs",
                    ),
                )),

                104 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:45:13-45:27 */,
        );
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok(
                                terrane_collection_support::fold_borrowed_pair(
                                    &mut __terrane_native_view_1523,
                                    seed,
                                    {
                                        move |
                                            borrowed_argument_0,
                                            borrowed_argument_1,
                                            borrowed_argument_2|
                                        {
                                            add_pair(
                                                borrowed_argument_0,
                                                borrowed_argument_1,
                                                borrowed_argument_2,
                                            )
                                        }
                                    },
                                ),
                            )
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane_collection_support",
                                    "terrane_collection_support::fold_borrowed_pair",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),

                105 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:45:12-45:49 */,
        )
    };
}
fn fold_value(total: u64, value: &MetadataText) -> u64 {
    let length: u64;
    length = __terrane_raised(
        terrane_int_support::coerce::<
            u64,
        >(
            &(__terrane_raised(
                    || -> Result<_, crate::TerraneForeignError> {
                        {
                            let value = match std::panic::catch_unwind(
                                std::panic::AssertUnwindSafe(|| -> Result<
                                    _,
                                    crate::TerraneForeignError,
                                > { Ok((&*value).contents()) }),
                            ) {
                                Ok(result) => result?,
                                Err(payload) => {
                                    return Err(
                                        crate::__terrane_dependency_panic(
                                            payload,
                                            "terrane-query-witness",
                                            "terrane_query_witness::MetadataText::contents",
                                        ),
                                    );
                                }
                            };
                            Ok::<_, crate::TerraneForeignError>(value)
                        }
                    }(),

                        106 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:48:22-48:37 */,
                )
                .len() as i128),
        ),

            107 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:48:21-48:51 */,
    );
    return terrane_int_support::fixed_addition_saturate(total, length);
}
fn value_score(records: &Records) -> u64 {
    let seed: u64;
    seed = 0;
    return {
        let __terrane_native_view_1798 = __terrane_raised(
            std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&*records).values()) }),
                )
                .unwrap_or_else(|payload| Err(
                    crate::__terrane_dependency_panic(
                        payload,
                        "terrane-query-witness",
                        "terrane_query_witness::Records::values",
                    ),
                )),

                108 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:53:14-53:29 */,
        );
        let __terrane_receiver_value_23 = &__terrane_native_view_1798;
        let __terrane_native_input_0 = &__terrane_receiver_value_23;
        let mut __terrane_native_view_1797 = __terrane_raised(
            std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(__terrane_native_input_0.iter()) }),
                )
                .unwrap_or_else(|payload| Err(
                    crate::__terrane_dependency_panic(
                        payload,
                        "terrane-query-witness",
                        "terrane_query_witness::RecordValues::iter",
                    ),
                )),

                109 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:53:13-53:36 */,
        );
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok(
                                terrane_collection_support::fold_borrowed(
                                    &mut __terrane_native_view_1797,
                                    seed,
                                    {
                                        move |borrowed_argument_0, borrowed_argument_1| {
                                            fold_value(borrowed_argument_0, borrowed_argument_1)
                                        }
                                    },
                                ),
                            )
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane_collection_support",
                                    "terrane_collection_support::fold_borrowed",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),

                110 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:53:12-53:60 */,
        )
    };
}
fn test_scenario_terrane_native_borrowed_iterator() {
    let records: std::sync::Arc<TerraneSharedCell<Records>>;
    let found: Option<String>;
    let missing: std::sync::Arc<TerraneSharedCell<Records>>;
    let plain: Records;
    let borrowed: Option<String>;
    let owned: Option<String>;
    let view: terrane_query_witness::RecordValues<
        '_,
        terrane_query_witness::MetadataText,
    >;
    let bound: Option<String>;
    let mut text: String;
    let empty: Records;
    records = std::sync::Arc::new(
        TerraneSharedCell::new({
            let __terrane_conversion_input_0 = true;
            __terrane_raised(
                terrane_static_trn_5265636f726473_new(__terrane_conversion_input_0),

                    111 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:56:27-56:45 */,
            )
        }),
    );
    found = first_text(records.clone());
    if (&found).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&match &found { Some(value) =>
            value, _ => unreachable!("flow-proven storage refinement") })
        );
    }
    missing = std::sync::Arc::new(
        TerraneSharedCell::new({
            let __terrane_conversion_input_0 = false;
            __terrane_raised(
                terrane_static_trn_5265636f726473_new(__terrane_conversion_input_0),

                    112 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:60:27-60:46 */,
            )
        }),
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&first_text(missing.clone()).is_none())
    );
    plain = {
        let __terrane_conversion_input_0 = true;
        __terrane_raised(
            terrane_static_trn_5265636f726473_new(__terrane_conversion_input_0),

                113 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:62:13-62:31 */,
        )
    };
    borrowed = first_text_borrowed(&plain);
    if (&borrowed).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&match &borrowed { Some(value) =>
            value, _ => unreachable!("flow-proven storage refinement") })
        );
    }
    owned = first_text_owned();
    if (&owned).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&match &owned { Some(value) =>
            value, _ => unreachable!("flow-proven storage refinement") })
        );
    }
    view = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&plain).values()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Records::values",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            114 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:69:12-69:25 */,
    );
    bound = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            std::iter::Iterator::find_map(
                                &mut (&view).iter(),
                                {
                                    move |borrowed_argument_0| { nonempty(borrowed_argument_0) }
                                },
                            ),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "std",
                                "std::iter::Iterator::find_map",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            116 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:70:25-70:56 */,
    );
    if (&bound).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&match &bound { Some(value) =>
            value, _ => unreachable!("flow-proven storage refinement") })
        );
    }
    println!("{}", terrane_scalar_support::scalar_text(&value_score(&plain)));
    let __terrane_iterable_0 = collected_text(&plain);
    let mut __terrane_iterator_0 = terrane_collection_support::slice_iterator(
        __terrane_iterable_0.as_slice(),
    );
    loop {
        text = match __terrane_iterator_0.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!("{}", terrane_scalar_support::scalar_text(&text));
    }
    empty = {
        let __terrane_conversion_input_0 = false;
        __terrane_raised(
            terrane_static_trn_5265636f726473_new(__terrane_conversion_input_0),

                117 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:76:13-76:32 */,
        )
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_receiver_value_24 =
        &collected_text(&empty);
        terrane_int_support::Int::from(__terrane_receiver_value_24.length()) })
    );
    let __terrane_iterable_1 = mapped_text();
    let mut __terrane_iterator_1 = terrane_collection_support::slice_iterator(
        __terrane_iterable_1.as_slice(),
    );
    loop {
        text = match __terrane_iterator_1.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let mut __terrane_text =
            String::with_capacity(2); __terrane_text.push_str("[");
            terrane_scalar_support::ScalarDisplay::write_scalar(&text, &mut
            __terrane_text); __terrane_text.push_str("]"); __terrane_text })
        );
    }
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_raised(terrane_static_trn_4d6574616461746154657874_copies(),
        118 /* terrane-site: tests/integration/native-borrowed-iterator/case.trn:80:13-80:34 */))
    );
    println!("{}", terrane_scalar_support::scalar_text(&pair_score(records.clone())));
}
// Source: tests/integration/native-borrowed-slice/case.trn
// Namespace: native-borrowed-slice
fn title(entry: &SliceEntry) -> String {
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&*entry).title()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::SliceEntry::title",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value.to_owned())
            }
        }(),

            119 /* terrane-site: tests/integration/native-borrowed-slice/case.trn:5:12-5:24 */,
    );
}
fn titles(catalog: &SliceCatalog) -> terrane_collection_support::List<String> {
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            terrane_collection_support::collect_borrowed_slice(
                                (&*catalog).entries(),
                                {
                                    move |borrowed_argument_0| { title(borrowed_argument_0) }
                                },
                            ),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane_collection_support",
                                "terrane_collection_support::collect_borrowed_slice",
                            ),
                        );
                    }
                };
                Ok::<
                    _,
                    crate::TerraneForeignError,
                >(terrane_collection_support::List::new(value))
            }
        }(),

            120 /* terrane-site: tests/integration/native-borrowed-slice/case.trn:8:12-8:49 */,
    );
}
fn test_scenario_terrane_native_borrowed_slice() {
    let catalog: SliceCatalog;
    let mut name: String;
    catalog = __terrane_raised(
        terrane_static_trn_536c696365436174616c6f67_sample(),

            121 /* terrane-site: tests/integration/native-borrowed-slice/case.trn:11:15-11:36 */,
    );
    let __terrane_iterable_0 = titles(&catalog);
    let mut __terrane_iterator_0 = terrane_collection_support::slice_iterator(
        __terrane_iterable_0.as_slice(),
    );
    loop {
        name = match __terrane_iterator_0.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!("{}", terrane_scalar_support::scalar_text(&name));
    }
}
// Source: tests/integration/native-borrowed-sum/case.trn
// Namespace: native-borrowed-sum
fn lookup(
    records: &Records,
    mode: terrane_int_support::Int,
    index: terrane_int_support::Int,
) -> Option<MetadataText> {
    let ordinal: Option<u64>;
    ordinal = terrane_int_support::checked_coerce::<u64>(&index);
    if (&ordinal).is_some() {
        return {
            let __terrane_native_view_308 = __terrane_raised(
                std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok(
                                (&*records)
                                    .parameters(
                                        terrane_int_support::coerce::<i64>(&mode.clone())
                                            .map_err(|error| crate::TerraneForeignError(
                                                crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
                                            ))?,
                                    ),
                            )
                        }),
                    )
                    .unwrap_or_else(|payload| Err(
                        crate::__terrane_dependency_panic(
                            payload,
                            "terrane-query-witness",
                            "terrane_query_witness::Records::parameters",
                        ),
                    )),

                    122 /* terrane-site: tests/integration/native-borrowed-sum/case.trn:8:18-8:42 */,
            );
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > {
                                Ok(
                                    terrane_collection_support::get_cloned_borrowed_slice(
                                        (|input| match input {
                                            Some(terrane_query_witness::Choice::Left(value)) => {
                                                Some(value)
                                            }
                                            _ => None,
                                        })(__terrane_native_view_308),
                                        *match &ordinal {
                                            Some(value) => value,
                                            _ => unreachable!("flow-proven storage refinement"),
                                        },
                                    ),
                                )
                            }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane_collection_support",
                                        "terrane_collection_support::get_cloned_borrowed_slice",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),

                    123 /* terrane-site: tests/integration/native-borrowed-sum/case.trn:8:16-8:77 */,
            )
        };
    }
    return None;
}
fn point_x(points: &PointRecords) -> terrane_int_support::Int {
    let selected: Option<PublicPoint>;
    selected = {
        let __terrane_native_view_448 = __terrane_raised(
            std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&*points).points()) }),
                )
                .unwrap_or_else(|payload| Err(
                    crate::__terrane_dependency_panic(
                        payload,
                        "terrane-query-witness",
                        "terrane_query_witness::PointRecords::points",
                    ),
                )),

                124 /* terrane-site: tests/integration/native-borrowed-sum/case.trn:12:18-12:32 */,
        );
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok(
                                terrane_collection_support::get_cloned_borrowed_slice(
                                    (|input| match input {
                                        Some(
                                            terrane_query_witness::PointChoice::TextValue(value),
                                        ) => Some(value),
                                        _ => None,
                                    })(__terrane_native_view_448),
                                    0,
                                ),
                            )
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane_collection_support",
                                    "terrane_collection_support::get_cloned_borrowed_slice",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),

                125 /* terrane-site: tests/integration/native-borrowed-sum/case.trn:12:16-12:67 */,
        )
    };
    if (&selected).is_some() {
        return terrane_int_support::Int::from(
            i128::from(
                *&match &selected {
                    Some(value) => value,
                    _ => unreachable!("flow-proven storage refinement"),
                }
                    .x,
            ),
        );
    }
    return terrane_int_support::Int::from(0_i128);
}
fn test_scenario_terrane_native_borrowed_sum() {
    let records: Records;
    let found: Option<MetadataText>;
    let points: PointRecords;
    let mut found_before_panic: Option<Option<MetadataText>> = None;
    let mut error: Option<TerraneError> = None;
    records = {
        let __terrane_conversion_input_0 = true;
        __terrane_raised(
            terrane_static_trn_5265636f726473_new(__terrane_conversion_input_0),

                126 /* terrane-site: tests/integration/native-borrowed-sum/case.trn:18:15-18:33 */,
        )
    };
    found = lookup(
        &records,
        terrane_int_support::Int::from(1_i128),
        terrane_int_support::Int::from(1_i128),
    );
    if (&found).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(match &found { Some(value) => value, _ =>
            unreachable!("flow-proven storage refinement") } .contents()) })) {
            Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::MetadataText::contents")) }; Ok:: < _, crate
            ::TerraneForeignError > (value.to_owned()) } } (), 127 /* terrane-site: tests/integration/native-borrowed-sum/case.trn:21:17-21:32 */))
        );
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&lookup(&records,
        terrane_int_support::Int::from(0_i128), terrane_int_support::Int::from(1_i128))
        .is_none())
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&lookup(&records,
        terrane_int_support::Int::from(2_i128), terrane_int_support::Int::from(1_i128))
        .is_none())
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&lookup(&records,
        terrane_int_support::Int::from(1_i128), terrane_int_support::Int::from(3_i128))
        .is_none())
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&lookup(&records,
        terrane_int_support::Int::from(1_i128), terrane_int_support::Int::from(- 1_i128))
        .is_none())
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_raised(terrane_static_trn_4d6574616461746154657874_copies(),
        128 /* terrane-site: tests/integration/native-borrowed-sum/case.trn:26:13-26:34 */))
    );
    points = __terrane_raised(
        terrane_static_trn_506f696e745265636f726473_new(),

            129 /* terrane-site: tests/integration/native-borrowed-sum/case.trn:27:14-27:32 */,
    );
    println!("{}", terrane_scalar_support::scalar_text(&point_x(&points)));
    let __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            let _ = found_before_panic
                .insert({
                    let __terrane_native_view_1033 = __terrane_raised_completion!(
                        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
                        Result < _, crate ::TerraneForeignError > { Ok((&records)
                        .parameters(terrane_int_support::coerce:: < i64 >
                        (&terrane_int_support::Int::from(9_i128)).map_err(| error | crate
                        ::TerraneForeignError(crate ::TerraneRaised::raised(error, crate
                        ::TERRANE_NO_SITE))) ?)) })).unwrap_or_else(| payload | Err(crate
                        ::__terrane_dependency_panic(payload, "terrane-query-witness",
                        "terrane_query_witness::Records::parameters"))),
                        130 /* terrane-site: tests/integration/native-borrowed-sum/case.trn:30:50-30:71 */
                    );
                    __terrane_raised_completion!(
                        | | -> Result < _, crate ::TerraneForeignError > { { let value =
                        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
                        -> Result < _, crate ::TerraneForeignError > {
                        Ok(terrane_collection_support::get_cloned_borrowed_slice((| input
                        | match input { Some(terrane_query_witness::Choice::Left(value))
                        => Some(value), _ => None }) (__terrane_native_view_1033), 0))
                        })) { Ok(result) => result ?, Err(payload) => return Err(crate
                        ::__terrane_dependency_panic(payload,
                        "terrane_collection_support",
                        "terrane_collection_support::get_cloned_borrowed_slice")) }; Ok::
                        < _, crate ::TerraneForeignError > (value) } } (),
                        131 /* terrane-site: tests/integration/native-borrowed-sum/case.trn:30:48-30:100 */
                    )
                });
            println!(
                "{}", terrane_scalar_support::scalar_text(&found_before_panic.as_ref()
                .expect("flow-proven available binding").is_none())
            );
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
                        == TerraneErrorKind::Custom(DescriptorId(1))
                {
                    __terrane_handled_0 = true;
                    let _ = error.insert(__terrane_error_0.clone());
                    println!(
                        "{}", terrane_scalar_support::scalar_text(&({ let
                        __terrane_error_text_0 = error.as_ref()
                        .expect("flow-proven available binding").message(); let
                        __terrane_string_argument_0 = "terrane-query-witness";
                        __terrane_error_text_0.contains(std::convert::AsRef:: < str >
                        ::as_ref(&__terrane_string_argument_0)) } &&{ let
                        __terrane_error_text_1 = error.as_ref()
                        .expect("flow-proven available binding").message(); let
                        __terrane_string_argument_0 =
                        "terrane_query_witness::Records::parameters";
                        __terrane_error_text_1.contains(std::convert::AsRef:: < str >
                        ::as_ref(&__terrane_string_argument_0)) } &&{ let
                        __terrane_error_text_2 = error.as_ref()
                        .expect("flow-proven available binding").message(); let
                        __terrane_string_argument_0 = "parameters panic";
                        __terrane_error_text_2.contains(std::convert::AsRef:: < str >
                        ::as_ref(&__terrane_string_argument_0)) }))
                    );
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
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_view_1365 =
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
        Result < _, crate ::TerraneForeignError > { Ok((&points)
        .collision(terrane_int_support::coerce:: < i64 >
        (&terrane_int_support::Int::from(1_i128)).map_err(| error | crate
        ::TerraneForeignError(crate ::TerraneRaised::raised(error, crate
        ::TERRANE_NO_SITE))) ?)) })).unwrap_or_else(| payload | Err(crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::PointRecords::collision"))), 132 /* terrane-site: tests/integration/native-borrowed-sum/case.trn:34:15-34:34 */);
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > {
        Ok(terrane_collection_support::get_cloned_borrowed_slice((| input | match input {
        Some(terrane_query_witness::PointChoice::HttpValue(value)) => Some(value), _ =>
        None }) (__terrane_native_view_1365), 0)) })) { Ok(result) => result ?,
        Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane_collection_support",
        "terrane_collection_support::get_cloned_borrowed_slice")) }; Ok:: < _, crate
        ::TerraneForeignError > (value) } } (), 133 /* terrane-site: tests/integration/native-borrowed-sum/case.trn:34:13-34:69 */) } .is_some())
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_view_1443 =
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
        Result < _, crate ::TerraneForeignError > { Ok((&points)
        .collision(terrane_int_support::coerce:: < i64 >
        (&terrane_int_support::Int::from(2_i128)).map_err(| error | crate
        ::TerraneForeignError(crate ::TerraneRaised::raised(error, crate
        ::TERRANE_NO_SITE))) ?)) })).unwrap_or_else(| payload | Err(crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::PointRecords::collision"))), 134 /* terrane-site: tests/integration/native-borrowed-sum/case.trn:35:15-35:34 */);
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > {
        Ok(terrane_collection_support::get_cloned_borrowed_slice((| input | match input {
        Some(terrane_query_witness::PointChoice::HTTPValue(value)) => Some(value), _ =>
        None }) (__terrane_native_view_1443), 0)) })) { Ok(result) => result ?,
        Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane_collection_support",
        "terrane_collection_support::get_cloned_borrowed_slice")) }; Ok:: < _, crate
        ::TerraneForeignError > (value) } } (), 135 /* terrane-site: tests/integration/native-borrowed-sum/case.trn:35:13-35:78 */) } .is_some())
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_view_1530 =
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
        Result < _, crate ::TerraneForeignError > { Ok((&points)
        .collision(terrane_int_support::coerce:: < i64 >
        (&terrane_int_support::Int::from(3_i128)).map_err(| error | crate
        ::TerraneForeignError(crate ::TerraneRaised::raised(error, crate
        ::TERRANE_NO_SITE))) ?)) })).unwrap_or_else(| payload | Err(crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::PointRecords::collision"))), 136 /* terrane-site: tests/integration/native-borrowed-sum/case.trn:36:15-36:34 */);
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > {
        Ok(terrane_collection_support::get_cloned_borrowed_slice((| input | match input {
        Some(terrane_query_witness::PointChoice::HttpValueVariant3(value)) =>
        Some(value), _ => None }) (__terrane_native_view_1530), 0)) })) { Ok(result) =>
        result ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane_collection_support",
        "terrane_collection_support::get_cloned_borrowed_slice")) }; Ok:: < _, crate
        ::TerraneForeignError > (value) } } (), 137 /* terrane-site: tests/integration/native-borrowed-sum/case.trn:36:13-36:78 */) } .is_some())
    );
}
// Source: tests/integration/native-checked-ordinal/case.trn
// Namespace: native-checked-ordinal
fn cell_size(
    row: &OrdinalRow,
    index: terrane_int_support::Int,
) -> Result<terrane_int_support::Int, TerraneError> {
    return Ok({
        terrane_int_support::Int::from_u128(
            {
                let __terrane_conversion_input_0 = index.clone();
                let __terrane_checked_native_input_0 = __terrane_raised_err(
                    || -> Result<_, crate::TerraneForeignError> {
                        Ok(
                            terrane_int_support::coerce::<
                                usize,
                            >(&__terrane_conversion_input_0)
                                .map_err(|error| crate::TerraneForeignError(
                                    crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
                                ))?,
                        )
                    }(),

                        138 /* terrane-site: tests/integration/native-checked-ordinal/case.trn:6:23-6:28 */,
                )?;
                let __terrane_native_view_215 = __terrane_raised_err(
                    || -> Result<_, crate::TerraneForeignError> {
                        match match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > {
                                Ok((&*row).cell::<usize>(__terrane_checked_native_input_0))
                            }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-query-witness",
                                        "terrane_query_witness::OrdinalRow::cell",
                                    ),
                                );
                            }
                        } {
                            Ok(value) => Ok(value),
                            Err(error) => {
                                Err(
                                    crate::TerraneForeignError(
                                        crate::TerraneError::custom_raised(
                                            crate::TERRANE_DEPENDENCY_ERROR,
                                            format!(
                                                "Rust dependency `{}` member `{}` failed: {error}",
                                                "terrane-query-witness",
                                                "terrane_query_witness::OrdinalRow::cell"
                                            ),
                                            crate::TERRANE_NO_SITE,
                                        ),
                                    ),
                                )
                            }
                        }
                    }(),

                        139 /* terrane-site: tests/integration/native-checked-ordinal/case.trn:6:13-6:28 */,
                )?;
                __terrane_raised_err(
                    std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| {
                                __terrane_native_view_215.size()
                            }),
                        )
                        .map_err(|payload| crate::__terrane_dependency_panic(
                            payload,
                            "terrane-query-witness",
                            "terrane_query_witness::View::size",
                        )),

                        140 /* terrane-site: tests/integration/native-checked-ordinal/case.trn:6:12-6:35 */,
                )?
            } as u128,
        )
    });
}
fn test_scenario_terrane_native_checked_ordinal() -> Result<(), TerraneError> {
    let row: OrdinalRow;
    row = __terrane_raised_err(
        terrane_static_trn_4f7264696e616c526f77_sample(),

            141 /* terrane-site: tests/integration/native-checked-ordinal/case.trn:9:11-9:30 */,
    )?;
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_traced_err(cell_size(&row,
        terrane_int_support::Int::from(1_i128)), 142 /* terrane-site: tests/integration/native-checked-ordinal/case.trn:10:13-10:30 */) ?)
    );
    let __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_traced_completion!(cell_size(&row,
                terrane_int_support::Int::from(- 1_i128)), 143 /* terrane-site: tests/integration/native-checked-ordinal/case.trn:12:17-12:35 */))
            );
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
                    println!("{}", String::from("index overflow"));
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
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    let __terrane_completion_1: TerraneCompletion<()> = (|| {
        let __terrane_try_1: TerraneCompletion<()> = (|| {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_traced_completion!(cell_size(&row,
                terrane_int_support::Int::from(2_i128)), 144 /* terrane-site: tests/integration/native-checked-ordinal/case.trn:16:17-16:34 */))
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_1 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_1) => {
                let mut __terrane_handled_1 = false;
                if !__terrane_handled_1 {
                    __terrane_handled_1 = true;
                    println!("{}", String::from("missing cell"));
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
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    Ok(())
}
// Source: tests/integration/native-copy-view-list-lender/case.trn
// Namespace: native-copy-view-list-lender
fn test_scenario_terrane_native_copy_view_list_lender() {
    let mut holder: Holder;
    let views: terrane_collection_support::List<terrane_query_witness::CopyView<'_>>;
    let alias: terrane_collection_support::List<terrane_query_witness::CopyView<'_>>;
    let nested: terrane_collection_support::List<
        terrane_collection_support::List<terrane_query_witness::CopyView<'_>>,
    >;
    let nested_alias: terrane_collection_support::List<
        terrane_collection_support::List<terrane_query_witness::CopyView<'_>>,
    >;
    let copy: terrane_query_witness::CopyView<'_>;
    let copied: terrane_collection_support::List<terrane_query_witness::CopyView<'_>>;
    let mut appended: terrane_collection_support::List<
        terrane_query_witness::CopyView<'_>,
    >;
    let mut item: terrane_query_witness::CopyView<'_>;
    holder = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            145 /* terrane-site: tests/integration/native-copy-view-list-lender/case.trn:6:14-6:26 */,
    );
    views = terrane_collection_support::List::<
        terrane_query_witness::CopyView<'_>,
    >::new(
        vec![
            { let value : terrane_query_witness::CopyView < '_ > = __terrane_raised(| |
            -> Result < _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((&holder).copy_view()) })) { Ok(result) =>
            result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::Holder::copy_view")) }; Ok:: < _, crate
            ::TerraneForeignError > (value) } } (), 146 /* terrane-site: tests/integration/native-copy-view-list-lender/case.trn:7:20-7:37 */); value
            }
        ],
    );
    alias = views;
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_input_0 =
        __terrane_raised(alias
        .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        147 /* terrane-site: tests/integration/native-copy-view-list-lender/case.trn:9:19-9:20 */)),
        148 /* terrane-site: tests/integration/native-copy-view-list-lender/case.trn:9:13-9:21 */);
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(__terrane_native_input_0.size()) })) {
        Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::CopyView::size")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128)) } }
        (), 149 /* terrane-site: tests/integration/native-copy-view-list-lender/case.trn:9:13-9:27 */) })
    );
    nested = terrane_collection_support::List::<
        terrane_collection_support::List<terrane_query_witness::CopyView<'_>>,
    >::new(
        vec![
            terrane_collection_support::List:: < terrane_query_witness::CopyView < '_ > >
            ::new(vec![{ let value : terrane_query_witness::CopyView < '_ > =
            __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let
            value = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
            Result < _, crate ::TerraneForeignError > { Ok((&holder).copy_view()) })) {
            Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::Holder::copy_view")) }; Ok:: < _, crate
            ::TerraneForeignError > (value) } } (), 150 /* terrane-site: tests/integration/native-copy-view-list-lender/case.trn:10:28-10:45 */);
            value }])
        ],
    );
    nested_alias = nested;
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_input_0 =
        __terrane_raised({ let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        151 /* terrane-site: tests/integration/native-copy-view-list-lender/case.trn:12:26-12:27 */);
        __terrane_raised(nested_alias.get_or_error(__terrane_index),
        152 /* terrane-site: tests/integration/native-copy-view-list-lender/case.trn:12:13-12:28 */) }
        .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        153 /* terrane-site: tests/integration/native-copy-view-list-lender/case.trn:12:29-12:30 */)),
        154 /* terrane-site: tests/integration/native-copy-view-list-lender/case.trn:12:13-12:31 */);
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(__terrane_native_input_0.size()) })) {
        Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::CopyView::size")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128)) } }
        (), 155 /* terrane-site: tests/integration/native-copy-view-list-lender/case.trn:12:13-12:37 */) })
    );
    {
        match &mut holder {
            __terrane_receiver => {
                __terrane_raised(
                    std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| __terrane_receiver.bump()),
                        )
                        .map_err(|payload| crate::__terrane_dependency_panic(
                            payload,
                            "terrane-query-witness",
                            "terrane_query_witness::Holder::bump",
                        )),

                        156 /* terrane-site: tests/integration/native-copy-view-list-lender/case.trn:13:5-13:17 */,
                )
            }
        }
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &holder { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 157 /* terrane-site: tests/integration/native-copy-view-list-lender/case.trn:14:13-14:30 */) } as
        u128) })
    );
    copy = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&holder).copy_view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::copy_view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            158 /* terrane-site: tests/integration/native-copy-view-list-lender/case.trn:15:12-15:29 */,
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
                            let _ = copy.size();
                        })
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::CopyView::size",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(())
            }
        }(),

            159 /* terrane-site: tests/integration/native-copy-view-list-lender/case.trn:16:5-16:15 */,
    );
    copied = terrane_collection_support::List::<
        terrane_query_witness::CopyView<'_>,
    >::new(vec![{ let value : terrane_query_witness::CopyView <'_ > = copy; value }]);
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(copy.size()) })) { Ok(result) => result ?,
        Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: < _,
        crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
        u128)) } } (), 160 /* terrane-site: tests/integration/native-copy-view-list-lender/case.trn:18:13-18:23 */))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_input_0 =
        __terrane_raised(copied
        .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        161 /* terrane-site: tests/integration/native-copy-view-list-lender/case.trn:19:20-19:21 */)),
        162 /* terrane-site: tests/integration/native-copy-view-list-lender/case.trn:19:13-19:22 */);
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(__terrane_native_input_0.size()) })) {
        Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::CopyView::size")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128)) } }
        (), 163 /* terrane-site: tests/integration/native-copy-view-list-lender/case.trn:19:13-19:28 */) })
    );
    appended = terrane_collection_support::List::<
        terrane_query_witness::CopyView<'_>,
    >::new(vec![]);
    {
        let __terrane_collection_argument_0 = copy;
        appended.push_unique(__terrane_collection_argument_0);
    };
    let __terrane_iterable_0 = &appended;
    let mut __terrane_iterator_0 = terrane_collection_support::slice_iterator(
        __terrane_iterable_0.as_slice(),
    );
    loop {
        item = match __terrane_iterator_0.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(item.size()) })) { Ok(result) => result ?,
            Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: <
            _, crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value
            as u128)) } } (), 164 /* terrane-site: tests/integration/native-copy-view-list-lender/case.trn:23:17-23:27 */))
        );
    }
    {
        match &mut holder {
            __terrane_receiver => {
                __terrane_raised(
                    std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| __terrane_receiver.bump()),
                        )
                        .map_err(|payload| crate::__terrane_dependency_panic(
                            payload,
                            "terrane-query-witness",
                            "terrane_query_witness::Holder::bump",
                        )),

                        165 /* terrane-site: tests/integration/native-copy-view-list-lender/case.trn:24:5-24:17 */,
                )
            }
        }
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &holder { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 166 /* terrane-site: tests/integration/native-copy-view-list-lender/case.trn:25:13-25:30 */) } as
        u128) })
    );
}
// Source: tests/integration/native-copy-view-reassignment-snapshot/case.trn
// Namespace: native-copy-view-reassignment-snapshot
fn fresh<'a>(lender: &'a Holder) -> terrane_query_witness::CopyView<'a> {
    println!("{}", String::from("fresh"));
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&*lender).copy_view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::copy_view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            167 /* terrane-site: tests/integration/native-copy-view-reassignment-snapshot/case.trn:7:12-7:29 */,
    );
}
fn test_scenario_terrane_native_copy_view_reassignment_snapshot() {
    let h: Holder;
    let mut k: Holder;
    let c: terrane_query_witness::CopyView<'_>;
    let values: terrane_collection_support::List<terrane_query_witness::CopyView<'_>>;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            168 /* terrane-site: tests/integration/native-copy-view-reassignment-snapshot/case.trn:10:9-10:21 */,
    );
    k = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            169 /* terrane-site: tests/integration/native-copy-view-reassignment-snapshot/case.trn:11:9-11:21 */,
    );
    c = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).copy_view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::copy_view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            170 /* terrane-site: tests/integration/native-copy-view-reassignment-snapshot/case.trn:12:9-12:21 */,
    );
    values = terrane_collection_support::List::<
        terrane_query_witness::CopyView<'_>,
    >::new(vec![{ let value : terrane_query_witness::CopyView <'_ > = c; value }]);
    let c = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&k).copy_view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::copy_view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            171 /* terrane-site: tests/integration/native-copy-view-reassignment-snapshot/case.trn:14:9-14:21 */,
    );
    let _ = &c;
    {
        match &mut k {
            __terrane_receiver => {
                __terrane_raised(
                    std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| __terrane_receiver.bump()),
                        )
                        .map_err(|payload| crate::__terrane_dependency_panic(
                            payload,
                            "terrane-query-witness",
                            "terrane_query_witness::Holder::bump",
                        )),

                        172 /* terrane-site: tests/integration/native-copy-view-reassignment-snapshot/case.trn:15:5-15:12 */,
                )
            }
        }
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_input_0 =
        __terrane_raised(values
        .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        173 /* terrane-site: tests/integration/native-copy-view-reassignment-snapshot/case.trn:16:20-16:21 */)),
        174 /* terrane-site: tests/integration/native-copy-view-reassignment-snapshot/case.trn:16:13-16:22 */);
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(__terrane_native_input_0.size()) })) {
        Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::CopyView::size")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128)) } }
        (), 175 /* terrane-site: tests/integration/native-copy-view-reassignment-snapshot/case.trn:16:13-16:28 */)
        })
    );
    let c = fresh(&k);
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(c.size()) })) { Ok(result) => result ?, Err(payload)
        => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: < _,
        crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
        u128)) } } (), 176 /* terrane-site: tests/integration/native-copy-view-reassignment-snapshot/case.trn:18:13-18:20 */))
    );
    {
        match &mut k {
            __terrane_receiver => {
                __terrane_raised(
                    std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| __terrane_receiver.bump()),
                        )
                        .map_err(|payload| crate::__terrane_dependency_panic(
                            payload,
                            "terrane-query-witness",
                            "terrane_query_witness::Holder::bump",
                        )),

                        177 /* terrane-site: tests/integration/native-copy-view-reassignment-snapshot/case.trn:19:5-19:12 */,
                )
            }
        }
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_input_0 =
        __terrane_raised(values
        .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        178 /* terrane-site: tests/integration/native-copy-view-reassignment-snapshot/case.trn:20:20-20:21 */)),
        179 /* terrane-site: tests/integration/native-copy-view-reassignment-snapshot/case.trn:20:13-20:22 */);
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(__terrane_native_input_0.size()) })) {
        Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::CopyView::size")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128)) } }
        (), 180 /* terrane-site: tests/integration/native-copy-view-reassignment-snapshot/case.trn:20:13-20:28 */)
        })
    );
}
// Source: tests/integration/native-field-copy-clone-conversion/case.trn
// Namespace: native-field-copy-clone-conversion
#[derive(Clone)]
pub struct TerraneNsNativeFieldCopyCloneConversionRIdentity2F6E61746976652D6669656C642D636F70792D636C6F6E652D636F6E76657273696F6E0052 {
    pub t: Option<Token>,
    pub e: Option<CloneEnum>,
}
impl TerraneNsNativeFieldCopyCloneConversionRIdentity2F6E61746976652D6669656C642D636F70792D636C6F6E652D636F6E76657273696F6E0052 {
    pub fn terrane_construct() -> Self {
        let mut __terrane_constructed_value = Self { t: None, e: None };
        __terrane_constructed_value.construct();
        __terrane_constructed_value
    }
    pub fn construct(&mut self) {
        {
            let __terrane_value: Token = __terrane_raised(
                terrane_static_trn_546f6b656e_new(),

                    181 /* terrane-site: tests/integration/native-field-copy-clone-conversion/case.trn:7:18-7:29 */,
            );
            self.t = Some(__terrane_value);
        }
        {
            let __terrane_value: CloneEnum = __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > { Ok(terrane_query_witness::CloneEnum::A) }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-query-witness",
                                        "terrane_query_witness::CloneEnum::A",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),

                    182 /* terrane-site: tests/integration/native-field-copy-clone-conversion/case.trn:8:18-8:31 */,
            );
            self.e = Some(__terrane_value);
        }
    }
}
fn observe_terrane_native_field_copy_clone_conversion(
    r: &TerraneNsNativeFieldCopyCloneConversionRIdentity2F6E61746976652D6669656C642D636F70792D636C6F6E652D636F6E76657273696F6E0052,
) -> Result<u64, TerraneError> {
    return Ok(
        __terrane_raised_err(
            terrane_int_support::coerce::<
                u64,
            >(
                &__terrane_raised_err(
                    || -> Result<_, crate::TerraneForeignError> {
                        {
                            let value = match std::panic::catch_unwind(
                                std::panic::AssertUnwindSafe(|| -> Result<
                                    _,
                                    crate::TerraneForeignError,
                                > {
                                    Ok(
                                        {
                                            let __terrane_snapshot = r
                                                .t
                                                .as_ref()
                                                .expect("required field initialized")
                                                .clone();
                                            __terrane_snapshot
                                        }
                                            .value(),
                                    )
                                }),
                            ) {
                                Ok(result) => result?,
                                Err(payload) => {
                                    return Err(
                                        crate::__terrane_dependency_panic(
                                            payload,
                                            "terrane-query-witness",
                                            "terrane_query_witness::Token::value",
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

                        183 /* terrane-site: tests/integration/native-field-copy-clone-conversion/case.trn:10:12-10:22 */,
                )?,
            ),

                183 /* terrane-site: tests/integration/native-field-copy-clone-conversion/case.trn:10:12-10:22 */,
        )?,
    );
}
fn clone_observe(r: &mut CloneEnum) -> Result<u64, TerraneError> {
    return Ok(
        __terrane_raised_err(
            terrane_int_support::coerce::<
                u64,
            >(
                &__terrane_raised_err(
                    || -> Result<_, crate::TerraneForeignError> {
                        {
                            let value = match std::panic::catch_unwind(
                                std::panic::AssertUnwindSafe(|| -> Result<
                                    _,
                                    crate::TerraneForeignError,
                                > { Ok((*r).clone().code()) }),
                            ) {
                                Ok(result) => result?,
                                Err(payload) => {
                                    return Err(
                                        crate::__terrane_dependency_panic(
                                            payload,
                                            "terrane-query-witness",
                                            "terrane_query_witness::CloneEnum::code",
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

                        184 /* terrane-site: tests/integration/native-field-copy-clone-conversion/case.trn:12:12-12:19 */,
                )?,
            ),

                184 /* terrane-site: tests/integration/native-field-copy-clone-conversion/case.trn:12:12-12:19 */,
        )?,
    );
}
fn test_scenario_terrane_native_field_copy_clone_conversion() -> Result<
    (),
    TerraneError,
> {
    let r: TerraneNsNativeFieldCopyCloneConversionRIdentity2F6E61746976652D6669656C642D636F70792D636C6F6E652D636F6E76657273696F6E0052;
    let mut i: terrane_int_support::Int;
    let mut e: CloneEnum;
    r = TerraneNsNativeFieldCopyCloneConversionRIdentity2F6E61746976652D6669656C642D636F70792D636C6F6E652D636F6E76657273696F6E0052::terrane_construct();
    i = terrane_int_support::Int::from(0_i128);
    while i < terrane_int_support::Int::from(2_i128) {
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised_err(| | -> Result
            < _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(r.t.as_ref()
            .expect("required field initialized").clone().value()) })) { Ok(result) =>
            result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::Token::value")) }; Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128))
            } } (), 185 /* terrane-site: tests/integration/native-field-copy-clone-conversion/case.trn:17:17-17:27 */)
            ?)
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised_err(| | -> Result
            < _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(r.t.as_ref()
            .expect("required field initialized").clone().value()) })) { Ok(result) =>
            result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::Token::value")) }; Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128))
            } } (), 186 /* terrane-site: tests/integration/native-field-copy-clone-conversion/case.trn:18:17-18:29 */)
            ?)
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised_err(| | -> Result
            < _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(r.e.as_ref()
            .expect("required field initialized").clone().code()) })) { Ok(result) =>
            result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::CloneEnum::code")) }; Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128))
            } } (), 187 /* terrane-site: tests/integration/native-field-copy-clone-conversion/case.trn:19:17-19:26 */)
            ?)
        );
        i = &i + &terrane_int_support::Int::from(1_i128);
    }
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_traced_err(observe_terrane_native_field_copy_clone_conversion(&r),
        188 /* terrane-site: tests/integration/native-field-copy-clone-conversion/case.trn:21:13-21:23 */) ?)
    );
    e = __terrane_raised_err(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(terrane_query_witness::CloneEnum::A) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::CloneEnum::A",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            189 /* terrane-site: tests/integration/native-field-copy-clone-conversion/case.trn:22:9-22:22 */,
    )?;
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_traced_err(clone_observe(&mut e),
        190 /* terrane-site: tests/integration/native-field-copy-clone-conversion/case.trn:23:13-23:29 */) ?)
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_traced_err(clone_observe(&mut e),
        191 /* terrane-site: tests/integration/native-field-copy-clone-conversion/case.trn:24:13-24:29 */) ?)
    );
    Ok(())
}
// Source: tests/integration/native-field-text/case.trn
// Namespace: native-field-text
fn original_path(original: &OriginalTarget, n0: &ResponseCode) -> String {
    if __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > { Ok((&*n0).canonical_reason()) }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-query-witness",
                                    "terrane_query_witness::ResponseCode::canonical_reason",
                                ),
                            );
                        }
                    };
                    Ok::<
                        _,
                        crate::TerraneForeignError,
                    >(value.map(|value| value.to_owned()))
                }
            }(),

                192 /* terrane-site: tests/integration/native-field-text/case.trn:7:9-7:29 */,
        )
        .is_some()
    {
        return __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > { Ok((&(*original).0).path()) }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-query-witness",
                                    "terrane_query_witness::RequestTarget::path",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value.to_owned())
                }
            }(),

                193 /* terrane-site: tests/integration/native-field-text/case.trn:8:16-8:35 */,
        );
    }
    return String::from("");
}
fn test_scenario_terrane_native_field_text() {
    let original: OriginalTarget;
    let status: ResponseCode;
    original = __terrane_raised(
        terrane_static_trn_4f726967696e616c546172676574_new("/mounted/path"),

            194 /* terrane-site: tests/integration/native-field-text/case.trn:12:16-12:52 */,
    );
    status = {
        let __terrane_conversion_input_0 = terrane_int_support::Int::from(200_i128);
        __terrane_raised(
            terrane_static_trn_526573706f6e7365436f6465_new(
                __terrane_conversion_input_0,
            ),

                195 /* terrane-site: tests/integration/native-field-text/case.trn:13:14-13:36 */,
        )
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&original_path(&original, &status))
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_raised(terrane_static_trn_4f726967696e616c546172676574_clones(),
        196 /* terrane-site: tests/integration/native-field-text/case.trn:15:13-15:36 */))
    );
}
// Source: tests/integration/native-finally-only-rewrite/case.trn
// Namespace: native-finally-only-rewrite
fn test_scenario_terrane_native_finally_only_rewrite() {
    let h: Holder;
    let mut v: Option<terrane_query_witness::View<'_>> = None;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            197 /* terrane-site: tests/integration/native-finally-only-rewrite/case.trn:4:9-4:21 */,
    );
    let _ = v
        .insert(
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > { Ok((&h).view()) }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-query-witness",
                                        "terrane_query_witness::Holder::view",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),

                    198 /* terrane-site: tests/integration/native-finally-only-rewrite/case.trn:5:9-5:16 */,
            ),
        );
    let mut __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            println!(
                "{}", terrane_scalar_support::scalar_text(&__terrane_raised_completion!(|
                | -> Result < _, crate ::TerraneForeignError > { { let value = match
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
                crate ::TerraneForeignError > { Ok(v.take()
                .expect("flow-proven availability").into_size()) })) { Ok(result) =>
                result ?, Err(payload) => return Err(crate
                ::__terrane_dependency_panic(payload, "terrane-query-witness",
                "terrane_query_witness::View::into_size")) }; Ok:: < _, crate
                ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
                u128)) } } (), 199 /* terrane-site: tests/integration/native-finally-only-rewrite/case.trn:7:17-7:29 */))
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0 {
                    return TerraneCompletion::Error(__terrane_error_0);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    let __terrane_finally_0: TerraneCompletion<()> = (|| {
        let _ = v
            .insert(
                __terrane_raised_completion!(
                    | | -> Result < _, crate ::TerraneForeignError > { { let value =
                    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
                    Result < _, crate ::TerraneForeignError > { Ok((&h).view()) })) {
                    Ok(result) => result ?, Err(payload) => return Err(crate
                    ::__terrane_dependency_panic(payload, "terrane-query-witness",
                    "terrane_query_witness::Holder::view")) }; Ok:: < _, crate
                    ::TerraneForeignError > (value) } } (), 200 /* terrane-site: tests/integration/native-finally-only-rewrite/case.trn:9:13-9:20 */
                ),
            );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{
            terrane_int_support::Int::from_u128(match &v.as_ref()
            .expect("flow-proven available binding") { __terrane_receiver =>
            __terrane_raised_completion!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(||
            __terrane_receiver.size())).map_err(| payload | crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::View::size")), 201 /* terrane-site: tests/integration/native-finally-only-rewrite/case.trn:10:17-10:24 */) } as
            u128) })
        );
        TerraneCompletion::Normal
    })();
    match __terrane_finally_0 {
        TerraneCompletion::Normal => {}
        replacement => __terrane_completion_0 = replacement,
    }
    match __terrane_completion_0 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
}
// Source: tests/integration/native-from-conversion/case.trn
// Namespace: native-from-conversion
fn borrowed_text(text: &String) -> FromText {
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            <terrane_query_witness::FromText as ::core::convert::From<
                                &str,
                            >>::from(&*text),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::FromText::from",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            202 /* terrane-site: tests/integration/native-from-conversion/case.trn:5:12-5:32 */,
    );
}
fn borrowed_native(value: &FromInput) -> FromText {
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            <terrane_query_witness::FromText as ::core::convert::From<
                                &terrane_query_witness::FromInput,
                            >>::from(&*value),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::FromText::from",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            203 /* terrane-site: tests/integration/native-from-conversion/case.trn:8:12-8:33 */,
    );
}
fn test_scenario_terrane_native_from_conversion() {
    let text: String;
    let borrowed: FromText;
    let source: String;
    let allocation: terrane_int_support::Int;
    let owned: terrane_query_witness::FromText;
    let reusable: String;
    let copied: terrane_query_witness::FromText;
    let native: FromInput;
    let borrowed_value: FromText;
    let moved_value: terrane_query_witness::FromText;
    let inherent: InherentFrom;
    text = String::from("native/from/path");
    borrowed = borrowed_text(&text);
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok((&borrowed).text()) })) { Ok(result) => result ?,
        Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-query-witness", "terrane_query_witness::FromText::text")) }; Ok:: < _,
        crate ::TerraneForeignError > (value.to_owned()) } } (), 204 /* terrane-site: tests/integration/native-from-conversion/case.trn:13:13-13:27 */))
    );
    source = String::from("allocation reuse");
    allocation = __terrane_raised(
        string_allocation_id(&source),

            205 /* terrane-site: tests/integration/native-from-conversion/case.trn:15:19-15:47 */,
    );
    owned = {
        let __terrane_conversion_input_0 = source;
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok(
                                <terrane_query_witness::FromText as ::core::convert::From<
                                    String,
                                >>::from(__terrane_conversion_input_0),
                            )
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-query-witness",
                                    "terrane_query_witness::FromText::from",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),

                206 /* terrane-site: tests/integration/native-from-conversion/case.trn:16:13-16:40 */,
        )
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&({
        terrane_int_support::Int::from_u128(match &owned { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.allocation_id())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::FromText::allocation_id")), 207 /* terrane-site: tests/integration/native-from-conversion/case.trn:17:13-17:33 */) } as u128) } ==
        allocation))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok((&owned).text()) })) { Ok(result) => result ?,
        Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-query-witness", "terrane_query_witness::FromText::text")) }; Ok:: < _,
        crate ::TerraneForeignError > (value.to_owned()) } } (), 208 /* terrane-site: tests/integration/native-from-conversion/case.trn:18:13-18:24 */))
    );
    reusable = String::from("source stays live");
    copied = {
        let __terrane_conversion_input_0 = reusable.clone();
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok(
                                <terrane_query_witness::FromText as ::core::convert::From<
                                    String,
                                >>::from(__terrane_conversion_input_0),
                            )
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-query-witness",
                                    "terrane_query_witness::FromText::from",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),

                209 /* terrane-site: tests/integration/native-from-conversion/case.trn:20:14-20:38 */,
        )
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&(__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok((&copied).text()) })) { Ok(result) => result ?,
        Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-query-witness", "terrane_query_witness::FromText::text")) }; Ok:: < _,
        crate ::TerraneForeignError > (value.to_owned()) } } (), 210 /* terrane-site: tests/integration/native-from-conversion/case.trn:21:13-21:25 */).as_str() ==
        reusable.as_str()))
    );
    native = __terrane_raised(
        terrane_static_trn_46726f6d496e707574_new(),

            211 /* terrane-site: tests/integration/native-from-conversion/case.trn:22:14-22:29 */,
    );
    borrowed_value = borrowed_native(&native);
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok((&borrowed_value).text()) })) { Ok(result) => result
        ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-query-witness", "terrane_query_witness::FromText::text")) }; Ok:: < _,
        crate ::TerraneForeignError > (value.to_owned()) } } (), 212 /* terrane-site: tests/integration/native-from-conversion/case.trn:24:13-24:33 */))
    );
    moved_value = {
        let __terrane_conversion_input_0 = native;
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok(
                                <terrane_query_witness::FromText as ::core::convert::From<
                                    terrane_query_witness::FromInput,
                                >>::from(__terrane_conversion_input_0),
                            )
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-query-witness",
                                    "terrane_query_witness::FromText::from",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),

                213 /* terrane-site: tests/integration/native-from-conversion/case.trn:25:19-25:46 */,
        )
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok((&moved_value).text()) })) { Ok(result) => result ?,
        Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-query-witness", "terrane_query_witness::FromText::text")) }; Ok:: < _,
        crate ::TerraneForeignError > (value.to_owned()) } } (), 214 /* terrane-site: tests/integration/native-from-conversion/case.trn:26:13-26:30 */))
    );
    inherent = {
        let __terrane_conversion_input_0 = terrane_int_support::Int::from(42_i128);
        __terrane_raised(
            terrane_static_trn_496e686572656e7446726f6d_from(
                __terrane_conversion_input_0,
            ),

                215 /* terrane-site: tests/integration/native-from-conversion/case.trn:27:16-27:38 */,
        )
    };
    println!("{}", terrane_scalar_support::scalar_text(&inherent.0));
}
// Source: tests/integration/native-inferred-copy-view/case.trn
// Namespace: native-inferred-copy-view
fn mutable_size(value: &mut CopyView) -> terrane_int_support::Int {
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((*value).clone().size()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::CopyView::size",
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

            216 /* terrane-site: tests/integration/native-inferred-copy-view/case.trn:5:12-5:23 */,
    );
}
fn readonly_size(value: &CopyView) -> terrane_int_support::Int {
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(value.clone().size()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::CopyView::size",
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

            217 /* terrane-site: tests/integration/native-inferred-copy-view/case.trn:8:12-8:23 */,
    );
}
fn test_scenario_terrane_native_inferred_copy_view() {
    let holder: Holder;
    let mut inferred_view: terrane_query_witness::CopyView<'_>;
    let inferred: terrane_collection_support::List<terrane_query_witness::CopyView<'_>>;
    let typed: terrane_collection_support::List<terrane_query_witness::CopyView<'_>>;
    holder = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            218 /* terrane-site: tests/integration/native-inferred-copy-view/case.trn:11:14-11:26 */,
    );
    inferred_view = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&holder).copy_view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::copy_view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            219 /* terrane-site: tests/integration/native-inferred-copy-view/case.trn:12:21-12:38 */,
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&mutable_size(&mut inferred_view))
    );
    println!("{}", terrane_scalar_support::scalar_text(&readonly_size(&inferred_view)));
    inferred = terrane_collection_support::List::<
        terrane_query_witness::CopyView<'_>,
    >::new(
        vec![
            { let value : terrane_query_witness::CopyView < '_ > = __terrane_raised(| |
            -> Result < _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((&holder).copy_view()) })) { Ok(result) =>
            result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::Holder::copy_view")) }; Ok:: < _, crate
            ::TerraneForeignError > (value) } } (), 220 /* terrane-site: tests/integration/native-inferred-copy-view/case.trn:15:23-15:40 */); value }
        ],
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_input_0 =
        __terrane_raised(inferred
        .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        221 /* terrane-site: tests/integration/native-inferred-copy-view/case.trn:16:22-16:23 */)),
        222 /* terrane-site: tests/integration/native-inferred-copy-view/case.trn:16:13-16:24 */);
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(__terrane_native_input_0.size()) })) {
        Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::CopyView::size")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128)) } }
        (), 223 /* terrane-site: tests/integration/native-inferred-copy-view/case.trn:16:13-16:30 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_input_0 =
        __terrane_raised(inferred
        .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        224 /* terrane-site: tests/integration/native-inferred-copy-view/case.trn:17:22-17:23 */)),
        225 /* terrane-site: tests/integration/native-inferred-copy-view/case.trn:17:13-17:24 */);
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(__terrane_native_input_0.size()) })) {
        Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::CopyView::size")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128)) } }
        (), 226 /* terrane-site: tests/integration/native-inferred-copy-view/case.trn:17:13-17:30 */) })
    );
    typed = terrane_collection_support::List::<
        terrane_query_witness::CopyView<'_>,
    >::new(
        vec![
            { let value : terrane_query_witness::CopyView < '_ > = __terrane_raised(| |
            -> Result < _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((&holder).copy_view()) })) { Ok(result) =>
            result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::Holder::copy_view")) }; Ok:: < _, crate
            ::TerraneForeignError > (value) } } (), 227 /* terrane-site: tests/integration/native-inferred-copy-view/case.trn:18:37-18:54 */); value }
        ],
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_input_0 =
        __terrane_raised(typed
        .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        228 /* terrane-site: tests/integration/native-inferred-copy-view/case.trn:19:19-19:20 */)),
        229 /* terrane-site: tests/integration/native-inferred-copy-view/case.trn:19:13-19:21 */);
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(__terrane_native_input_0.size()) })) {
        Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::CopyView::size")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128)) } }
        (), 230 /* terrane-site: tests/integration/native-inferred-copy-view/case.trn:19:13-19:27 */) })
    );
}
// Source: tests/integration/native-loan-append-transfer/case.trn
// Namespace: native-loan-append-transfer
fn test_scenario_terrane_native_loan_append_transfer() {
    let h: Holder;
    let v: terrane_query_witness::View<'_>;
    let mut values: terrane_collection_support::List<terrane_query_witness::View<'_>>;
    let other: terrane_query_witness::View<'_>;
    let mut declared: terrane_collection_support::List<terrane_query_witness::View<'_>>;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            231 /* terrane-site: tests/integration/native-loan-append-transfer/case.trn:6:9-6:21 */,
    );
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            232 /* terrane-site: tests/integration/native-loan-append-transfer/case.trn:7:9-7:16 */,
    );
    values = terrane_collection_support::List::<
        terrane_query_witness::View<'_>,
    >::new(
        vec![
            { let value : terrane_query_witness::View < '_ > = __terrane_raised(| | ->
            Result < _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((&h).view()) })) { Ok(result) => result ?,
            Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-query-witness", "terrane_query_witness::Holder::view")) }; Ok:: < _,
            crate ::TerraneForeignError > (value) } } (), 233 /* terrane-site: tests/integration/native-loan-append-transfer/case.trn:8:21-8:28 */); value }
        ],
    );
    {
        let __terrane_collection_argument_0 = v;
        values.push_unique(__terrane_collection_argument_0);
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_receiver_index_0 =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(1_i128)),
        234 /* terrane-site: tests/integration/native-loan-append-transfer/case.trn:10:13-10:22 */);
        __terrane_raised(((__terrane_receiver_index_0 as i128) < values.length())
        .then_some(()).ok_or_else(| |
        terrane_collection_support::IndexError::from_usize(__terrane_receiver_index_0)),
        234 /* terrane-site: tests/integration/native-loan-append-transfer/case.trn:10:13-10:22 */);
        terrane_int_support::Int::from_u128(match &__terrane_raised(values
        .get(__terrane_receiver_index_0).ok_or_else(| |
        terrane_collection_support::IndexError::from_usize(__terrane_receiver_index_0)),
        234 /* terrane-site: tests/integration/native-loan-append-transfer/case.trn:10:13-10:22 */) {
        __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.size())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::View::size")), 235 /* terrane-site: tests/integration/native-loan-append-transfer/case.trn:10:13-10:28 */) } as u128)
        })
    );
    other = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            236 /* terrane-site: tests/integration/native-loan-append-transfer/case.trn:11:13-11:20 */,
    );
    declared = terrane_collection_support::List::<
        terrane_query_witness::View<'_>,
    >::new(vec![]);
    {
        let __terrane_collection_argument_0 = other;
        declared.push_unique(__terrane_collection_argument_0);
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_receiver_index_1 =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        237 /* terrane-site: tests/integration/native-loan-append-transfer/case.trn:14:13-14:24 */);
        __terrane_raised(((__terrane_receiver_index_1 as i128) < declared.length())
        .then_some(()).ok_or_else(| |
        terrane_collection_support::IndexError::from_usize(__terrane_receiver_index_1)),
        237 /* terrane-site: tests/integration/native-loan-append-transfer/case.trn:14:13-14:24 */);
        terrane_int_support::Int::from_u128(match &__terrane_raised(declared
        .get(__terrane_receiver_index_1).ok_or_else(| |
        terrane_collection_support::IndexError::from_usize(__terrane_receiver_index_1)),
        237 /* terrane-site: tests/integration/native-loan-append-transfer/case.trn:14:13-14:24 */) {
        __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.size())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::View::size")), 238 /* terrane-site: tests/integration/native-loan-append-transfer/case.trn:14:13-14:30 */) } as u128)
        })
    );
}
// Source: tests/integration/native-loan-chain-rebind-receiver/case.trn
// Namespace: native-loan-chain-rebind-receiver
pub struct TerraneNsNativeLoanChainRebindReceiverWIdentity2F6E61746976652D6C6F616E2D636861696E2D726562696E642D72656365697665720057 {
    pub inner: Option<Holder>,
    pub other: Option<Holder>,
}
impl TerraneNsNativeLoanChainRebindReceiverWIdentity2F6E61746976652D6C6F616E2D636861696E2D726562696E642D72656365697665720057 {
    pub fn terrane_construct(inner: Holder, other: Holder) -> Self {
        let mut __terrane_constructed_value = Self { inner: None, other: None };
        __terrane_constructed_value.construct(inner, other);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, inner: Holder, other: Holder) {
        {
            let __terrane_value: Holder = inner;
            self.inner = Some(__terrane_value);
        }
        {
            let __terrane_value: Holder = other;
            self.other = Some(__terrane_value);
        }
    }
}
fn test_scenario_terrane_native_loan_chain_rebind_receiver() {
    let h: Holder;
    let k: Holder;
    let mut v: terrane_query_witness::View<'_>;
    let a: terrane_query_witness::View<'_>;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            239 /* terrane-site: tests/integration/native-loan-chain-rebind-receiver/case.trn:11:9-11:21 */,
    );
    k = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            240 /* terrane-site: tests/integration/native-loan-chain-rebind-receiver/case.trn:12:9-12:21 */,
    );
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            241 /* terrane-site: tests/integration/native-loan-chain-rebind-receiver/case.trn:13:9-13:16 */,
    );
    a = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(v.chain()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::View::chain",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            242 /* terrane-site: tests/integration/native-loan-chain-rebind-receiver/case.trn:14:9-14:24 */,
    );
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&k).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            243 /* terrane-site: tests/integration/native-loan-chain-rebind-receiver/case.trn:15:9-15:16 */,
    );
    println!(
        "{}{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &a { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.size())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::View::size")), 244 /* terrane-site: tests/integration/native-loan-chain-rebind-receiver/case.trn:16:13-16:20 */) } as
        u128) }), terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &v { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.size())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::View::size")), 245 /* terrane-site: tests/integration/native-loan-chain-rebind-receiver/case.trn:16:24-16:31 */) } as
        u128) })
    );
}
// Source: tests/integration/native-loan-exclusive-branch/case.trn
// Namespace: native-loan-exclusive-branch
pub struct TerraneNsNativeLoanExclusiveBranchWIdentity2F6E61746976652D6C6F616E2D6578636C75736976652D6272616E63680057 {
    pub inner: Option<Holder>,
    pub other: Option<Holder>,
}
impl TerraneNsNativeLoanExclusiveBranchWIdentity2F6E61746976652D6C6F616E2D6578636C75736976652D6272616E63680057 {
    pub fn terrane_construct(inner: Holder, other: Holder) -> Self {
        let mut __terrane_constructed_value = Self { inner: None, other: None };
        __terrane_constructed_value.construct(inner, other);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, inner: Holder, other: Holder) {
        {
            let __terrane_value: Holder = inner;
            self.inner = Some(__terrane_value);
        }
        {
            let __terrane_value: Holder = other;
            self.other = Some(__terrane_value);
        }
    }
}
fn test_scenario_terrane_native_loan_exclusive_branch() {
    let mut w: TerraneNsNativeLoanExclusiveBranchWIdentity2F6E61746976652D6C6F616E2D6578636C75736976652D6272616E63680057;
    let v: terrane_query_witness::View<'_>;
    let c: bool;
    w = TerraneNsNativeLoanExclusiveBranchWIdentity2F6E61746976652D6C6F616E2D6578636C75736976652D6272616E63680057::terrane_construct(
        __terrane_raised(
            terrane_static_trn_486f6c646572_new(),

                246 /* terrane-site: tests/integration/native-loan-exclusive-branch/case.trn:11:22-11:34 */,
        ),
        __terrane_raised(
            terrane_static_trn_486f6c646572_new(),

                247 /* terrane-site: tests/integration/native-loan-exclusive-branch/case.trn:11:38-11:50 */,
        ),
    );
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            (&*w.inner.as_ref().expect("required field initialized"))
                                .view(),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            248 /* terrane-site: tests/integration/native-loan-exclusive-branch/case.trn:12:9-12:22 */,
    );
    c = true;
    if c {
        {
            let __terrane_value: Holder = __terrane_raised(
                terrane_static_trn_486f6c646572_new(),

                    249 /* terrane-site: tests/integration/native-loan-exclusive-branch/case.trn:15:19-15:31 */,
            );
            w.inner = Some(__terrane_value);
        }
    } else {
        println!(
            "{}", terrane_scalar_support::scalar_text(&{
            terrane_int_support::Int::from_u128(match &v { __terrane_receiver =>
            __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
            __terrane_receiver.size())).map_err(| payload | crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::View::size")), 250 /* terrane-site: tests/integration/native-loan-exclusive-branch/case.trn:17:17-17:24 */) } as
            u128) })
        );
    }
    println!("{}", terrane_scalar_support::scalar_text(&7));
}
// Source: tests/integration/native-loan-finally-copy-rebind/case.trn
// Namespace: native-loan-finally-copy-rebind
pub struct TerraneNsNativeLoanFinallyCopyRebindWIdentity2F6E61746976652D6C6F616E2D66696E616C6C792D636F70792D726562696E640057 {
    pub inner: Option<Holder>,
    pub other: Option<Holder>,
}
impl TerraneNsNativeLoanFinallyCopyRebindWIdentity2F6E61746976652D6C6F616E2D66696E616C6C792D636F70792D726562696E640057 {
    pub fn terrane_construct(inner: Holder, other: Holder) -> Self {
        let mut __terrane_constructed_value = Self { inner: None, other: None };
        __terrane_constructed_value.construct(inner, other);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, inner: Holder, other: Holder) {
        {
            let __terrane_value: Holder = inner;
            self.inner = Some(__terrane_value);
        }
        {
            let __terrane_value: Holder = other;
            self.other = Some(__terrane_value);
        }
    }
}
fn test_scenario_terrane_native_loan_finally_copy_rebind() {
    let h: Holder;
    let mut v: terrane_query_witness::CopyView<'_>;
    let mut i: terrane_int_support::Int;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            251 /* terrane-site: tests/integration/native-loan-finally-copy-rebind/case.trn:11:9-11:21 */,
    );
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).copy_view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::copy_view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            252 /* terrane-site: tests/integration/native-loan-finally-copy-rebind/case.trn:12:9-12:21 */,
    );
    i = terrane_int_support::Int::from(0_i128);
    while i < terrane_int_support::Int::from(2_i128) {
        let mut __terrane_completion_0: TerraneCompletion<()> = (|| {
            let __terrane_try_0: TerraneCompletion<()> = (|| {
                println!("{}", terrane_scalar_support::scalar_text(&1));
                TerraneCompletion::Normal
            })();
            match __terrane_try_0 {
                TerraneCompletion::Return(value) => {
                    return TerraneCompletion::Return(value);
                }
                TerraneCompletion::Break => return TerraneCompletion::Break,
                TerraneCompletion::Continue => return TerraneCompletion::Continue,
                TerraneCompletion::Normal => {}
                TerraneCompletion::Error(__terrane_error_0) => {
                    let mut __terrane_handled_0 = false;
                    if !__terrane_handled_0 {
                        return TerraneCompletion::Error(__terrane_error_0);
                    }
                }
            }
            TerraneCompletion::Normal
        })();
        let __terrane_finally_0: TerraneCompletion<()> = (|| {
            println!(
                "{}", terrane_scalar_support::scalar_text(&__terrane_raised_completion!(|
                | -> Result < _, crate ::TerraneForeignError > { { let value = match
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
                crate ::TerraneForeignError > { Ok(v.size()) })) { Ok(result) => result
                ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
                "terrane-query-witness", "terrane_query_witness::CopyView::size")) };
                Ok:: < _, crate ::TerraneForeignError >
                (terrane_int_support::Int::from_u128(value as u128)) } } (),
                253 /* terrane-site: tests/integration/native-loan-finally-copy-rebind/case.trn:18:21-18:28 */))
            );
            v = __terrane_raised_completion!(
                | | -> Result < _, crate ::TerraneForeignError > { { let value = match
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
                crate ::TerraneForeignError > { Ok((&h).copy_view()) })) { Ok(result) =>
                result ?, Err(payload) => return Err(crate
                ::__terrane_dependency_panic(payload, "terrane-query-witness",
                "terrane_query_witness::Holder::copy_view")) }; Ok:: < _, crate
                ::TerraneForeignError > (value) } } (), 254 /* terrane-site: tests/integration/native-loan-finally-copy-rebind/case.trn:19:17-19:29 */
            );
            TerraneCompletion::Normal
        })();
        match __terrane_finally_0 {
            TerraneCompletion::Normal => {}
            replacement => __terrane_completion_0 = replacement,
        }
        match __terrane_completion_0 {
            TerraneCompletion::Normal => {}
            TerraneCompletion::Return(value) => return value,
            TerraneCompletion::Error(error) => __terrane_uncaught(error),
            TerraneCompletion::Break => break,
            TerraneCompletion::Continue => {
                __terrane_generated_defect("non-continuing try produced continue")
            }
        }
        i = &i + &terrane_int_support::Int::from(1_i128);
    }
}
// Source: tests/integration/native-loan-fluent-nested-rebind/case.trn
// Namespace: native-loan-fluent-nested-rebind
fn test_scenario_terrane_native_loan_fluent_nested_rebind() {
    let h: Holder;
    let mut unrelated: Holder;
    let mut v: terrane_query_witness::View<'_>;
    let fluent: terrane_collection_support::List<terrane_query_witness::View<'_>>;
    let nested: terrane_collection_support::List<
        terrane_collection_support::List<terrane_query_witness::View<'_>>,
    >;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            255 /* terrane-site: tests/integration/native-loan-fluent-nested-rebind/case.trn:6:9-6:21 */,
    );
    unrelated = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            256 /* terrane-site: tests/integration/native-loan-fluent-nested-rebind/case.trn:7:17-7:29 */,
    );
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            257 /* terrane-site: tests/integration/native-loan-fluent-nested-rebind/case.trn:8:9-8:16 */,
    );
    fluent = terrane_collection_support::List::<
        terrane_query_witness::View<'_>,
    >::new(
        vec![
            { let value : terrane_query_witness::View < '_ > = __terrane_raised(| | ->
            Result < _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(v.chain()) })) { Ok(result) => result ?,
            Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-query-witness", "terrane_query_witness::View::chain")) }; Ok:: < _,
            crate ::TerraneForeignError > (value) } } (), 258 /* terrane-site: tests/integration/native-loan-fluent-nested-rebind/case.trn:9:21-9:29 */);
            value }
        ],
    );
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            259 /* terrane-site: tests/integration/native-loan-fluent-nested-rebind/case.trn:10:9-10:16 */,
    );
    nested = terrane_collection_support::List::<
        terrane_collection_support::List<terrane_query_witness::View<'_>>,
    >::new(
        vec![
            terrane_collection_support::List::< terrane_query_witness::View <'_
            >>::new(vec![{ let value : terrane_query_witness::View <'_ > = v; value }])
        ],
    );
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            260 /* terrane-site: tests/integration/native-loan-fluent-nested-rebind/case.trn:12:9-12:16 */,
    );
    {
        match &mut unrelated {
            __terrane_receiver => {
                __terrane_raised(
                    std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| __terrane_receiver.bump()),
                        )
                        .map_err(|payload| crate::__terrane_dependency_panic(
                            payload,
                            "terrane-query-witness",
                            "terrane_query_witness::Holder::bump",
                        )),

                        261 /* terrane-site: tests/integration/native-loan-fluent-nested-rebind/case.trn:13:5-13:20 */,
                )
            }
        }
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(fluent
        .length()))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(nested
        .length()))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &v { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.size())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::View::size")), 262 /* terrane-site: tests/integration/native-loan-fluent-nested-rebind/case.trn:16:13-16:20 */) } as
        u128) })
    );
}
// Source: tests/integration/native-loan-helper-view-origin/case.trn
// Namespace: native-loan-helper-view-origin
fn pick<'a>(
    value: terrane_query_witness::CopyView<'a>,
) -> terrane_query_witness::CopyView<'a> {
    return value;
}
fn wrap(value: CopyView) -> terrane_collection_support::List<CopyView> {
    return terrane_collection_support::List::<CopyView>::new(vec![value]);
}
fn identity(
    values: terrane_collection_support::List<CopyView>,
) -> terrane_collection_support::List<CopyView> {
    return values;
}
fn test_scenario_terrane_native_loan_helper_view_origin() {
    let mut h: Holder;
    let view: CopyView;
    let values: terrane_collection_support::List<CopyView>;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            263 /* terrane-site: tests/integration/native-loan-helper-view-origin/case.trn:15:9-15:21 */,
    );
    view = pick(
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > { Ok((&h).copy_view()) }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-query-witness",
                                    "terrane_query_witness::Holder::copy_view",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),

                264 /* terrane-site: tests/integration/native-loan-helper-view-origin/case.trn:16:19-16:31 */,
        ),
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(view.size()) })) { Ok(result) => result ?,
        Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: < _,
        crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
        u128)) } } (), 265 /* terrane-site: tests/integration/native-loan-helper-view-origin/case.trn:17:13-17:23 */))
    );
    values = identity(
        wrap(
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > { Ok((&h).copy_view()) }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-query-witness",
                                        "terrane_query_witness::Holder::copy_view",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),

                    266 /* terrane-site: tests/integration/native-loan-helper-view-origin/case.trn:18:32-18:44 */,
            ),
        ),
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_input_0 = { let
        __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        267 /* terrane-site: tests/integration/native-loan-helper-view-origin/case.trn:19:20-19:21 */);
        __terrane_raised(values.get_or_error(__terrane_index), 268 /* terrane-site: tests/integration/native-loan-helper-view-origin/case.trn:19:13-19:22 */) };
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(__terrane_native_input_0.size()) })) {
        Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::CopyView::size")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128)) } }
        (), 269 /* terrane-site: tests/integration/native-loan-helper-view-origin/case.trn:19:13-19:28 */) })
    );
    {
        match &mut h {
            __terrane_receiver => {
                __terrane_raised(
                    std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| __terrane_receiver.bump()),
                        )
                        .map_err(|payload| crate::__terrane_dependency_panic(
                            payload,
                            "terrane-query-witness",
                            "terrane_query_witness::Holder::bump",
                        )),

                        270 /* terrane-site: tests/integration/native-loan-helper-view-origin/case.trn:20:5-20:12 */,
                )
            }
        }
    };
}
// Source: tests/integration/native-loan-last-use-control/case.trn
// Namespace: native-loan-last-use-control
fn test_scenario_terrane_native_loan_last_use_control() {
    let mut h: Holder;
    let values: terrane_collection_support::List<terrane_query_witness::CopyView<'_>>;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            271 /* terrane-site: tests/integration/native-loan-last-use-control/case.trn:6:9-6:21 */,
    );
    values = terrane_collection_support::List::<
        terrane_query_witness::CopyView<'_>,
    >::new(
        vec![
            { let value : terrane_query_witness::CopyView < '_ > = __terrane_raised(| |
            -> Result < _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((&h).copy_view()) })) { Ok(result) =>
            result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::Holder::copy_view")) }; Ok:: < _, crate
            ::TerraneForeignError > (value) } } (), 272 /* terrane-site: tests/integration/native-loan-last-use-control/case.trn:7:38-7:50 */); value
            }
        ],
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_input_0 =
        __terrane_raised(values
        .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        273 /* terrane-site: tests/integration/native-loan-last-use-control/case.trn:8:20-8:21 */)),
        274 /* terrane-site: tests/integration/native-loan-last-use-control/case.trn:8:13-8:22 */);
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(__terrane_native_input_0.size()) })) {
        Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::CopyView::size")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128)) } }
        (), 275 /* terrane-site: tests/integration/native-loan-last-use-control/case.trn:8:13-8:28 */) })
    );
    {
        match &mut h {
            __terrane_receiver => {
                __terrane_raised(
                    std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| __terrane_receiver.bump()),
                        )
                        .map_err(|payload| crate::__terrane_dependency_panic(
                            payload,
                            "terrane-query-witness",
                            "terrane_query_witness::Holder::bump",
                        )),

                        276 /* terrane-site: tests/integration/native-loan-last-use-control/case.trn:9:5-9:12 */,
                )
            }
        }
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &h { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 277 /* terrane-site: tests/integration/native-loan-last-use-control/case.trn:10:13-10:25 */) } as
        u128) })
    );
}
// Source: tests/integration/native-loan-loop-live-lender/case.trn
// Namespace: native-loan-loop-live-lender
fn test_scenario_terrane_native_loan_loop_live_lender() {
    let mut h: Holder;
    let values: terrane_collection_support::List<terrane_query_witness::CopyView<'_>>;
    let mut value: terrane_query_witness::CopyView<'_>;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            278 /* terrane-site: tests/integration/native-loan-loop-live-lender/case.trn:6:9-6:21 */,
    );
    values = terrane_collection_support::List::<
        terrane_query_witness::CopyView<'_>,
    >::new(
        vec![
            { let value : terrane_query_witness::CopyView < '_ > = __terrane_raised(| |
            -> Result < _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((&h).copy_view()) })) { Ok(result) =>
            result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::Holder::copy_view")) }; Ok:: < _, crate
            ::TerraneForeignError > (value) } } (), 279 /* terrane-site: tests/integration/native-loan-loop-live-lender/case.trn:7:38-7:50 */); value
            }
        ],
    );
    let __terrane_iterable_0 = &values;
    let mut __terrane_iterator_0 = terrane_collection_support::slice_iterator(
        __terrane_iterable_0.as_slice(),
    );
    loop {
        value = match __terrane_iterator_0.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(value.size()) })) { Ok(result) => result
            ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: <
            _, crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value
            as u128)) } } (), 280 /* terrane-site: tests/integration/native-loan-loop-live-lender/case.trn:9:17-9:28 */))
        );
    }
    {
        match &mut h {
            __terrane_receiver => {
                __terrane_raised(
                    std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| __terrane_receiver.bump()),
                        )
                        .map_err(|payload| crate::__terrane_dependency_panic(
                            payload,
                            "terrane-query-witness",
                            "terrane_query_witness::Holder::bump",
                        )),

                        281 /* terrane-site: tests/integration/native-loan-loop-live-lender/case.trn:10:5-10:12 */,
                )
            }
        }
    };
}
// Source: tests/integration/native-loan-loop-refreshed/case.trn
// Namespace: native-loan-loop-refreshed
pub struct TerraneNsNativeLoanLoopRefreshedWIdentity2F6E61746976652D6C6F616E2D6C6F6F702D7265667265736865640057 {
    pub inner: Option<Holder>,
    pub other: Option<Holder>,
}
impl TerraneNsNativeLoanLoopRefreshedWIdentity2F6E61746976652D6C6F616E2D6C6F6F702D7265667265736865640057 {
    pub fn terrane_construct(inner: Holder, other: Holder) -> Self {
        let mut __terrane_constructed_value = Self { inner: None, other: None };
        __terrane_constructed_value.construct(inner, other);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, inner: Holder, other: Holder) {
        {
            let __terrane_value: Holder = inner;
            self.inner = Some(__terrane_value);
        }
        {
            let __terrane_value: Holder = other;
            self.other = Some(__terrane_value);
        }
    }
}
fn test_scenario_terrane_native_loan_loop_refreshed() {
    let mut w: TerraneNsNativeLoanLoopRefreshedWIdentity2F6E61746976652D6C6F616E2D6C6F6F702D7265667265736865640057;
    let mut i: terrane_int_support::Int;
    let mut v: terrane_query_witness::View<'_>;
    w = TerraneNsNativeLoanLoopRefreshedWIdentity2F6E61746976652D6C6F616E2D6C6F6F702D7265667265736865640057::terrane_construct(
        __terrane_raised(
            terrane_static_trn_486f6c646572_new(),

                282 /* terrane-site: tests/integration/native-loan-loop-refreshed/case.trn:11:22-11:34 */,
        ),
        __terrane_raised(
            terrane_static_trn_486f6c646572_new(),

                283 /* terrane-site: tests/integration/native-loan-loop-refreshed/case.trn:11:38-11:50 */,
        ),
    );
    i = terrane_int_support::Int::from(0_i128);
    while i < terrane_int_support::Int::from(2_i128) {
        v = __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok(
                                (&*w.inner.as_ref().expect("required field initialized"))
                                    .view(),
                            )
                        }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-query-witness",
                                    "terrane_query_witness::Holder::view",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),

                284 /* terrane-site: tests/integration/native-loan-loop-refreshed/case.trn:14:13-14:26 */,
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{
            terrane_int_support::Int::from_u128(match &v { __terrane_receiver =>
            __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
            __terrane_receiver.size())).map_err(| payload | crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::View::size")), 285 /* terrane-site: tests/integration/native-loan-loop-refreshed/case.trn:15:17-15:24 */) } as
            u128) })
        );
        {
            let __terrane_value: Holder = __terrane_raised(
                terrane_static_trn_486f6c646572_new(),

                    286 /* terrane-site: tests/integration/native-loan-loop-refreshed/case.trn:16:19-16:31 */,
            );
            w.inner = Some(__terrane_value);
        }
        i = &i + &terrane_int_support::Int::from(1_i128);
    }
}
// Source: tests/integration/native-loan-map-set-lender/case.trn
// Namespace: native-loan-map-set-lender
fn test_scenario_terrane_native_loan_map_set_lender() {
    let mut h: Holder;
    let mut values: terrane_collection_support::Map<
        String,
        terrane_query_witness::CopyView<'_>,
    >;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            287 /* terrane-site: tests/integration/native-loan-map-set-lender/case.trn:6:9-6:21 */,
    );
    values = terrane_collection_support::Map::<
        String,
        terrane_query_witness::CopyView<'_>,
    >::new(vec![]);
    {
        let __terrane_collection_argument_0 = String::from("view");
        let __terrane_collection_argument_1 = __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > { Ok((&h).copy_view()) }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-query-witness",
                                    "terrane_query_witness::Holder::copy_view",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),

                288 /* terrane-site: tests/integration/native-loan-map-set-lender/case.trn:8:26-8:38 */,
        );
        values.set(__terrane_collection_argument_0, __terrane_collection_argument_1);
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_input_0 = { let
        __terrane_key = &String::from("view"); __terrane_raised(values
        .get_or_error(__terrane_key), 289 /* terrane-site: tests/integration/native-loan-map-set-lender/case.trn:9:13-9:27 */) };
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(__terrane_native_input_0.size()) })) {
        Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::CopyView::size")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128)) } }
        (), 290 /* terrane-site: tests/integration/native-loan-map-set-lender/case.trn:9:13-9:33 */) })
    );
    {
        match &mut h {
            __terrane_receiver => {
                __terrane_raised(
                    std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| __terrane_receiver.bump()),
                        )
                        .map_err(|payload| crate::__terrane_dependency_panic(
                            payload,
                            "terrane-query-witness",
                            "terrane_query_witness::Holder::bump",
                        )),

                        291 /* terrane-site: tests/integration/native-loan-map-set-lender/case.trn:10:5-10:12 */,
                )
            }
        }
    };
}
// Source: tests/integration/native-loan-owned-observation/case.trn
// Namespace: native-loan-owned-observation
pub struct TerraneNsNativeLoanOwnedObservationWIdentity2F6E61746976652D6C6F616E2D6F776E65642D6F62736572766174696F6E0057 {
    pub inner: Option<Holder>,
    pub other: Option<Holder>,
}
impl TerraneNsNativeLoanOwnedObservationWIdentity2F6E61746976652D6C6F616E2D6F776E65642D6F62736572766174696F6E0057 {
    pub fn terrane_construct(inner: Holder, other: Holder) -> Self {
        let mut __terrane_constructed_value = Self { inner: None, other: None };
        __terrane_constructed_value.construct(inner, other);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, inner: Holder, other: Holder) {
        {
            let __terrane_value: Holder = inner;
            self.inner = Some(__terrane_value);
        }
        {
            let __terrane_value: Holder = other;
            self.other = Some(__terrane_value);
        }
    }
}
fn test_scenario_terrane_native_loan_owned_observation() {
    let mut h: Holder;
    let v: terrane_query_witness::View<'_>;
    let observed: terrane_int_support::Int;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            292 /* terrane-site: tests/integration/native-loan-owned-observation/case.trn:11:9-11:21 */,
    );
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            293 /* terrane-site: tests/integration/native-loan-owned-observation/case.trn:12:9-12:16 */,
    );
    observed = {
        terrane_int_support::Int::from_u128(
            match &v {
                __terrane_receiver => {
                    __terrane_raised(
                        std::panic::catch_unwind(
                                std::panic::AssertUnwindSafe(|| __terrane_receiver.size()),
                            )
                            .map_err(|payload| crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::View::size",
                            )),

                            294 /* terrane-site: tests/integration/native-loan-owned-observation/case.trn:13:16-13:23 */,
                    )
                }
            } as u128,
        )
    };
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            295 /* terrane-site: tests/integration/native-loan-owned-observation/case.trn:14:9-14:21 */,
    );
    println!("{}", terrane_scalar_support::scalar_text(&observed));
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &h { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 296 /* terrane-site: tests/integration/native-loan-owned-observation/case.trn:16:13-16:25 */) } as
        u128) })
    );
}
// Source: tests/integration/native-loan-predicate-last-use/case.trn
// Namespace: native-loan-predicate-last-use
pub struct TerraneNsNativeLoanPredicateLastUseWIdentity2F6E61746976652D6C6F616E2D7072656469636174652D6C6173742D7573650057 {
    pub inner: Option<Holder>,
    pub other: Option<Holder>,
}
impl TerraneNsNativeLoanPredicateLastUseWIdentity2F6E61746976652D6C6F616E2D7072656469636174652D6C6173742D7573650057 {
    pub fn terrane_construct(inner: Holder, other: Holder) -> Self {
        let mut __terrane_constructed_value = Self { inner: None, other: None };
        __terrane_constructed_value.construct(inner, other);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, inner: Holder, other: Holder) {
        {
            let __terrane_value: Holder = inner;
            self.inner = Some(__terrane_value);
        }
        {
            let __terrane_value: Holder = other;
            self.other = Some(__terrane_value);
        }
    }
}
fn test_scenario_terrane_native_loan_predicate_last_use() {
    let mut w: TerraneNsNativeLoanPredicateLastUseWIdentity2F6E61746976652D6C6F616E2D7072656469636174652D6C6173742D7573650057;
    let v: terrane_query_witness::View<'_>;
    w = TerraneNsNativeLoanPredicateLastUseWIdentity2F6E61746976652D6C6F616E2D7072656469636174652D6C6173742D7573650057::terrane_construct(
        __terrane_raised(
            terrane_static_trn_486f6c646572_new(),

                297 /* terrane-site: tests/integration/native-loan-predicate-last-use/case.trn:11:22-11:34 */,
        ),
        __terrane_raised(
            terrane_static_trn_486f6c646572_new(),

                298 /* terrane-site: tests/integration/native-loan-predicate-last-use/case.trn:11:38-11:50 */,
        ),
    );
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            (&*w.inner.as_ref().expect("required field initialized"))
                                .view(),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            299 /* terrane-site: tests/integration/native-loan-predicate-last-use/case.trn:12:9-12:22 */,
    );
    if {
        terrane_int_support::Int::from_u128(
            match &v {
                __terrane_receiver => {
                    __terrane_raised(
                        std::panic::catch_unwind(
                                std::panic::AssertUnwindSafe(|| __terrane_receiver.size()),
                            )
                            .map_err(|payload| crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::View::size",
                            )),

                            300 /* terrane-site: tests/integration/native-loan-predicate-last-use/case.trn:14:15-14:22 */,
                    )
                }
            } as u128,
        )
    } > terrane_int_support::Int::from(100_i128)
    {
        {
            let __terrane_value: Holder = __terrane_raised(
                terrane_static_trn_486f6c646572_new(),

                    301 /* terrane-site: tests/integration/native-loan-predicate-last-use/case.trn:15:23-15:35 */,
            );
            w.inner = Some(__terrane_value);
        }
    } else {
        println!("{}", terrane_scalar_support::scalar_text(&8));
    }
}
// Source: tests/integration/native-loan-predicate-switch/case.trn
// Namespace: native-loan-predicate-switch
pub struct TerraneNsNativeLoanPredicateSwitchWIdentity2F6E61746976652D6C6F616E2D7072656469636174652D7377697463680057 {
    pub inner: Option<Holder>,
    pub other: Option<Holder>,
}
impl TerraneNsNativeLoanPredicateSwitchWIdentity2F6E61746976652D6C6F616E2D7072656469636174652D7377697463680057 {
    pub fn terrane_construct(inner: Holder, other: Holder) -> Self {
        let mut __terrane_constructed_value = Self { inner: None, other: None };
        __terrane_constructed_value.construct(inner, other);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, inner: Holder, other: Holder) {
        {
            let __terrane_value: Holder = inner;
            self.inner = Some(__terrane_value);
        }
        {
            let __terrane_value: Holder = other;
            self.other = Some(__terrane_value);
        }
    }
}
fn test_scenario_terrane_native_loan_predicate_switch() {
    let mut w: TerraneNsNativeLoanPredicateSwitchWIdentity2F6E61746976652D6C6F616E2D7072656469636174652D7377697463680057;
    let v: terrane_query_witness::View<'_>;
    let i: i64;
    w = TerraneNsNativeLoanPredicateSwitchWIdentity2F6E61746976652D6C6F616E2D7072656469636174652D7377697463680057::terrane_construct(
        __terrane_raised(
            terrane_static_trn_486f6c646572_new(),

                302 /* terrane-site: tests/integration/native-loan-predicate-switch/case.trn:11:22-11:34 */,
        ),
        __terrane_raised(
            terrane_static_trn_486f6c646572_new(),

                303 /* terrane-site: tests/integration/native-loan-predicate-switch/case.trn:11:38-11:50 */,
        ),
    );
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            (&*w.inner.as_ref().expect("required field initialized"))
                                .view(),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            304 /* terrane-site: tests/integration/native-loan-predicate-switch/case.trn:12:9-12:22 */,
    );
    i = 1;
    if i == 0 {
        {
            let __terrane_value: Holder = __terrane_raised(
                terrane_static_trn_486f6c646572_new(),

                    305 /* terrane-site: tests/integration/native-loan-predicate-switch/case.trn:16:23-16:35 */,
            );
            w.inner = Some(__terrane_value);
        }
    } else {
        println!(
            "{}", terrane_scalar_support::scalar_text(&{
            terrane_int_support::Int::from_u128(match &v { __terrane_receiver =>
            __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
            __terrane_receiver.size())).map_err(| payload | crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::View::size")), 306 /* terrane-site: tests/integration/native-loan-predicate-switch/case.trn:18:21-18:28 */) } as
            u128) })
        );
    }
    println!("{}", terrane_scalar_support::scalar_text(&7));
}
// Source: tests/integration/native-loan-predicate-three-arms/case.trn
// Namespace: native-loan-predicate-three-arms
pub struct TerraneNsNativeLoanPredicateThreeArmsWIdentity2F6E61746976652D6C6F616E2D7072656469636174652D74687265652D61726D730057 {
    pub inner: Option<Holder>,
    pub other: Option<Holder>,
}
impl TerraneNsNativeLoanPredicateThreeArmsWIdentity2F6E61746976652D6C6F616E2D7072656469636174652D74687265652D61726D730057 {
    pub fn terrane_construct(inner: Holder, other: Holder) -> Self {
        let mut __terrane_constructed_value = Self { inner: None, other: None };
        __terrane_constructed_value.construct(inner, other);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, inner: Holder, other: Holder) {
        {
            let __terrane_value: Holder = inner;
            self.inner = Some(__terrane_value);
        }
        {
            let __terrane_value: Holder = other;
            self.other = Some(__terrane_value);
        }
    }
}
fn test_scenario_terrane_native_loan_predicate_three_arms() {
    let mut w: TerraneNsNativeLoanPredicateThreeArmsWIdentity2F6E61746976652D6C6F616E2D7072656469636174652D74687265652D61726D730057;
    let v: terrane_query_witness::View<'_>;
    let i: i64;
    w = TerraneNsNativeLoanPredicateThreeArmsWIdentity2F6E61746976652D6C6F616E2D7072656469636174652D74687265652D61726D730057::terrane_construct(
        __terrane_raised(
            terrane_static_trn_486f6c646572_new(),

                307 /* terrane-site: tests/integration/native-loan-predicate-three-arms/case.trn:11:22-11:34 */,
        ),
        __terrane_raised(
            terrane_static_trn_486f6c646572_new(),

                308 /* terrane-site: tests/integration/native-loan-predicate-three-arms/case.trn:11:38-11:50 */,
        ),
    );
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            (&*w.inner.as_ref().expect("required field initialized"))
                                .view(),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            309 /* terrane-site: tests/integration/native-loan-predicate-three-arms/case.trn:12:9-12:22 */,
    );
    i = 2;
    if i == 0 {
        {
            let __terrane_value: Holder = __terrane_raised(
                terrane_static_trn_486f6c646572_new(),

                    310 /* terrane-site: tests/integration/native-loan-predicate-three-arms/case.trn:16:23-16:35 */,
            );
            w.inner = Some(__terrane_value);
        }
    } else if i == 1 {
        println!("{}", terrane_scalar_support::scalar_text(&7));
    } else {
        println!(
            "{}", terrane_scalar_support::scalar_text(&{
            terrane_int_support::Int::from_u128(match &v { __terrane_receiver =>
            __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
            __terrane_receiver.size())).map_err(| payload | crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::View::size")), 311 /* terrane-site: tests/integration/native-loan-predicate-three-arms/case.trn:20:21-20:28 */) }
            as u128) })
        );
    }
}
// Source: tests/integration/native-loan-rebound-alias-chain/case.trn
// Namespace: native-loan-rebound-alias-chain
pub struct TerraneNsNativeLoanReboundAliasChainWIdentity2F6E61746976652D6C6F616E2D7265626F756E642D616C6961732D636861696E0057 {
    pub inner: Option<Holder>,
    pub other: Option<Holder>,
}
impl TerraneNsNativeLoanReboundAliasChainWIdentity2F6E61746976652D6C6F616E2D7265626F756E642D616C6961732D636861696E0057 {
    pub fn terrane_construct(inner: Holder, other: Holder) -> Self {
        let mut __terrane_constructed_value = Self { inner: None, other: None };
        __terrane_constructed_value.construct(inner, other);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, inner: Holder, other: Holder) {
        {
            let __terrane_value: Holder = inner;
            self.inner = Some(__terrane_value);
        }
        {
            let __terrane_value: Holder = other;
            self.other = Some(__terrane_value);
        }
    }
}
fn test_scenario_terrane_native_loan_rebound_alias_chain() {
    let mut h: Holder;
    let k: Holder;
    let mut v: terrane_query_witness::View<'_>;
    let a: terrane_query_witness::View<'_>;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            312 /* terrane-site: tests/integration/native-loan-rebound-alias-chain/case.trn:11:9-11:21 */,
    );
    k = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            313 /* terrane-site: tests/integration/native-loan-rebound-alias-chain/case.trn:12:9-12:21 */,
    );
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            314 /* terrane-site: tests/integration/native-loan-rebound-alias-chain/case.trn:13:9-13:16 */,
    );
    let _ = &v;
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&k).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            315 /* terrane-site: tests/integration/native-loan-rebound-alias-chain/case.trn:14:9-14:16 */,
    );
    a = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(v.chain()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::View::chain",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            316 /* terrane-site: tests/integration/native-loan-rebound-alias-chain/case.trn:15:9-15:24 */,
    );
    {
        match &mut h {
            __terrane_receiver => {
                __terrane_raised(
                    std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| __terrane_receiver.bump()),
                        )
                        .map_err(|payload| crate::__terrane_dependency_panic(
                            payload,
                            "terrane-query-witness",
                            "terrane_query_witness::Holder::bump",
                        )),

                        317 /* terrane-site: tests/integration/native-loan-rebound-alias-chain/case.trn:16:5-16:12 */,
                )
            }
        }
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &a { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.size())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::View::size")), 318 /* terrane-site: tests/integration/native-loan-rebound-alias-chain/case.trn:17:13-17:20 */) } as
        u128) })
    );
}
// Source: tests/integration/native-loan-rebound-other/case.trn
// Namespace: native-loan-rebound-other
pub struct TerraneNsNativeLoanReboundOtherWIdentity2F6E61746976652D6C6F616E2D7265626F756E642D6F746865720057 {
    pub inner: Option<Holder>,
    pub other: Option<Holder>,
}
impl TerraneNsNativeLoanReboundOtherWIdentity2F6E61746976652D6C6F616E2D7265626F756E642D6F746865720057 {
    pub fn terrane_construct(inner: Holder, other: Holder) -> Self {
        let mut __terrane_constructed_value = Self { inner: None, other: None };
        __terrane_constructed_value.construct(inner, other);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, inner: Holder, other: Holder) {
        {
            let __terrane_value: Holder = inner;
            self.inner = Some(__terrane_value);
        }
        {
            let __terrane_value: Holder = other;
            self.other = Some(__terrane_value);
        }
    }
}
fn test_scenario_terrane_native_loan_rebound_other() {
    let mut w: TerraneNsNativeLoanReboundOtherWIdentity2F6E61746976652D6C6F616E2D7265626F756E642D6F746865720057;
    let mut v: terrane_query_witness::View<'_>;
    w = TerraneNsNativeLoanReboundOtherWIdentity2F6E61746976652D6C6F616E2D7265626F756E642D6F746865720057::terrane_construct(
        __terrane_raised(
            terrane_static_trn_486f6c646572_new(),

                319 /* terrane-site: tests/integration/native-loan-rebound-other/case.trn:11:22-11:34 */,
        ),
        __terrane_raised(
            terrane_static_trn_486f6c646572_new(),

                320 /* terrane-site: tests/integration/native-loan-rebound-other/case.trn:11:38-11:50 */,
        ),
    );
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            (&*w.inner.as_ref().expect("required field initialized"))
                                .view(),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            321 /* terrane-site: tests/integration/native-loan-rebound-other/case.trn:12:9-12:22 */,
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &v { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.size())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::View::size")), 322 /* terrane-site: tests/integration/native-loan-rebound-other/case.trn:13:13-13:20 */) } as u128)
        })
    );
    {
        let __terrane_value: Holder = __terrane_raised(
            terrane_static_trn_486f6c646572_new(),

                323 /* terrane-site: tests/integration/native-loan-rebound-other/case.trn:14:15-14:27 */,
        );
        w.inner = Some(__terrane_value);
    }
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            (&*w.other.as_ref().expect("required field initialized"))
                                .view(),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            324 /* terrane-site: tests/integration/native-loan-rebound-other/case.trn:15:9-15:22 */,
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &v { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.size())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::View::size")), 325 /* terrane-site: tests/integration/native-loan-rebound-other/case.trn:16:13-16:20 */) } as u128)
        })
    );
}
// Source: tests/integration/native-loan-rebound-same/case.trn
// Namespace: native-loan-rebound-same
pub struct TerraneNsNativeLoanReboundSameWIdentity2F6E61746976652D6C6F616E2D7265626F756E642D73616D650057 {
    pub inner: Option<Holder>,
    pub other: Option<Holder>,
}
impl TerraneNsNativeLoanReboundSameWIdentity2F6E61746976652D6C6F616E2D7265626F756E642D73616D650057 {
    pub fn terrane_construct(inner: Holder, other: Holder) -> Self {
        let mut __terrane_constructed_value = Self { inner: None, other: None };
        __terrane_constructed_value.construct(inner, other);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, inner: Holder, other: Holder) {
        {
            let __terrane_value: Holder = inner;
            self.inner = Some(__terrane_value);
        }
        {
            let __terrane_value: Holder = other;
            self.other = Some(__terrane_value);
        }
    }
}
fn test_scenario_terrane_native_loan_rebound_same() {
    let mut w: TerraneNsNativeLoanReboundSameWIdentity2F6E61746976652D6C6F616E2D7265626F756E642D73616D650057;
    let mut v: terrane_query_witness::View<'_>;
    w = TerraneNsNativeLoanReboundSameWIdentity2F6E61746976652D6C6F616E2D7265626F756E642D73616D650057::terrane_construct(
        __terrane_raised(
            terrane_static_trn_486f6c646572_new(),

                326 /* terrane-site: tests/integration/native-loan-rebound-same/case.trn:11:22-11:34 */,
        ),
        __terrane_raised(
            terrane_static_trn_486f6c646572_new(),

                327 /* terrane-site: tests/integration/native-loan-rebound-same/case.trn:11:38-11:50 */,
        ),
    );
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            (&*w.inner.as_ref().expect("required field initialized"))
                                .view(),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            328 /* terrane-site: tests/integration/native-loan-rebound-same/case.trn:12:9-12:22 */,
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &v { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.size())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::View::size")), 329 /* terrane-site: tests/integration/native-loan-rebound-same/case.trn:13:13-13:20 */) } as u128) })
    );
    {
        let __terrane_value: Holder = __terrane_raised(
            terrane_static_trn_486f6c646572_new(),

                330 /* terrane-site: tests/integration/native-loan-rebound-same/case.trn:14:15-14:27 */,
        );
        w.inner = Some(__terrane_value);
    }
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            (&*w.inner.as_ref().expect("required field initialized"))
                                .view(),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            331 /* terrane-site: tests/integration/native-loan-rebound-same/case.trn:15:9-15:22 */,
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &v { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.size())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::View::size")), 332 /* terrane-site: tests/integration/native-loan-rebound-same/case.trn:16:13-16:20 */) } as u128) })
    );
}
// Source: tests/integration/native-loan-return-branch/case.trn
// Namespace: native-loan-return-branch
pub struct TerraneNsNativeLoanReturnBranchWIdentity2F6E61746976652D6C6F616E2D72657475726E2D6272616E63680057 {
    pub inner: Option<Holder>,
    pub other: Option<Holder>,
}
impl TerraneNsNativeLoanReturnBranchWIdentity2F6E61746976652D6C6F616E2D72657475726E2D6272616E63680057 {
    pub fn terrane_construct(inner: Holder, other: Holder) -> Self {
        let mut __terrane_constructed_value = Self { inner: None, other: None };
        __terrane_constructed_value.construct(inner, other);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, inner: Holder, other: Holder) {
        {
            let __terrane_value: Holder = inner;
            self.inner = Some(__terrane_value);
        }
        {
            let __terrane_value: Holder = other;
            self.other = Some(__terrane_value);
        }
    }
}
fn test_scenario_terrane_native_loan_return_branch() {
    let mut w: TerraneNsNativeLoanReturnBranchWIdentity2F6E61746976652D6C6F616E2D72657475726E2D6272616E63680057;
    let v: terrane_query_witness::View<'_>;
    let c: bool;
    w = TerraneNsNativeLoanReturnBranchWIdentity2F6E61746976652D6C6F616E2D72657475726E2D6272616E63680057::terrane_construct(
        __terrane_raised(
            terrane_static_trn_486f6c646572_new(),

                333 /* terrane-site: tests/integration/native-loan-return-branch/case.trn:11:22-11:34 */,
        ),
        __terrane_raised(
            terrane_static_trn_486f6c646572_new(),

                334 /* terrane-site: tests/integration/native-loan-return-branch/case.trn:11:38-11:50 */,
        ),
    );
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            (&*w.inner.as_ref().expect("required field initialized"))
                                .view(),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            335 /* terrane-site: tests/integration/native-loan-return-branch/case.trn:12:9-12:22 */,
    );
    c = false;
    if c {
        {
            let __terrane_value: Holder = __terrane_raised(
                terrane_static_trn_486f6c646572_new(),

                    336 /* terrane-site: tests/integration/native-loan-return-branch/case.trn:15:19-15:31 */,
            );
            w.inner = Some(__terrane_value);
        }
        return ();
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &v { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.size())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::View::size")), 337 /* terrane-site: tests/integration/native-loan-return-branch/case.trn:17:13-17:20 */) } as u128)
        })
    );
}
// Source: tests/integration/native-loan-storage-alias-last-use/case.trn
// Namespace: native-loan-storage-alias-last-use
fn test_scenario_terrane_native_loan_storage_alias_last_use() {
    let h: Holder;
    let mut k: Holder;
    let mut v: terrane_query_witness::View<'_>;
    let a: terrane_query_witness::View<'_>;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            338 /* terrane-site: tests/integration/native-loan-storage-alias-last-use/case.trn:4:9-4:21 */,
    );
    k = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            339 /* terrane-site: tests/integration/native-loan-storage-alias-last-use/case.trn:5:9-5:21 */,
    );
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            340 /* terrane-site: tests/integration/native-loan-storage-alias-last-use/case.trn:6:9-6:16 */,
    );
    a = v;
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&k).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            341 /* terrane-site: tests/integration/native-loan-storage-alias-last-use/case.trn:8:9-8:16 */,
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &v { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.size())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::View::size")), 342 /* terrane-site: tests/integration/native-loan-storage-alias-last-use/case.trn:9:13-9:20 */) } as
        u128) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &a { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.size())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::View::size")), 343 /* terrane-site: tests/integration/native-loan-storage-alias-last-use/case.trn:10:13-10:20 */) }
        as u128) })
    );
    {
        match &mut k {
            __terrane_receiver => {
                __terrane_raised(
                    std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| __terrane_receiver.bump()),
                        )
                        .map_err(|payload| crate::__terrane_dependency_panic(
                            payload,
                            "terrane-query-witness",
                            "terrane_query_witness::Holder::bump",
                        )),

                        344 /* terrane-site: tests/integration/native-loan-storage-alias-last-use/case.trn:11:5-11:12 */,
                )
            }
        }
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &k { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 345 /* terrane-site: tests/integration/native-loan-storage-alias-last-use/case.trn:12:13-12:25 */) }
        as u128) })
    );
}
// Source: tests/integration/native-loan-try-finally-last-use/case.trn
// Namespace: native-loan-try-finally-last-use
pub struct TerraneNsNativeLoanTryFinallyLastUseWIdentity2F6E61746976652D6C6F616E2D7472792D66696E616C6C792D6C6173742D7573650057 {
    pub inner: Option<Holder>,
    pub other: Option<Holder>,
}
impl TerraneNsNativeLoanTryFinallyLastUseWIdentity2F6E61746976652D6C6F616E2D7472792D66696E616C6C792D6C6173742D7573650057 {
    pub fn terrane_construct(inner: Holder, other: Holder) -> Self {
        let mut __terrane_constructed_value = Self { inner: None, other: None };
        __terrane_constructed_value.construct(inner, other);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, inner: Holder, other: Holder) {
        {
            let __terrane_value: Holder = inner;
            self.inner = Some(__terrane_value);
        }
        {
            let __terrane_value: Holder = other;
            self.other = Some(__terrane_value);
        }
    }
}
fn test_scenario_terrane_native_loan_try_finally_last_use() {
    let mut h: Holder;
    let v: terrane_query_witness::View<'_>;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            346 /* terrane-site: tests/integration/native-loan-try-finally-last-use/case.trn:11:9-11:21 */,
    );
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            347 /* terrane-site: tests/integration/native-loan-try-finally-last-use/case.trn:12:9-12:16 */,
    );
    let mut __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            println!(
                "{}", terrane_scalar_support::scalar_text(&{
                terrane_int_support::Int::from_u128(match &v { __terrane_receiver =>
                __terrane_raised_completion!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(||
                __terrane_receiver.size())).map_err(| payload | crate
                ::__terrane_dependency_panic(payload, "terrane-query-witness",
                "terrane_query_witness::View::size")), 348 /* terrane-site: tests/integration/native-loan-try-finally-last-use/case.trn:14:17-14:24 */)
                } as u128) })
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0 {
                    return TerraneCompletion::Error(__terrane_error_0);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    let __terrane_finally_0: TerraneCompletion<()> = (|| {
        {
            match &mut h {
                __terrane_receiver => {
                    __terrane_raised_completion!(
                        std::panic::catch_unwind(std::panic::AssertUnwindSafe(||
                        __terrane_receiver.bump())).map_err(| payload | crate
                        ::__terrane_dependency_panic(payload, "terrane-query-witness",
                        "terrane_query_witness::Holder::bump")), 349 /* terrane-site: tests/integration/native-loan-try-finally-last-use/case.trn:16:9-16:16 */
                    )
                }
            }
        };
        TerraneCompletion::Normal
    })();
    match __terrane_finally_0 {
        TerraneCompletion::Normal => {}
        replacement => __terrane_completion_0 = replacement,
    }
    match __terrane_completion_0 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &h { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 350 /* terrane-site: tests/integration/native-loan-try-finally-last-use/case.trn:17:13-17:25 */) } as
        u128) })
    );
}
// Source: tests/integration/native-loan-try-local/case.trn
// Namespace: native-loan-try-local
pub struct TerraneNsNativeLoanTryLocalWIdentity2F6E61746976652D6C6F616E2D7472792D6C6F63616C0057 {
    pub inner: Option<Holder>,
    pub other: Option<Holder>,
}
impl TerraneNsNativeLoanTryLocalWIdentity2F6E61746976652D6C6F616E2D7472792D6C6F63616C0057 {
    pub fn terrane_construct(inner: Holder, other: Holder) -> Self {
        let mut __terrane_constructed_value = Self { inner: None, other: None };
        __terrane_constructed_value.construct(inner, other);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, inner: Holder, other: Holder) {
        {
            let __terrane_value: Holder = inner;
            self.inner = Some(__terrane_value);
        }
        {
            let __terrane_value: Holder = other;
            self.other = Some(__terrane_value);
        }
    }
}
fn test_scenario_terrane_native_loan_try_local() {
    let h: Holder;
    let mut v: Option<terrane_query_witness::View<'_>> = None;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            351 /* terrane-site: tests/integration/native-loan-try-local/case.trn:11:9-11:21 */,
    );
    let __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            let _ = v
                .insert(
                    __terrane_raised_completion!(
                        | | -> Result < _, crate ::TerraneForeignError > { { let value =
                        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
                        -> Result < _, crate ::TerraneForeignError > { Ok((&h).view())
                        })) { Ok(result) => result ?, Err(payload) => return Err(crate
                        ::__terrane_dependency_panic(payload, "terrane-query-witness",
                        "terrane_query_witness::Holder::view")) }; Ok:: < _, crate
                        ::TerraneForeignError > (value) } } (), 352 /* terrane-site: tests/integration/native-loan-try-local/case.trn:13:13-13:20 */
                    ),
                );
            println!(
                "{}", terrane_scalar_support::scalar_text(&{
                terrane_int_support::Int::from_u128(match &v.as_ref()
                .expect("flow-proven available binding") { __terrane_receiver =>
                __terrane_raised_completion!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(||
                __terrane_receiver.size())).map_err(| payload | crate
                ::__terrane_dependency_panic(payload, "terrane-query-witness",
                "terrane_query_witness::View::size")), 353 /* terrane-site: tests/integration/native-loan-try-local/case.trn:14:17-14:24 */) } as
                u128) })
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0 {
                    __terrane_handled_0 = true;
                    println!(
                        "{}", terrane_scalar_support::scalar_text(&{
                        terrane_int_support::Int::from_u128(match &h { __terrane_receiver
                        =>
                        __terrane_raised_completion!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(||
                        __terrane_receiver.label_len())).map_err(| payload | crate
                        ::__terrane_dependency_panic(payload, "terrane-query-witness",
                        "terrane_query_witness::Holder::label_len")),
                        354 /* terrane-site: tests/integration/native-loan-try-local/case.trn:16:17-16:29 */)
                        } as u128) })
                    );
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
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &h { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 355 /* terrane-site: tests/integration/native-loan-try-local/case.trn:17:13-17:25 */) } as u128) })
    );
}
// Source: tests/integration/native-loan-whole-last-use/case.trn
// Namespace: native-loan-whole-last-use
pub struct TerraneNsNativeLoanWholeLastUseWIdentity2F6E61746976652D6C6F616E2D77686F6C652D6C6173742D7573650057 {
    pub inner: Option<Holder>,
    pub other: Option<Holder>,
}
impl TerraneNsNativeLoanWholeLastUseWIdentity2F6E61746976652D6C6F616E2D77686F6C652D6C6173742D7573650057 {
    pub fn terrane_construct(inner: Holder, other: Holder) -> Self {
        let mut __terrane_constructed_value = Self { inner: None, other: None };
        __terrane_constructed_value.construct(inner, other);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, inner: Holder, other: Holder) {
        {
            let __terrane_value: Holder = inner;
            self.inner = Some(__terrane_value);
        }
        {
            let __terrane_value: Holder = other;
            self.other = Some(__terrane_value);
        }
    }
}
fn test_scenario_terrane_native_loan_whole_last_use() {
    let mut h: Holder;
    let v: terrane_query_witness::View<'_>;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            356 /* terrane-site: tests/integration/native-loan-whole-last-use/case.trn:11:9-11:21 */,
    );
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            357 /* terrane-site: tests/integration/native-loan-whole-last-use/case.trn:12:9-12:16 */,
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &v { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.size())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::View::size")), 358 /* terrane-site: tests/integration/native-loan-whole-last-use/case.trn:13:13-13:20 */) } as u128)
        })
    );
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            359 /* terrane-site: tests/integration/native-loan-whole-last-use/case.trn:14:9-14:21 */,
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &h { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 360 /* terrane-site: tests/integration/native-loan-whole-last-use/case.trn:15:13-15:25 */) } as u128)
        })
    );
}
// Source: tests/integration/native-loan-whole-move-last-use/case.trn
// Namespace: native-loan-whole-move-last-use
pub struct TerraneNsNativeLoanWholeMoveLastUseWIdentity2F6E61746976652D6C6F616E2D77686F6C652D6D6F76652D6C6173742D7573650057 {
    pub inner: Option<Holder>,
    pub other: Option<Holder>,
}
impl TerraneNsNativeLoanWholeMoveLastUseWIdentity2F6E61746976652D6C6F616E2D77686F6C652D6D6F76652D6C6173742D7573650057 {
    pub fn terrane_construct(inner: Holder, other: Holder) -> Self {
        let mut __terrane_constructed_value = Self { inner: None, other: None };
        __terrane_constructed_value.construct(inner, other);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, inner: Holder, other: Holder) {
        {
            let __terrane_value: Holder = inner;
            self.inner = Some(__terrane_value);
        }
        {
            let __terrane_value: Holder = other;
            self.other = Some(__terrane_value);
        }
    }
}
fn test_scenario_terrane_native_loan_whole_move_last_use() {
    let h: Holder;
    let v: terrane_query_witness::View<'_>;
    let moved: Holder;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            361 /* terrane-site: tests/integration/native-loan-whole-move-last-use/case.trn:11:9-11:21 */,
    );
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            362 /* terrane-site: tests/integration/native-loan-whole-move-last-use/case.trn:12:9-12:16 */,
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &v { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.size())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::View::size")), 363 /* terrane-site: tests/integration/native-loan-whole-move-last-use/case.trn:13:13-13:20 */) } as
        u128) })
    );
    moved = h;
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &moved { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 364 /* terrane-site: tests/integration/native-loan-whole-move-last-use/case.trn:15:13-15:29 */) } as
        u128) })
    );
}
// Source: tests/integration/native-loan-whole-mutate-last-use/case.trn
// Namespace: native-loan-whole-mutate-last-use
pub struct TerraneNsNativeLoanWholeMutateLastUseWIdentity2F6E61746976652D6C6F616E2D77686F6C652D6D75746174652D6C6173742D7573650057 {
    pub inner: Option<Holder>,
    pub other: Option<Holder>,
}
impl TerraneNsNativeLoanWholeMutateLastUseWIdentity2F6E61746976652D6C6F616E2D77686F6C652D6D75746174652D6C6173742D7573650057 {
    pub fn terrane_construct(inner: Holder, other: Holder) -> Self {
        let mut __terrane_constructed_value = Self { inner: None, other: None };
        __terrane_constructed_value.construct(inner, other);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, inner: Holder, other: Holder) {
        {
            let __terrane_value: Holder = inner;
            self.inner = Some(__terrane_value);
        }
        {
            let __terrane_value: Holder = other;
            self.other = Some(__terrane_value);
        }
    }
}
fn test_scenario_terrane_native_loan_whole_mutate_last_use() {
    let mut h: Holder;
    let v: terrane_query_witness::View<'_>;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            365 /* terrane-site: tests/integration/native-loan-whole-mutate-last-use/case.trn:11:9-11:21 */,
    );
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            366 /* terrane-site: tests/integration/native-loan-whole-mutate-last-use/case.trn:12:9-12:16 */,
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &v { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.size())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::View::size")), 367 /* terrane-site: tests/integration/native-loan-whole-mutate-last-use/case.trn:13:13-13:20 */) } as
        u128) })
    );
    {
        match &mut h {
            __terrane_receiver => {
                __terrane_raised(
                    std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| __terrane_receiver.bump()),
                        )
                        .map_err(|payload| crate::__terrane_dependency_panic(
                            payload,
                            "terrane-query-witness",
                            "terrane_query_witness::Holder::bump",
                        )),

                        368 /* terrane-site: tests/integration/native-loan-whole-mutate-last-use/case.trn:14:5-14:12 */,
                )
            }
        }
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &h { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 369 /* terrane-site: tests/integration/native-loan-whole-mutate-last-use/case.trn:15:13-15:25 */) } as
        u128) })
    );
}
// Source: tests/integration/native-loop-consuming-condition-break/case.trn
// Namespace: native-loop-consuming-condition-break
pub struct TerraneNsNativeLoopConsumingConditionBreakWIdentity2F6E61746976652D6C6F6F702D636F6E73756D696E672D636F6E646974696F6E2D627265616B0057 {
    pub inner: Option<Holder>,
    pub other: Option<Holder>,
}
impl TerraneNsNativeLoopConsumingConditionBreakWIdentity2F6E61746976652D6C6F6F702D636F6E73756D696E672D636F6E646974696F6E2D627265616B0057 {
    pub fn terrane_construct(inner: Holder, other: Holder) -> Self {
        let mut __terrane_constructed_value = Self { inner: None, other: None };
        __terrane_constructed_value.construct(inner, other);
        __terrane_constructed_value
    }
    pub fn construct(&mut self, inner: Holder, other: Holder) {
        {
            let __terrane_value: Holder = inner;
            self.inner = Some(__terrane_value);
        }
        {
            let __terrane_value: Holder = other;
            self.other = Some(__terrane_value);
        }
    }
}
fn test_scenario_terrane_native_loop_consuming_condition_break() {
    let h: Holder;
    let v: terrane_query_witness::View<'_>;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            370 /* terrane-site: tests/integration/native-loop-consuming-condition-break/case.trn:11:9-11:21 */,
    );
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            371 /* terrane-site: tests/integration/native-loop-consuming-condition-break/case.trn:12:9-12:16 */,
    );
    while __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(v.into_size()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::View::into_size",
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

            372 /* terrane-site: tests/integration/native-loop-consuming-condition-break/case.trn:13:12-13:24 */,
    ) > terrane_int_support::Int::from(0_i128)
    {
        println!("{}", terrane_scalar_support::scalar_text(&1));
        break;
    }
}
// Source: tests/integration/native-loop-exit-conditional-break/case.trn
// Namespace: native-loop-exit-conditional-break
fn test_scenario_terrane_native_loop_exit_conditional_break() {
    let h: Holder;
    let v: terrane_query_witness::View<'_>;
    let mut i: terrane_int_support::Int;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            373 /* terrane-site: tests/integration/native-loop-exit-conditional-break/case.trn:7:9-7:21 */,
    );
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            374 /* terrane-site: tests/integration/native-loop-exit-conditional-break/case.trn:8:9-8:16 */,
    );
    i = terrane_int_support::Int::from(0_i128);
    while i < terrane_int_support::Int::from(2_i128) {
        if i == terrane_int_support::Int::from(1_i128) {
            println!(
                "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result
                < _, crate ::TerraneForeignError > { { let value = match
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
                crate ::TerraneForeignError > { Ok(v.into_size()) })) { Ok(result) =>
                result ?, Err(payload) => return Err(crate
                ::__terrane_dependency_panic(payload, "terrane-query-witness",
                "terrane_query_witness::View::into_size")) }; Ok:: < _, crate
                ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
                u128)) } } (), 375 /* terrane-site: tests/integration/native-loop-exit-conditional-break/case.trn:12:21-12:33 */))
            );
            break;
        }
        i = i.clone() + terrane_int_support::Int::from(1_i128);
    }
}
// Source: tests/integration/native-loop-exit-for-break/case.trn
// Namespace: native-loop-exit-for-break
fn test_scenario_terrane_native_loop_exit_for_break() {
    let h: Holder;
    let v: terrane_query_witness::View<'_>;
    let i: terrane_int_support::Int;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            376 /* terrane-site: tests/integration/native-loop-exit-for-break/case.trn:7:9-7:21 */,
    );
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            377 /* terrane-site: tests/integration/native-loop-exit-for-break/case.trn:8:9-8:16 */,
    );
    let __terrane_iterable_0 = terrane_collection_support::List::<
        terrane_int_support::Int,
    >::new(
        vec![
            terrane_int_support::Int::from(0_i128),
            terrane_int_support::Int::from(1_i128)
        ],
    );
    let mut __terrane_iterator_0 = terrane_collection_support::slice_iterator(
        __terrane_iterable_0.as_slice(),
    );
    loop {
        i = match __terrane_iterator_0.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!(
            "{}{}{}", terrane_scalar_support::scalar_text(&i), String::from(" "),
            terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
            crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(v.into_size()) })) { Ok(result) => result
            ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-query-witness", "terrane_query_witness::View::into_size")) }; Ok:: <
            _, crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value
            as u128)) } } (), 378 /* terrane-site: tests/integration/native-loop-exit-for-break/case.trn:10:25-10:37 */))
        );
        break;
    }
}
// Source: tests/integration/native-loop-exit-nested-break/case.trn
// Namespace: native-loop-exit-nested-break
fn test_scenario_terrane_native_loop_exit_nested_break() {
    let h: Holder;
    let v: terrane_query_witness::View<'_>;
    let outer: i64;
    let inner: i64;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            379 /* terrane-site: tests/integration/native-loop-exit-nested-break/case.trn:7:9-7:21 */,
    );
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            380 /* terrane-site: tests/integration/native-loop-exit-nested-break/case.trn:8:9-8:16 */,
    );
    outer = 0;
    while outer < 2 {
        inner = 0;
        while inner < 2 {
            println!(
                "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result
                < _, crate ::TerraneForeignError > { { let value = match
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
                crate ::TerraneForeignError > { Ok(v.into_size()) })) { Ok(result) =>
                result ?, Err(payload) => return Err(crate
                ::__terrane_dependency_panic(payload, "terrane-query-witness",
                "terrane_query_witness::View::into_size")) }; Ok:: < _, crate
                ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
                u128)) } } (), 381 /* terrane-site: tests/integration/native-loop-exit-nested-break/case.trn:13:21-13:33 */))
            );
            break;
        }
        break;
    }
}
// Source: tests/integration/native-loop-exit-object-break/case.trn
// Namespace: native-loop-exit-object-break
fn test_scenario_terrane_native_loop_exit_object_break() {
    let h: Holder;
    let i: i64;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            382 /* terrane-site: tests/integration/native-loop-exit-object-break/case.trn:7:9-7:21 */,
    );
    i = 0;
    while i < 2 {
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(h.into_label_len()) })) { Ok(result) =>
            result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::Holder::into_label_len")) }; Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128))
            } } (), 383 /* terrane-site: tests/integration/native-loop-exit-object-break/case.trn:10:17-10:34 */))
        );
        break;
    }
}
// Source: tests/integration/native-loop-exit-return/case.trn
// Namespace: native-loop-exit-return
fn run() {
    let h: Holder;
    let v: terrane_query_witness::View<'_>;
    let i: i64;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            384 /* terrane-site: tests/integration/native-loop-exit-return/case.trn:7:9-7:21 */,
    );
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            385 /* terrane-site: tests/integration/native-loop-exit-return/case.trn:8:9-8:16 */,
    );
    i = 0;
    while i < 2 {
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(v.into_size()) })) { Ok(result) => result
            ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-query-witness", "terrane_query_witness::View::into_size")) }; Ok:: <
            _, crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value
            as u128)) } } (), 386 /* terrane-site: tests/integration/native-loop-exit-return/case.trn:11:17-11:29 */))
        );
        return ();
    }
}
fn test_scenario_terrane_native_loop_exit_return() {
    run();
}
// Source: tests/integration/native-loop-exit-while-break/case.trn
// Namespace: native-loop-exit-while-break
fn test_scenario_terrane_native_loop_exit_while_break() {
    let h: Holder;
    let v: terrane_query_witness::View<'_>;
    let i: i64;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            387 /* terrane-site: tests/integration/native-loop-exit-while-break/case.trn:7:9-7:21 */,
    );
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            388 /* terrane-site: tests/integration/native-loop-exit-while-break/case.trn:8:9-8:16 */,
    );
    i = 0;
    while i < 2 {
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(v.into_size()) })) { Ok(result) => result
            ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-query-witness", "terrane_query_witness::View::into_size")) }; Ok:: <
            _, crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value
            as u128)) } } (), 389 /* terrane-site: tests/integration/native-loop-exit-while-break/case.trn:11:17-11:29 */))
        );
        break;
    }
}
// Source: tests/integration/native-noncopy-view-loop-append/case.trn
// Namespace: native-noncopy-view-loop-append
fn test_scenario_terrane_native_noncopy_view_loop_append() {
    let holder: Holder;
    let mut view: terrane_query_witness::View<'_>;
    let mut values: terrane_collection_support::List<terrane_query_witness::View<'_>>;
    let mut index: terrane_int_support::Int;
    let mut value: &terrane_query_witness::View<'_>;
    holder = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            390 /* terrane-site: tests/integration/native-noncopy-view-loop-append/case.trn:6:14-6:26 */,
    );
    view = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&holder).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            391 /* terrane-site: tests/integration/native-noncopy-view-loop-append/case.trn:7:12-7:24 */,
    );
    values = terrane_collection_support::List::<
        terrane_query_witness::View<'_>,
    >::new(vec![]);
    let __terrane_iterable_0 = terrane_collection_support::List::<
        terrane_int_support::Int,
    >::new(
        vec![
            terrane_int_support::Int::from(1_i128),
            terrane_int_support::Int::from(2_i128),
            terrane_int_support::Int::from(3_i128)
        ],
    );
    let mut __terrane_iterator_0 = terrane_collection_support::slice_iterator(
        __terrane_iterable_0.as_slice(),
    );
    loop {
        index = match __terrane_iterator_0.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        let _ = &index;
        {
            let __terrane_collection_argument_0 = view;
            values.push_unique(__terrane_collection_argument_0);
        };
        view = __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > { Ok((&holder).view()) }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-query-witness",
                                    "terrane_query_witness::Holder::view",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),

                392 /* terrane-site: tests/integration/native-noncopy-view-loop-append/case.trn:11:16-11:28 */,
        );
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(values
        .length()))
    );
    let __terrane_iterable_1 = &values;
    let mut __terrane_iterator_1 = __terrane_iterable_1.terrane_borrowing_iterator();
    loop {
        value = match __terrane_iterator_1.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&{
            terrane_int_support::Int::from_u128(match &* value { __terrane_receiver =>
            __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
            __terrane_receiver.size())).map_err(| payload | crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::View::size")), 393 /* terrane-site: tests/integration/native-noncopy-view-loop-append/case.trn:14:17-14:28 */) }
            as u128) })
        );
    }
}
// Source: tests/integration/native-optional-text/case.trn
// Namespace: native-optional-text
fn status_reason(code: &ResponseCode) -> String {
    let reason: Option<String>;
    reason = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&*code).canonical_reason()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::ResponseCode::canonical_reason",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value.map(|value| value.to_owned()))
            }
        }(),

            394 /* terrane-site: tests/integration/native-optional-text/case.trn:7:26-7:48 */,
    );
    if (&reason).is_some() {
        return match reason {
            Some(value) => value,
            _ => unreachable!("flow-proven storage refinement"),
        };
    }
    return String::from("HTTP error");
}
fn test_scenario_terrane_native_optional_text() -> Result<(), TerraneError> {
    let known: ResponseCode;
    let unknown: ResponseCode;
    let phrase: std::sync::Arc<TerraneSharedCell<ReasonPhrase>>;
    let owned: Option<String>;
    let selected: Option<String>;
    let absent: Option<String>;
    known = {
        let __terrane_conversion_input_0 = terrane_int_support::Int::from(200_i128);
        __terrane_raised_err(
            terrane_static_trn_526573706f6e7365436f6465_new(
                __terrane_conversion_input_0,
            ),

                395 /* terrane-site: tests/integration/native-optional-text/case.trn:13:13-13:35 */,
        )?
    };
    unknown = {
        let __terrane_conversion_input_0 = terrane_int_support::Int::from(299_i128);
        __terrane_raised_err(
            terrane_static_trn_526573706f6e7365436f6465_new(
                __terrane_conversion_input_0,
            ),

                396 /* terrane-site: tests/integration/native-optional-text/case.trn:14:15-14:37 */,
        )?
    };
    println!("{}", terrane_scalar_support::scalar_text(&status_reason(&known)));
    println!("{}", terrane_scalar_support::scalar_text(&status_reason(&unknown)));
    phrase = std::sync::Arc::new(
        TerraneSharedCell::new(
            __terrane_raised_err(
                terrane_static_trn_526561736f6e506872617365_new("owned after guard"),

                    397 /* terrane-site: tests/integration/native-optional-text/case.trn:17:26-17:64 */,
            )?,
        ),
    );
    owned = {
        let __terrane_owner_1 = &phrase;
        let __terrane_native_guard_2 = __terrane_owner_1
            .lock()
            .expect("shared reference lock poisoned");
        let __terrane_call_result = __terrane_raised_err(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > { Ok(__terrane_native_guard_2.get()) }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-query-witness",
                                    "terrane_query_witness::ReasonPhrase::get",
                                ),
                            );
                        }
                    };
                    Ok::<
                        _,
                        crate::TerraneForeignError,
                    >(value.map(|value| value.to_owned()))
                }
            }(),

                398 /* terrane-site: tests/integration/native-optional-text/case.trn:18:25-18:36 */,
        )?;
        __terrane_call_result
    };
    if (&owned).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&match &owned { Some(value) =>
            value, _ => unreachable!("flow-proven storage refinement") })
        );
    }
    selected = {
        let __terrane_conversion_input_0 = terrane_int_support::Int::from(200_i128);
        __terrane_raised_err(
            choose_reason(__terrane_conversion_input_0, "borrowed argument"),

                399 /* terrane-site: tests/integration/native-optional-text/case.trn:21:28-21:67 */,
        )?
    };
    if (&selected).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&match &selected { Some(value) =>
            value, _ => unreachable!("flow-proven storage refinement") })
        );
    }
    absent = {
        let __terrane_conversion_input_0 = terrane_int_support::Int::from(299_i128);
        __terrane_raised_err(
            choose_reason(__terrane_conversion_input_0, "ignored"),

                400 /* terrane-site: tests/integration/native-optional-text/case.trn:24:26-24:55 */,
        )?
    };
    println!("{}", terrane_scalar_support::scalar_text(&(&absent).is_none()));
    let __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            {
                let __terrane_conversion_input_0 = terrane_int_support::Int::from(
                    1_i128,
                );
                __terrane_raised_completion!(
                    choose_reason(__terrane_conversion_input_0, "invalid"),
                    401 /* terrane-site: tests/integration/native-optional-text/case.trn:27:9-27:36 */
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
                if !__terrane_handled_0 {
                    __terrane_handled_0 = true;
                    println!("{}", String::from("native error"));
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
        TerraneCompletion::Return(value) => return Ok(value),
        TerraneCompletion::Error(error) => return Err(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    Ok(())
}
// Source: tests/integration/native-ref-clone-repeat/case.trn
// Namespace: native-ref-clone-repeat
fn twice(value: &mut CloneEnum) -> Result<u64, TerraneError> {
    let first: terrane_int_support::Int;
    let second: terrane_int_support::Int;
    first = __terrane_raised_err(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((*value).clone().code()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::CloneEnum::code",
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

            402 /* terrane-site: tests/integration/native-ref-clone-repeat/case.trn:4:13-4:24 */,
    )?;
    second = __terrane_raised_err(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((*value).clone().code()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::CloneEnum::code",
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

            403 /* terrane-site: tests/integration/native-ref-clone-repeat/case.trn:5:14-5:25 */,
    )?;
    return Ok(
        __terrane_raised_err(
            terrane_int_support::coerce::<u64>(&(&first + &second)),

                404 /* terrane-site: tests/integration/native-ref-clone-repeat/case.trn:6:12-6:26 */,
        )?,
    );
}
fn copied(value: &mut Token) -> Result<u64, TerraneError> {
    let first: terrane_int_support::Int;
    first = __terrane_raised_err(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((*value).clone().value()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Token::value",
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

            405 /* terrane-site: tests/integration/native-ref-clone-repeat/case.trn:8:13-8:25 */,
    )?;
    return Ok(
        __terrane_raised_err(
            terrane_int_support::coerce::<
                u64,
            >(
                &(first.clone()
                    + __terrane_raised_err(
                        || -> Result<_, crate::TerraneForeignError> {
                            {
                                let value = match std::panic::catch_unwind(
                                    std::panic::AssertUnwindSafe(|| -> Result<
                                        _,
                                        crate::TerraneForeignError,
                                    > { Ok((*value).clone().value()) }),
                                ) {
                                    Ok(result) => result?,
                                    Err(payload) => {
                                        return Err(
                                            crate::__terrane_dependency_panic(
                                                payload,
                                                "terrane-query-witness",
                                                "terrane_query_witness::Token::value",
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

                            406 /* terrane-site: tests/integration/native-ref-clone-repeat/case.trn:9:21-9:33 */,
                    )?),
            ),

                407 /* terrane-site: tests/integration/native-ref-clone-repeat/case.trn:9:12-9:34 */,
        )?,
    );
}
fn test_scenario_terrane_native_ref_clone_repeat() -> Result<(), TerraneError> {
    let mut value: CloneEnum;
    let mut token: Token;
    value = __terrane_raised_err(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(terrane_query_witness::CloneEnum::A) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::CloneEnum::A",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            408 /* terrane-site: tests/integration/native-ref-clone-repeat/case.trn:11:13-11:26 */,
    )?;
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_traced_err(twice(&mut
        value), 409 /* terrane-site: tests/integration/native-ref-clone-repeat/case.trn:12:13-12:25 */) ?)
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised_err(| | -> Result <
        _, crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(value.code()) })) { Ok(result) => result ?,
        Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-query-witness", "terrane_query_witness::CloneEnum::code")) }; Ok:: < _,
        crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
        u128)) } } (), 410 /* terrane-site: tests/integration/native-ref-clone-repeat/case.trn:13:13-13:24 */) ?)
    );
    token = __terrane_raised_err(
        terrane_static_trn_546f6b656e_new(),

            411 /* terrane-site: tests/integration/native-ref-clone-repeat/case.trn:14:13-14:24 */,
    )?;
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_traced_err(copied(&mut
        token), 412 /* terrane-site: tests/integration/native-ref-clone-repeat/case.trn:15:13-15:26 */) ?)
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised_err(| | -> Result <
        _, crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(token.value()) })) { Ok(result) => result ?,
        Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-query-witness", "terrane_query_witness::Token::value")) }; Ok:: < _,
        crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
        u128)) } } (), 413 /* terrane-site: tests/integration/native-ref-clone-repeat/case.trn:16:13-16:25 */) ?)
    );
    Ok(())
}
// Source: tests/integration/native-required-enum-field/case.trn
// Namespace: native-required-enum-field
pub struct TerraneNsNativeRequiredEnumFieldRIdentity2F6E61746976652D72657175697265642D656E756D2D6669656C640052 {
    pub value: Option<NE>,
    pub sibling: terrane_int_support::Int,
}
impl TerraneNsNativeRequiredEnumFieldRIdentity2F6E61746976652D72657175697265642D656E756D2D6669656C640052 {
    pub fn terrane_construct() -> Self {
        let mut __terrane_constructed_value = Self {
            value: None,
            sibling: terrane_int_support::Int::from(9_i128),
        };
        __terrane_constructed_value.construct();
        __terrane_constructed_value
    }
    pub fn construct(&mut self) {
        {
            let __terrane_value: NE = __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > { Ok(terrane_query_witness::NE::A) }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-query-witness",
                                        "terrane_query_witness::NE::A",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),

                    414 /* terrane-site: tests/integration/native-required-enum-field/case.trn:7:22-7:28 */,
            );
            self.value = Some(__terrane_value);
        }
    }
    pub fn finish(mut self) -> Result<u64, TerraneError> {
        return Ok(
            __terrane_raised_err(
                terrane_int_support::coerce::<
                    u64,
                >(
                    &__terrane_raised_err(
                        || -> Result<_, crate::TerraneForeignError> {
                            {
                                let value = match std::panic::catch_unwind(
                                    std::panic::AssertUnwindSafe(|| -> Result<
                                        _,
                                        crate::TerraneForeignError,
                                    > {
                                        Ok(
                                            self
                                                .value
                                                .take()
                                                .expect("required field initialized")
                                                .code(),
                                        )
                                    }),
                                ) {
                                    Ok(result) => result?,
                                    Err(payload) => {
                                        return Err(
                                            crate::__terrane_dependency_panic(
                                                payload,
                                                "terrane-query-witness",
                                                "terrane_query_witness::NE::code",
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

                            415 /* terrane-site: tests/integration/native-required-enum-field/case.trn:9:16-9:32 */,
                    )?,
                ),

                    415 /* terrane-site: tests/integration/native-required-enum-field/case.trn:9:16-9:32 */,
            )?,
        );
    }
}
pub struct Outer {
    pub inner: Option<
        TerraneNsNativeRequiredEnumFieldRIdentity2F6E61746976652D72657175697265642D656E756D2D6669656C640052,
    >,
}
impl Outer {
    pub fn terrane_construct() -> Self {
        let mut __terrane_constructed_value = Self { inner: None };
        __terrane_constructed_value.construct();
        __terrane_constructed_value
    }
    pub fn construct(&mut self) {
        {
            let __terrane_value: TerraneNsNativeRequiredEnumFieldRIdentity2F6E61746976652D72657175697265642D656E756D2D6669656C640052 = TerraneNsNativeRequiredEnumFieldRIdentity2F6E61746976652D72657175697265642D656E756D2D6669656C640052::terrane_construct();
            self.inner = Some(__terrane_value);
        }
    }
}
fn test_scenario_terrane_native_required_enum_field() -> Result<(), TerraneError> {
    let mut value: TerraneNsNativeRequiredEnumFieldRIdentity2F6E61746976652D72657175697265642D656E756D2D6669656C640052;
    let mut outer: Outer;
    let owned: TerraneNsNativeRequiredEnumFieldRIdentity2F6E61746976652D72657175697265642D656E756D2D6669656C640052;
    value = TerraneNsNativeRequiredEnumFieldRIdentity2F6E61746976652D72657175697265642D656E756D2D6669656C640052::terrane_construct();
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised_err(| | -> Result <
        _, crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(value.value.take()
        .expect("required field initialized").code()) })) { Ok(result) => result ?,
        Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-query-witness", "terrane_query_witness::NE::code")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128)) } }
        (), 416 /* terrane-site: tests/integration/native-required-enum-field/case.trn:16:13-16:30 */) ?)
    );
    println!("{}", terrane_scalar_support::scalar_text(&value.sibling));
    outer = Outer::terrane_construct();
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised_err(| | -> Result <
        _, crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(outer.inner.as_mut()
        .expect("required field initialized").value.take()
        .expect("required field initialized").code()) })) { Ok(result) => result ?,
        Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-query-witness", "terrane_query_witness::NE::code")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128)) } }
        (), 417 /* terrane-site: tests/integration/native-required-enum-field/case.trn:19:13-19:36 */) ?)
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&outer.inner.as_ref()
        .expect("required field initialized").sibling)
    );
    owned = TerraneNsNativeRequiredEnumFieldRIdentity2F6E61746976652D72657175697265642D656E756D2D6669656C640052::terrane_construct();
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_traced_err(owned.finish(),
        418 /* terrane-site: tests/integration/native-required-enum-field/case.trn:22:13-22:26 */) ?)
    );
    Ok(())
}
// Source: tests/integration/native-return-parameter-single/case.trn
// Namespace: native-return-parameter-single
fn f<'a>(p: &'a Holder) -> terrane_query_witness::CopyView<'a> {
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&*p).copy_view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::copy_view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            419 /* terrane-site: tests/integration/native-return-parameter-single/case.trn:5:12-5:24 */,
    );
}
fn test_scenario_terrane_native_return_parameter_single() {
    let mut h: Holder;
    let v: CopyView;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            420 /* terrane-site: tests/integration/native-return-parameter-single/case.trn:8:9-8:21 */,
    );
    v = f(&h);
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(v.size()) })) { Ok(result) => result ?, Err(payload)
        => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: < _,
        crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
        u128)) } } (), 421 /* terrane-site: tests/integration/native-return-parameter-single/case.trn:10:13-10:20 */))
    );
    {
        match &mut h {
            __terrane_receiver => {
                __terrane_raised(
                    std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| __terrane_receiver.bump()),
                        )
                        .map_err(|payload| crate::__terrane_dependency_panic(
                            payload,
                            "terrane-query-witness",
                            "terrane_query_witness::Holder::bump",
                        )),

                        422 /* terrane-site: tests/integration/native-return-parameter-single/case.trn:11:5-11:12 */,
                )
            }
        }
    };
}
// Source: tests/integration/native-scoped-text/case.trn
// Namespace: native-scoped-text
fn parts_text(parts: &TargetParts) -> String {
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&*parts).text()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::TargetParts::text",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value.to_owned())
            }
        }(),

            423 /* terrane-site: tests/integration/native-scoped-text/case.trn:6:12-6:23 */,
    );
}
fn target_text(original: &OriginalTarget) -> String {
    let selected: Option<String>;
    selected = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            (&(*original).0)
                                .parts()
                                .map({
                                    move |borrowed_argument_0| {
                                        parts_text(borrowed_argument_0)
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

            424 /* terrane-site: tests/integration/native-scoped-text/case.trn:10:28-10:66 */,
    );
    if (&selected).is_some() {
        return match selected {
            Some(value) => value,
            _ => unreachable!("flow-proven storage refinement"),
        };
    }
    return String::from("/");
}
fn accepted_text(parts: &TargetParts) -> Option<String> {
    let __terrane_completion_0: TerraneCompletion<Option<String>> = (|| {
        let __terrane_try_0: TerraneCompletion<Option<String>> = (|| {
            return TerraneCompletion::Return(
                Some(
                    __terrane_raised_completion!(
                        | | -> Result < _, crate ::TerraneForeignError > { match match
                        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
                        Result < _, crate ::TerraneForeignError > { Ok((&* parts)
                        .checked_text()) })) { Ok(result) => result ?, Err(payload) =>
                        return Err(crate ::__terrane_dependency_panic(payload,
                        "terrane-query-witness",
                        "terrane_query_witness::TargetParts::checked_text")) } {
                        Ok(value) => Ok(value.to_owned()), Err(error) => Err(crate
                        ::TerraneForeignError(crate ::TerraneError::custom_raised(crate
                        ::TERRANE_DEPENDENCY_ERROR,
                        format!("Rust dependency `{}` member `{}` failed: {error}",
                        "terrane-query-witness",
                        "terrane_query_witness::TargetParts::checked_text"), crate
                        ::TERRANE_NO_SITE))) } } (), 425 /* terrane-site: tests/integration/native-scoped-text/case.trn:17:16-17:35 */
                    ),
                ),
            );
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
                        == TerraneErrorKind::Custom(DescriptorId(0))
                {
                    __terrane_handled_0 = true;
                    return TerraneCompletion::Return(None);
                }
                if !__terrane_handled_0 {
                    return TerraneCompletion::Error(__terrane_error_0);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_0 {
        TerraneCompletion::Normal => {
            __terrane_generated_defect("non-fallthrough try completed normally")
        }
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
}
fn optional_text(original: &OriginalTarget) -> Option<String> {
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            (&(*original).0)
                                .parts()
                                .and_then({
                                    move |borrowed_argument_0| {
                                        accepted_text(borrowed_argument_0)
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

            426 /* terrane-site: tests/integration/native-scoped-text/case.trn:24:12-24:58 */,
    );
}
fn test_scenario_terrane_native_scoped_text() {
    let original: OriginalTarget;
    let missing: OriginalTarget;
    let invalid: OriginalTarget;
    let accepted: Option<String>;
    original = __terrane_raised(
        terrane_static_trn_4f726967696e616c546172676574_new("/mounted/path?q=1"),

            427 /* terrane-site: tests/integration/native-scoped-text/case.trn:27:16-27:56 */,
    );
    missing = __terrane_raised(
        terrane_static_trn_4f726967696e616c546172676574_new(""),

            428 /* terrane-site: tests/integration/native-scoped-text/case.trn:28:15-28:38 */,
    );
    invalid = __terrane_raised(
        terrane_static_trn_4f726967696e616c546172676574_new("café"),

            429 /* terrane-site: tests/integration/native-scoped-text/case.trn:29:15-29:42 */,
    );
    println!("{}", terrane_scalar_support::scalar_text(&target_text(&original)));
    println!("{}", terrane_scalar_support::scalar_text(&target_text(&missing)));
    accepted = optional_text(&original);
    if (&accepted).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&match &accepted { Some(value) =>
            value, _ => unreachable!("flow-proven storage refinement") })
        );
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&optional_text(&missing).is_none())
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&optional_text(&invalid).is_none())
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_raised(terrane_static_trn_4f726967696e616c546172676574_clones(),
        430 /* terrane-site: tests/integration/native-scoped-text/case.trn:37:13-37:36 */))
    );
}
// Source: tests/integration/native-try-body-rewrite-control/case.trn
// Namespace: native-try-body-rewrite-control
fn test_scenario_terrane_native_try_body_rewrite_control() {
    let h: Holder;
    let mut v: Option<terrane_query_witness::View<'_>> = None;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            431 /* terrane-site: tests/integration/native-try-body-rewrite-control/case.trn:4:9-4:21 */,
    );
    let _ = v
        .insert(
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > { Ok((&h).view()) }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-query-witness",
                                        "terrane_query_witness::Holder::view",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),

                    432 /* terrane-site: tests/integration/native-try-body-rewrite-control/case.trn:5:9-5:16 */,
            ),
        );
    let mut __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            println!(
                "{}", terrane_scalar_support::scalar_text(&__terrane_raised_completion!(|
                | -> Result < _, crate ::TerraneForeignError > { { let value = match
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
                crate ::TerraneForeignError > { Ok(v.take()
                .expect("flow-proven availability").into_size()) })) { Ok(result) =>
                result ?, Err(payload) => return Err(crate
                ::__terrane_dependency_panic(payload, "terrane-query-witness",
                "terrane_query_witness::View::into_size")) }; Ok:: < _, crate
                ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
                u128)) } } (), 433 /* terrane-site: tests/integration/native-try-body-rewrite-control/case.trn:7:17-7:29 */))
            );
            let _ = v
                .insert(
                    __terrane_raised_completion!(
                        | | -> Result < _, crate ::TerraneForeignError > { { let value =
                        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
                        -> Result < _, crate ::TerraneForeignError > { Ok((&h).view())
                        })) { Ok(result) => result ?, Err(payload) => return Err(crate
                        ::__terrane_dependency_panic(payload, "terrane-query-witness",
                        "terrane_query_witness::Holder::view")) }; Ok:: < _, crate
                        ::TerraneForeignError > (value) } } (), 434 /* terrane-site: tests/integration/native-try-body-rewrite-control/case.trn:8:13-8:20 */
                    ),
                );
            println!(
                "{}", terrane_scalar_support::scalar_text(&{
                terrane_int_support::Int::from_u128(match &v.as_ref()
                .expect("flow-proven available binding") { __terrane_receiver =>
                __terrane_raised_completion!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(||
                __terrane_receiver.size())).map_err(| payload | crate
                ::__terrane_dependency_panic(payload, "terrane-query-witness",
                "terrane_query_witness::View::size")), 435 /* terrane-site: tests/integration/native-try-body-rewrite-control/case.trn:9:17-9:24 */)
                } as u128) })
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0 {
                    return TerraneCompletion::Error(__terrane_error_0);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    let __terrane_finally_0: TerraneCompletion<()> = (|| {
        println!("{}", terrane_scalar_support::scalar_text(&1));
        TerraneCompletion::Normal
    })();
    match __terrane_finally_0 {
        TerraneCompletion::Normal => {}
        replacement => __terrane_completion_0 = replacement,
    }
    match __terrane_completion_0 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
}
// Source: tests/integration/native-try-catch-dominating-rewrite/case.trn
// Namespace: native-try-catch-dominating-rewrite
fn test_scenario_terrane_native_try_catch_dominating_rewrite() {
    let h: Holder;
    let mut v: Option<terrane_query_witness::View<'_>> = None;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            436 /* terrane-site: tests/integration/native-try-catch-dominating-rewrite/case.trn:4:9-4:21 */,
    );
    let _ = v
        .insert(
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > { Ok((&h).view()) }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-query-witness",
                                        "terrane_query_witness::Holder::view",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),

                    437 /* terrane-site: tests/integration/native-try-catch-dominating-rewrite/case.trn:5:9-5:16 */,
            ),
        );
    let __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            println!(
                "{}", terrane_scalar_support::scalar_text(&__terrane_raised_completion!(|
                | -> Result < _, crate ::TerraneForeignError > { { let value = match
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
                crate ::TerraneForeignError > { Ok(v.take()
                .expect("flow-proven availability").into_size()) })) { Ok(result) =>
                result ?, Err(payload) => return Err(crate
                ::__terrane_dependency_panic(payload, "terrane-query-witness",
                "terrane_query_witness::View::into_size")) }; Ok:: < _, crate
                ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
                u128)) } } (), 438 /* terrane-site: tests/integration/native-try-catch-dominating-rewrite/case.trn:7:17-7:29 */))
            );
            let _ = v
                .insert(
                    __terrane_raised_completion!(
                        | | -> Result < _, crate ::TerraneForeignError > { { let value =
                        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
                        -> Result < _, crate ::TerraneForeignError > { Ok((&h).view())
                        })) { Ok(result) => result ?, Err(payload) => return Err(crate
                        ::__terrane_dependency_panic(payload, "terrane-query-witness",
                        "terrane_query_witness::Holder::view")) }; Ok:: < _, crate
                        ::TerraneForeignError > (value) } } (), 439 /* terrane-site: tests/integration/native-try-catch-dominating-rewrite/case.trn:8:13-8:20 */
                    ),
                );
            let _ = &v;
            TerraneCompletion::Normal
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0 {
                    __terrane_handled_0 = true;
                    let _ = v
                        .insert(
                            __terrane_raised_completion!(
                                | | -> Result < _, crate ::TerraneForeignError > { { let
                                value = match
                                std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
                                Result < _, crate ::TerraneForeignError > { Ok((&h).view())
                                })) { Ok(result) => result ?, Err(payload) => return
                                Err(crate ::__terrane_dependency_panic(payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view")) }; Ok:: < _, crate
                                ::TerraneForeignError > (value) } } (),
                                440 /* terrane-site: tests/integration/native-try-catch-dominating-rewrite/case.trn:10:13-10:20 */
                            ),
                        );
                    println!(
                        "{}", terrane_scalar_support::scalar_text(&{
                        terrane_int_support::Int::from_u128(match &v.as_ref()
                        .expect("flow-proven available binding") { __terrane_receiver =>
                        __terrane_raised_completion!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(||
                        __terrane_receiver.size())).map_err(| payload | crate
                        ::__terrane_dependency_panic(payload, "terrane-query-witness",
                        "terrane_query_witness::View::size")), 441 /* terrane-site: tests/integration/native-try-catch-dominating-rewrite/case.trn:11:17-11:24 */)
                        } as u128) })
                    );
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
}
// Source: tests/integration/native-try-conditional-rewrite/case.trn
// Namespace: native-try-conditional-rewrite
fn exercise_terrane_native_try_conditional_rewrite(flag: bool) {
    let h: Holder;
    let mut v: Option<terrane_query_witness::View<'_>> = None;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            442 /* terrane-site: tests/integration/native-try-conditional-rewrite/case.trn:4:9-4:21 */,
    );
    let _ = v
        .insert(
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > { Ok((&h).view()) }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-query-witness",
                                        "terrane_query_witness::Holder::view",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),

                    443 /* terrane-site: tests/integration/native-try-conditional-rewrite/case.trn:5:9-5:16 */,
            ),
        );
    let mut __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            println!(
                "{}", terrane_scalar_support::scalar_text(&__terrane_raised_completion!(|
                | -> Result < _, crate ::TerraneForeignError > { { let value = match
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
                crate ::TerraneForeignError > { Ok(v.take()
                .expect("flow-proven availability").into_size()) })) { Ok(result) =>
                result ?, Err(payload) => return Err(crate
                ::__terrane_dependency_panic(payload, "terrane-query-witness",
                "terrane_query_witness::View::into_size")) }; Ok:: < _, crate
                ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
                u128)) } } (), 444 /* terrane-site: tests/integration/native-try-conditional-rewrite/case.trn:7:17-7:29 */))
            );
            let _ = v
                .insert(
                    __terrane_raised_completion!(
                        | | -> Result < _, crate ::TerraneForeignError > { { let value =
                        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
                        -> Result < _, crate ::TerraneForeignError > { Ok((&h).view())
                        })) { Ok(result) => result ?, Err(payload) => return Err(crate
                        ::__terrane_dependency_panic(payload, "terrane-query-witness",
                        "terrane_query_witness::Holder::view")) }; Ok:: < _, crate
                        ::TerraneForeignError > (value) } } (), 445 /* terrane-site: tests/integration/native-try-conditional-rewrite/case.trn:8:13-8:20 */
                    ),
                );
            TerraneCompletion::Normal
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0 {
                    return TerraneCompletion::Error(__terrane_error_0);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    let __terrane_finally_0: TerraneCompletion<()> = (|| {
        println!("{}", terrane_scalar_support::scalar_text(&1));
        TerraneCompletion::Normal
    })();
    match __terrane_finally_0 {
        TerraneCompletion::Normal => {}
        replacement => __terrane_completion_0 = replacement,
    }
    match __terrane_completion_0 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    if flag {
        let _ = v
            .insert(
                __terrane_raised(
                    || -> Result<_, crate::TerraneForeignError> {
                        {
                            let value = match std::panic::catch_unwind(
                                std::panic::AssertUnwindSafe(|| -> Result<
                                    _,
                                    crate::TerraneForeignError,
                                > { Ok((&h).view()) }),
                            ) {
                                Ok(result) => result?,
                                Err(payload) => {
                                    return Err(
                                        crate::__terrane_dependency_panic(
                                            payload,
                                            "terrane-query-witness",
                                            "terrane_query_witness::Holder::view",
                                        ),
                                    );
                                }
                            };
                            Ok::<_, crate::TerraneForeignError>(value)
                        }
                    }(),

                        446 /* terrane-site: tests/integration/native-try-conditional-rewrite/case.trn:12:13-12:20 */,
                ),
            );
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &v.as_ref()
        .expect("flow-proven available binding") { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.size())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::View::size")), 447 /* terrane-site: tests/integration/native-try-conditional-rewrite/case.trn:13:13-13:20 */) } as
        u128) })
    );
}
fn test_scenario_terrane_native_try_conditional_rewrite() {
    exercise_terrane_native_try_conditional_rewrite(false);
    exercise_terrane_native_try_conditional_rewrite(true);
}
// Source: tests/integration/native-try-copy-finally-control/case.trn
// Namespace: native-try-copy-finally-control
fn test_scenario_terrane_native_try_copy_finally_control() {
    let h: Holder;
    let k: Holder;
    let mut v: terrane_query_witness::CopyView<'_>;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            448 /* terrane-site: tests/integration/native-try-copy-finally-control/case.trn:4:9-4:21 */,
    );
    k = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            449 /* terrane-site: tests/integration/native-try-copy-finally-control/case.trn:5:9-5:21 */,
    );
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).copy_view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::copy_view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            450 /* terrane-site: tests/integration/native-try-copy-finally-control/case.trn:6:9-6:21 */,
    );
    let mut __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            println!(
                "{}", terrane_scalar_support::scalar_text(&__terrane_raised_completion!(|
                | -> Result < _, crate ::TerraneForeignError > { { let value = match
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
                crate ::TerraneForeignError > { Ok(v.size()) })) { Ok(result) => result
                ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
                "terrane-query-witness", "terrane_query_witness::CopyView::size")) };
                Ok:: < _, crate ::TerraneForeignError >
                (terrane_int_support::Int::from_u128(value as u128)) } } (),
                451 /* terrane-site: tests/integration/native-try-copy-finally-control/case.trn:8:17-8:24 */))
            );
            v = __terrane_raised_completion!(
                | | -> Result < _, crate ::TerraneForeignError > { { let value = match
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
                crate ::TerraneForeignError > { Ok((&k).copy_view()) })) { Ok(result) =>
                result ?, Err(payload) => return Err(crate
                ::__terrane_dependency_panic(payload, "terrane-query-witness",
                "terrane_query_witness::Holder::copy_view")) }; Ok:: < _, crate
                ::TerraneForeignError > (value) } } (), 452 /* terrane-site: tests/integration/native-try-copy-finally-control/case.trn:9:13-9:25 */
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0 {
                    return TerraneCompletion::Error(__terrane_error_0);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    let __terrane_finally_0: TerraneCompletion<()> = (|| {
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised_completion!(| |
            -> Result < _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(v.size()) })) { Ok(result) => result ?,
            Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: <
            _, crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value
            as u128)) } } (), 453 /* terrane-site: tests/integration/native-try-copy-finally-control/case.trn:11:17-11:24 */))
        );
        TerraneCompletion::Normal
    })();
    match __terrane_finally_0 {
        TerraneCompletion::Normal => {}
        replacement => __terrane_completion_0 = replacement,
    }
    match __terrane_completion_0 {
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
        ::TerraneForeignError > { Ok(v.size()) })) { Ok(result) => result ?, Err(payload)
        => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: < _,
        crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
        u128)) } } (), 454 /* terrane-site: tests/integration/native-try-copy-finally-control/case.trn:12:13-12:20 */))
    );
}
// Source: tests/integration/native-try-finally-dominating-rewrite/case.trn
// Namespace: native-try-finally-dominating-rewrite
fn test_scenario_terrane_native_try_finally_dominating_rewrite() {
    let h: Holder;
    let mut v: Option<terrane_query_witness::View<'_>> = None;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            455 /* terrane-site: tests/integration/native-try-finally-dominating-rewrite/case.trn:4:9-4:21 */,
    );
    let _ = v
        .insert(
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > { Ok((&h).view()) }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-query-witness",
                                        "terrane_query_witness::Holder::view",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),

                    456 /* terrane-site: tests/integration/native-try-finally-dominating-rewrite/case.trn:5:9-5:16 */,
            ),
        );
    let mut __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            println!(
                "{}", terrane_scalar_support::scalar_text(&__terrane_raised_completion!(|
                | -> Result < _, crate ::TerraneForeignError > { { let value = match
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
                crate ::TerraneForeignError > { Ok(v.take()
                .expect("flow-proven availability").into_size()) })) { Ok(result) =>
                result ?, Err(payload) => return Err(crate
                ::__terrane_dependency_panic(payload, "terrane-query-witness",
                "terrane_query_witness::View::into_size")) }; Ok:: < _, crate
                ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
                u128)) } } (), 457 /* terrane-site: tests/integration/native-try-finally-dominating-rewrite/case.trn:7:17-7:29 */))
            );
            let _ = v
                .insert(
                    __terrane_raised_completion!(
                        | | -> Result < _, crate ::TerraneForeignError > { { let value =
                        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
                        -> Result < _, crate ::TerraneForeignError > { Ok((&h).view())
                        })) { Ok(result) => result ?, Err(payload) => return Err(crate
                        ::__terrane_dependency_panic(payload, "terrane-query-witness",
                        "terrane_query_witness::Holder::view")) }; Ok:: < _, crate
                        ::TerraneForeignError > (value) } } (), 458 /* terrane-site: tests/integration/native-try-finally-dominating-rewrite/case.trn:8:13-8:20 */
                    ),
                );
            let _ = &v;
            TerraneCompletion::Normal
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0 {
                    return TerraneCompletion::Error(__terrane_error_0);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    let __terrane_finally_0: TerraneCompletion<()> = (|| {
        let _ = v
            .insert(
                __terrane_raised_completion!(
                    | | -> Result < _, crate ::TerraneForeignError > { { let value =
                    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
                    Result < _, crate ::TerraneForeignError > { Ok((&h).view()) })) {
                    Ok(result) => result ?, Err(payload) => return Err(crate
                    ::__terrane_dependency_panic(payload, "terrane-query-witness",
                    "terrane_query_witness::Holder::view")) }; Ok:: < _, crate
                    ::TerraneForeignError > (value) } } (), 459 /* terrane-site: tests/integration/native-try-finally-dominating-rewrite/case.trn:10:13-10:20 */
                ),
            );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{
            terrane_int_support::Int::from_u128(match &v.as_ref()
            .expect("flow-proven available binding") { __terrane_receiver =>
            __terrane_raised_completion!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(||
            __terrane_receiver.size())).map_err(| payload | crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::View::size")), 460 /* terrane-site: tests/integration/native-try-finally-dominating-rewrite/case.trn:11:17-11:24 */)
            } as u128) })
        );
        TerraneCompletion::Normal
    })();
    match __terrane_finally_0 {
        TerraneCompletion::Normal => {}
        replacement => __terrane_completion_0 = replacement,
    }
    match __terrane_completion_0 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
}
// Source: tests/integration/native-try-finally-rewrite-control/case.trn
// Namespace: native-try-finally-rewrite-control
fn test_scenario_terrane_native_try_finally_rewrite_control() {
    let h: Holder;
    let mut v: Option<terrane_query_witness::View<'_>> = None;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            461 /* terrane-site: tests/integration/native-try-finally-rewrite-control/case.trn:4:9-4:21 */,
    );
    let _ = v
        .insert(
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > { Ok((&h).view()) }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-query-witness",
                                        "terrane_query_witness::Holder::view",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),

                    462 /* terrane-site: tests/integration/native-try-finally-rewrite-control/case.trn:5:9-5:16 */,
            ),
        );
    let mut __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            println!("{}", terrane_scalar_support::scalar_text(&0));
            TerraneCompletion::Normal
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0 {
                    return TerraneCompletion::Error(__terrane_error_0);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    let __terrane_finally_0: TerraneCompletion<()> = (|| {
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised_completion!(| |
            -> Result < _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(v.take()
            .expect("flow-proven availability").into_size()) })) { Ok(result) => result
            ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-query-witness", "terrane_query_witness::View::into_size")) }; Ok:: <
            _, crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value
            as u128)) } } (), 463 /* terrane-site: tests/integration/native-try-finally-rewrite-control/case.trn:9:17-9:29 */))
        );
        let _ = v
            .insert(
                __terrane_raised_completion!(
                    | | -> Result < _, crate ::TerraneForeignError > { { let value =
                    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
                    Result < _, crate ::TerraneForeignError > { Ok((&h).view()) })) {
                    Ok(result) => result ?, Err(payload) => return Err(crate
                    ::__terrane_dependency_panic(payload, "terrane-query-witness",
                    "terrane_query_witness::Holder::view")) }; Ok:: < _, crate
                    ::TerraneForeignError > (value) } } (), 464 /* terrane-site: tests/integration/native-try-finally-rewrite-control/case.trn:10:13-10:20 */
                ),
            );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{
            terrane_int_support::Int::from_u128(match &v.as_ref()
            .expect("flow-proven available binding") { __terrane_receiver =>
            __terrane_raised_completion!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(||
            __terrane_receiver.size())).map_err(| payload | crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::View::size")), 465 /* terrane-site: tests/integration/native-try-finally-rewrite-control/case.trn:11:17-11:24 */)
            } as u128) })
        );
        TerraneCompletion::Normal
    })();
    match __terrane_finally_0 {
        TerraneCompletion::Normal => {}
        replacement => __terrane_completion_0 = replacement,
    }
    match __terrane_completion_0 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
}
// Source: tests/integration/native-try-local-consume/case.trn
// Namespace: native-try-local-consume
fn test_scenario_terrane_native_try_local_consume() {
    let h: Holder;
    let mut v: Option<terrane_query_witness::View<'_>> = None;
    let mut i: terrane_int_support::Int;
    let mut next: Option<terrane_query_witness::View<'_>> = None;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            466 /* terrane-site: tests/integration/native-try-local-consume/case.trn:4:9-4:21 */,
    );
    let mut __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            let _ = v
                .insert(
                    __terrane_raised_completion!(
                        | | -> Result < _, crate ::TerraneForeignError > { { let value =
                        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
                        -> Result < _, crate ::TerraneForeignError > { Ok((&h).view())
                        })) { Ok(result) => result ?, Err(payload) => return Err(crate
                        ::__terrane_dependency_panic(payload, "terrane-query-witness",
                        "terrane_query_witness::Holder::view")) }; Ok:: < _, crate
                        ::TerraneForeignError > (value) } } (), 467 /* terrane-site: tests/integration/native-try-local-consume/case.trn:6:13-6:20 */
                    ),
                );
            println!(
                "{}", terrane_scalar_support::scalar_text(&__terrane_raised_completion!(|
                | -> Result < _, crate ::TerraneForeignError > { { let value = match
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
                crate ::TerraneForeignError > { Ok(v.take()
                .expect("flow-proven availability").into_size()) })) { Ok(result) =>
                result ?, Err(payload) => return Err(crate
                ::__terrane_dependency_panic(payload, "terrane-query-witness",
                "terrane_query_witness::View::into_size")) }; Ok:: < _, crate
                ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
                u128)) } } (), 468 /* terrane-site: tests/integration/native-try-local-consume/case.trn:7:17-7:29 */))
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0 {
                    return TerraneCompletion::Error(__terrane_error_0);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    let __terrane_finally_0: TerraneCompletion<()> = (|| {
        println!("{}", terrane_scalar_support::scalar_text(&9));
        TerraneCompletion::Normal
    })();
    match __terrane_finally_0 {
        TerraneCompletion::Normal => {}
        replacement => __terrane_completion_0 = replacement,
    }
    match __terrane_completion_0 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    i = terrane_int_support::Int::from(0_i128);
    while i < terrane_int_support::Int::from(2_i128) {
        let mut __terrane_completion_1: TerraneCompletion<()> = (|| {
            let __terrane_try_1: TerraneCompletion<()> = (|| {
                let _ = next
                    .insert(
                        __terrane_raised_completion!(
                            | | -> Result < _, crate ::TerraneForeignError > { { let
                            value = match
                            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
                            Result < _, crate ::TerraneForeignError > { Ok((&h).view())
                            })) { Ok(result) => result ?, Err(payload) => return
                            Err(crate ::__terrane_dependency_panic(payload,
                            "terrane-query-witness",
                            "terrane_query_witness::Holder::view")) }; Ok:: < _, crate
                            ::TerraneForeignError > (value) } } (),
                            469 /* terrane-site: tests/integration/native-try-local-consume/case.trn:13:20-13:27 */
                        ),
                    );
                println!(
                    "{}",
                    terrane_scalar_support::scalar_text(&__terrane_raised_completion!(| |
                    -> Result < _, crate ::TerraneForeignError > { { let value = match
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result <
                    _, crate ::TerraneForeignError > { Ok(next.take()
                    .expect("flow-proven availability").into_size()) })) { Ok(result) =>
                    result ?, Err(payload) => return Err(crate
                    ::__terrane_dependency_panic(payload, "terrane-query-witness",
                    "terrane_query_witness::View::into_size")) }; Ok:: < _, crate
                    ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
                    u128)) } } (), 470 /* terrane-site: tests/integration/native-try-local-consume/case.trn:14:21-14:36 */))
                );
                TerraneCompletion::Normal
            })();
            match __terrane_try_1 {
                TerraneCompletion::Return(value) => {
                    return TerraneCompletion::Return(value);
                }
                TerraneCompletion::Break => return TerraneCompletion::Break,
                TerraneCompletion::Continue => return TerraneCompletion::Continue,
                TerraneCompletion::Normal => {}
                TerraneCompletion::Error(__terrane_error_1) => {
                    let mut __terrane_handled_1 = false;
                    if !__terrane_handled_1 {
                        return TerraneCompletion::Error(__terrane_error_1);
                    }
                }
            }
            TerraneCompletion::Normal
        })();
        let __terrane_finally_1: TerraneCompletion<()> = (|| {
            println!("{}", terrane_scalar_support::scalar_text(&8));
            TerraneCompletion::Normal
        })();
        match __terrane_finally_1 {
            TerraneCompletion::Normal => {}
            replacement => __terrane_completion_1 = replacement,
        }
        match __terrane_completion_1 {
            TerraneCompletion::Normal => {}
            TerraneCompletion::Return(value) => return value,
            TerraneCompletion::Error(error) => __terrane_uncaught(error),
            TerraneCompletion::Break => break,
            TerraneCompletion::Continue => {
                __terrane_generated_defect("non-continuing try produced continue")
            }
        }
        i = &i + &terrane_int_support::Int::from(1_i128);
    }
}
// Source: tests/integration/native-try-outer-holder-argument/case.trn
// Namespace: native-try-outer-holder-argument
fn consume(value: Holder) {
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(value.into_label_len()) })) { Ok(result) => result
        ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-query-witness", "terrane_query_witness::Holder::into_label_len")) };
        Ok:: < _, crate ::TerraneForeignError >
        (terrane_int_support::Int::from_u128(value as u128)) } } (),
        471 /* terrane-site: tests/integration/native-try-outer-holder-argument/case.trn:4:13-4:34 */))
    );
}
fn test_scenario_terrane_native_try_outer_holder_argument() {
    let mut h: Option<Holder> = None;
    let _ = h
        .insert(
            __terrane_raised(
                terrane_static_trn_486f6c646572_new(),

                    472 /* terrane-site: tests/integration/native-try-outer-holder-argument/case.trn:6:9-6:21 */,
            ),
        );
    let mut __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            consume(h.take().expect("flow-proven availability"));
            let _ = h
                .insert(
                    __terrane_raised_completion!(
                        terrane_static_trn_486f6c646572_new(), 473 /* terrane-site: tests/integration/native-try-outer-holder-argument/case.trn:9:13-9:25 */
                    ),
                );
            TerraneCompletion::Normal
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0 {
                    return TerraneCompletion::Error(__terrane_error_0);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    let __terrane_finally_0: TerraneCompletion<()> = (|| {
        println!("{}", terrane_scalar_support::scalar_text(&9));
        TerraneCompletion::Normal
    })();
    match __terrane_finally_0 {
        TerraneCompletion::Normal => {}
        replacement => __terrane_completion_0 = replacement,
    }
    match __terrane_completion_0 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &h.as_ref()
        .expect("flow-proven available binding") { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 474 /* terrane-site: tests/integration/native-try-outer-holder-argument/case.trn:12:13-12:25 */) } as
        u128) })
    );
}
// Source: tests/integration/native-try-outer-holder-loop/case.trn
// Namespace: native-try-outer-holder-loop
fn test_scenario_terrane_native_try_outer_holder_loop() {
    let mut h: Option<Holder> = None;
    let mut i: terrane_int_support::Int;
    let _ = h
        .insert(
            __terrane_raised(
                terrane_static_trn_486f6c646572_new(),

                    475 /* terrane-site: tests/integration/native-try-outer-holder-loop/case.trn:4:9-4:21 */,
            ),
        );
    i = terrane_int_support::Int::from(0_i128);
    while i < terrane_int_support::Int::from(2_i128) {
        let mut __terrane_completion_0: TerraneCompletion<()> = (|| {
            let __terrane_try_0: TerraneCompletion<()> = (|| {
                println!(
                    "{}",
                    terrane_scalar_support::scalar_text(&__terrane_raised_completion!(| |
                    -> Result < _, crate ::TerraneForeignError > { { let value = match
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result <
                    _, crate ::TerraneForeignError > { Ok(h.take()
                    .expect("flow-proven availability").into_label_len()) })) {
                    Ok(result) => result ?, Err(payload) => return Err(crate
                    ::__terrane_dependency_panic(payload, "terrane-query-witness",
                    "terrane_query_witness::Holder::into_label_len")) }; Ok:: < _, crate
                    ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
                    u128)) } } (), 476 /* terrane-site: tests/integration/native-try-outer-holder-loop/case.trn:8:21-8:38 */))
                );
                let _ = h
                    .insert(
                        __terrane_raised_completion!(
                            terrane_static_trn_486f6c646572_new(),
                            477 /* terrane-site: tests/integration/native-try-outer-holder-loop/case.trn:9:17-9:29 */
                        ),
                    );
                TerraneCompletion::Normal
            })();
            match __terrane_try_0 {
                TerraneCompletion::Return(value) => {
                    return TerraneCompletion::Return(value);
                }
                TerraneCompletion::Break => return TerraneCompletion::Break,
                TerraneCompletion::Continue => return TerraneCompletion::Continue,
                TerraneCompletion::Normal => {}
                TerraneCompletion::Error(__terrane_error_0) => {
                    let mut __terrane_handled_0 = false;
                    if !__terrane_handled_0 {
                        return TerraneCompletion::Error(__terrane_error_0);
                    }
                }
            }
            TerraneCompletion::Normal
        })();
        let __terrane_finally_0: TerraneCompletion<()> = (|| {
            println!("{}", terrane_scalar_support::scalar_text(&9));
            TerraneCompletion::Normal
        })();
        match __terrane_finally_0 {
            TerraneCompletion::Normal => {}
            replacement => __terrane_completion_0 = replacement,
        }
        match __terrane_completion_0 {
            TerraneCompletion::Normal => {}
            TerraneCompletion::Return(value) => return value,
            TerraneCompletion::Error(error) => __terrane_uncaught(error),
            TerraneCompletion::Break => break,
            TerraneCompletion::Continue => {
                __terrane_generated_defect("non-continuing try produced continue")
            }
        }
        i = &i + &terrane_int_support::Int::from(1_i128);
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &h.as_ref()
        .expect("flow-proven available binding") { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 478 /* terrane-site: tests/integration/native-try-outer-holder-loop/case.trn:13:13-13:25 */) } as
        u128) })
    );
}
// Source: tests/integration/native-try-outer-holder-once/case.trn
// Namespace: native-try-outer-holder-once
fn test_scenario_terrane_native_try_outer_holder_once() {
    let mut h: Option<Holder> = None;
    let _ = h
        .insert(
            __terrane_raised(
                terrane_static_trn_486f6c646572_new(),

                    479 /* terrane-site: tests/integration/native-try-outer-holder-once/case.trn:4:9-4:21 */,
            ),
        );
    let mut __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            println!(
                "{}", terrane_scalar_support::scalar_text(&__terrane_raised_completion!(|
                | -> Result < _, crate ::TerraneForeignError > { { let value = match
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
                crate ::TerraneForeignError > { Ok(h.take()
                .expect("flow-proven availability").into_label_len()) })) { Ok(result) =>
                result ?, Err(payload) => return Err(crate
                ::__terrane_dependency_panic(payload, "terrane-query-witness",
                "terrane_query_witness::Holder::into_label_len")) }; Ok:: < _, crate
                ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
                u128)) } } (), 480 /* terrane-site: tests/integration/native-try-outer-holder-once/case.trn:6:17-6:34 */))
            );
            let _ = h
                .insert(
                    __terrane_raised_completion!(
                        terrane_static_trn_486f6c646572_new(), 481 /* terrane-site: tests/integration/native-try-outer-holder-once/case.trn:7:13-7:25 */
                    ),
                );
            TerraneCompletion::Normal
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0 {
                    return TerraneCompletion::Error(__terrane_error_0);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    let __terrane_finally_0: TerraneCompletion<()> = (|| {
        println!("{}", terrane_scalar_support::scalar_text(&9));
        TerraneCompletion::Normal
    })();
    match __terrane_finally_0 {
        TerraneCompletion::Normal => {}
        replacement => __terrane_completion_0 = replacement,
    }
    match __terrane_completion_0 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &h.as_ref()
        .expect("flow-proven available binding") { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.label_len())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::Holder::label_len")), 482 /* terrane-site: tests/integration/native-try-outer-holder-once/case.trn:10:13-10:25 */) } as
        u128) })
    );
}
// Source: tests/integration/native-try-unconditional-rewrite-control/case.trn
// Namespace: native-try-unconditional-rewrite-control
fn test_scenario_terrane_native_try_unconditional_rewrite_control() {
    let h: Holder;
    let k: Holder;
    let mut v: Option<terrane_query_witness::View<'_>> = None;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            483 /* terrane-site: tests/integration/native-try-unconditional-rewrite-control/case.trn:4:9-4:21 */,
    );
    k = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            484 /* terrane-site: tests/integration/native-try-unconditional-rewrite-control/case.trn:5:9-5:21 */,
    );
    let _ = v
        .insert(
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > { Ok((&h).view()) }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-query-witness",
                                        "terrane_query_witness::Holder::view",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),

                    485 /* terrane-site: tests/integration/native-try-unconditional-rewrite-control/case.trn:6:9-6:16 */,
            ),
        );
    let mut __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            println!(
                "{}", terrane_scalar_support::scalar_text(&__terrane_raised_completion!(|
                | -> Result < _, crate ::TerraneForeignError > { { let value = match
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
                crate ::TerraneForeignError > { Ok(v.take()
                .expect("flow-proven availability").into_size()) })) { Ok(result) =>
                result ?, Err(payload) => return Err(crate
                ::__terrane_dependency_panic(payload, "terrane-query-witness",
                "terrane_query_witness::View::into_size")) }; Ok:: < _, crate
                ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
                u128)) } } (), 486 /* terrane-site: tests/integration/native-try-unconditional-rewrite-control/case.trn:8:17-8:29 */))
            );
            let _ = v
                .insert(
                    __terrane_raised_completion!(
                        | | -> Result < _, crate ::TerraneForeignError > { { let value =
                        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
                        -> Result < _, crate ::TerraneForeignError > { Ok((&h).view())
                        })) { Ok(result) => result ?, Err(payload) => return Err(crate
                        ::__terrane_dependency_panic(payload, "terrane-query-witness",
                        "terrane_query_witness::Holder::view")) }; Ok:: < _, crate
                        ::TerraneForeignError > (value) } } (), 487 /* terrane-site: tests/integration/native-try-unconditional-rewrite-control/case.trn:9:13-9:20 */
                    ),
                );
            let _ = &v;
            TerraneCompletion::Normal
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0 {
                    return TerraneCompletion::Error(__terrane_error_0);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    let __terrane_finally_0: TerraneCompletion<()> = (|| {
        println!("{}", terrane_scalar_support::scalar_text(&1));
        TerraneCompletion::Normal
    })();
    match __terrane_finally_0 {
        TerraneCompletion::Normal => {}
        replacement => __terrane_completion_0 = replacement,
    }
    match __terrane_completion_0 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    let _ = v
        .insert(
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > { Ok((&k).view()) }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-query-witness",
                                        "terrane_query_witness::Holder::view",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),

                    488 /* terrane-site: tests/integration/native-try-unconditional-rewrite-control/case.trn:12:9-12:16 */,
            ),
        );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &v.as_ref()
        .expect("flow-proven available binding") { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.size())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::View::size")), 489 /* terrane-site: tests/integration/native-try-unconditional-rewrite-control/case.trn:13:13-13:20 */)
        } as u128) })
    );
}
// Source: tests/integration/native-typed-metadata/case.trn
// Namespace: native-typed-metadata
fn own_label(record: &TypedRecord) -> MetadataText {
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            <terrane_query_witness::MetadataText as core::clone::Clone>::clone(
                                &<terrane_query_witness::TypedRecord as terrane_query_witness::Describe>::raw_label(
                                    &*record,
                                ),
                            ),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::MetadataText::clone",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            490 /* terrane-site: tests/integration/native-typed-metadata/case.trn:6:12-6:38 */,
    );
}
fn type_name(record: &TypedRecord) -> String {
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            <terrane_query_witness::TypedRecord as terrane_query_witness::Describe>::type_name(
                                &*record,
                            ),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::TypedRecord::type_name",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value.to_owned())
            }
        }(),

            491 /* terrane-site: tests/integration/native-typed-metadata/case.trn:9:12-9:29 */,
    );
}
fn snapshot(
    request: &MetadataRequest,
) -> terrane_query_witness::MetadataTable<terrane_query_witness::MetadataText> {
    let captured: terrane_query_witness::MetadataTable<
        terrane_query_witness::MetadataText,
    >;
    captured = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            <terrane_query_witness::MetadataTable<
                                MetadataText,
                            > as core::clone::Clone>::clone(&(&*request).metadata()),
                        )
                    }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::MetadataTable::clone",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            492 /* terrane-site: tests/integration/native-typed-metadata/case.trn:12:46-12:72 */,
    );
    return captured;
}
fn snapshot_text(
    captured: &terrane_query_witness::MetadataTable<terrane_query_witness::MetadataText>,
) -> String {
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&*captured).snapshot_text()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::MetadataTable::snapshot_text",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value.to_owned())
            }
        }(),

            493 /* terrane-site: tests/integration/native-typed-metadata/case.trn:16:12-16:35 */,
    );
}
fn own_found(value: &MetadataText) -> String {
    return __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&*value).contents()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::MetadataText::contents",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value.to_owned())
            }
        }(),

            494 /* terrane-site: tests/integration/native-typed-metadata/case.trn:19:12-19:27 */,
    );
}
fn find_text(
    record: std::sync::Arc<TerraneSharedCell<TypedRecord>>,
    key: &String,
) -> Option<String> {
    return {
        let __terrane_owner_3 = &record;
        let __terrane_native_guard_4 = __terrane_owner_3
            .lock()
            .expect("shared reference lock poisoned");
        let __terrane_shared_argument_0 = &*key;
        let __terrane_native_view_798 = __terrane_raised(
            std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok(__terrane_native_guard_4.find(__terrane_shared_argument_0)) }),
                )
                .unwrap_or_else(|payload| Err(
                    crate::__terrane_dependency_panic(
                        payload,
                        "terrane-query-witness",
                        "terrane_query_witness::TypedRecord::find",
                    ),
                )),

                495 /* terrane-site: tests/integration/native-typed-metadata/case.trn:22:13-22:29 */,
        );
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok(
                                __terrane_native_view_798
                                    .map({
                                        move |borrowed_argument_0| {
                                            own_found(borrowed_argument_0)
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

                496 /* terrane-site: tests/integration/native-typed-metadata/case.trn:22:12-22:45 */,
        )
    };
}
fn find_text_aliased(
    record: std::sync::Arc<TerraneSharedCell<TypedRecord>>,
    key: &String,
) -> Option<String> {
    return {
        let __terrane_owner_8 = &record;
        let __terrane_native_guard_9 = __terrane_owner_8
            .lock()
            .expect("shared reference lock poisoned");
        let __terrane_shared_argument_0 = &*key;
        let __terrane_native_view_930 = __terrane_raised(
            std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > {
                        Ok(
                            __terrane_native_guard_9
                                .find_aliased(__terrane_shared_argument_0),
                        )
                    }),
                )
                .unwrap_or_else(|payload| Err(
                    crate::__terrane_dependency_panic(
                        payload,
                        "terrane-query-witness",
                        "terrane_query_witness::TypedRecord::find_aliased",
                    ),
                )),

                497 /* terrane-site: tests/integration/native-typed-metadata/case.trn:25:13-25:37 */,
        );
        __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > {
                            Ok(
                                __terrane_native_view_930
                                    .map({
                                        move |borrowed_argument_0| {
                                            own_found(borrowed_argument_0)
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

                498 /* terrane-site: tests/integration/native-typed-metadata/case.trn:25:12-25:53 */,
        )
    };
}
fn byte_lengths(value: &MetadataText) {
    println!(
        "{}", terrane_scalar_support::scalar_text(&(__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok((&* value).contents()) })) { Ok(result) => result ?,
        Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-query-witness", "terrane_query_witness::MetadataText::contents")) };
        Ok:: < _, crate ::TerraneForeignError > (value) } } (), 499 /* terrane-site: tests/integration/native-typed-metadata/case.trn:28:13-28:28 */).len() as i128))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&(__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok((&* value).bytes()) })) { Ok(result) => result ?,
        Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-query-witness", "terrane_query_witness::MetadataText::bytes")) }; Ok:: <
        _, crate ::TerraneForeignError > (value) } } (), 500 /* terrane-site: tests/integration/native-typed-metadata/case.trn:29:13-29:25 */).len() as i128))
    );
}
fn test_scenario_terrane_native_typed_metadata() {
    let record: TypedRecord;
    let owned: MetadataText;
    let request: MetadataRequest;
    let captured: terrane_query_witness::MetadataTable<
        terrane_query_witness::MetadataText,
    >;
    let shared_record: std::sync::Arc<TerraneSharedCell<TypedRecord>>;
    let key: String;
    let found: Option<String>;
    let missing: String;
    let aliased: Option<String>;
    let panicking: String;
    let mut unexpected: Option<Option<String>> = None;
    let mut failure: Option<TerraneError> = None;
    let found_again: Option<String>;
    let multibyte_record: TypedRecord;
    let multibyte: MetadataText;
    record = __terrane_raised(
        terrane_static_trn_54797065645265636f7264_new("record label"),

            501 /* terrane-site: tests/integration/native-typed-metadata/case.trn:32:14-32:46 */,
    );
    println!("{}", terrane_scalar_support::scalar_text(&type_name(&record)));
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_raised(terrane_static_trn_4d6574616461746154657874_copies(),
        502 /* terrane-site: tests/integration/native-typed-metadata/case.trn:34:13-34:34 */))
    );
    owned = own_label(&record);
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok((&owned).contents()) })) { Ok(result) => result ?,
        Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-query-witness", "terrane_query_witness::MetadataText::contents")) };
        Ok:: < _, crate ::TerraneForeignError > (value.to_owned()) } } (),
        503 /* terrane-site: tests/integration/native-typed-metadata/case.trn:36:13-36:28 */))
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_raised(terrane_static_trn_4d6574616461746154657874_copies(),
        504 /* terrane-site: tests/integration/native-typed-metadata/case.trn:37:13-37:34 */))
    );
    request = __terrane_raised(
        terrane_static_trn_4d6574616461746152657175657374_new("snapshot label"),

            505 /* terrane-site: tests/integration/native-typed-metadata/case.trn:38:15-38:53 */,
    );
    captured = snapshot(&request);
    println!("{}", terrane_scalar_support::scalar_text(&snapshot_text(&captured)));
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_raised(terrane_static_trn_4d6574616461746154657874_copies(),
        506 /* terrane-site: tests/integration/native-typed-metadata/case.trn:41:13-41:34 */))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0 =
        false; let __terrane_native_view_1495 =
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
        Result < _, crate ::TerraneForeignError > { Ok((&record)
        .metadata(__terrane_conversion_input_0)) })).unwrap_or_else(| payload | Err(crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::TypedRecord::metadata"))), 507 /* terrane-site: tests/integration/native-typed-metadata/case.trn:42:14-42:36 */); { let
        __terrane_native_input_0 = &__terrane_native_view_1495; __terrane_raised(| | ->
        Result < _, crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(< terrane_query_witness::MetadataText >
        ::contents(__terrane_native_input_0)) })) { Ok(result) => result ?, Err(payload)
        => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-query-witness", "terrane_query_witness::MetadataText::contents")) };
        Ok:: < _, crate ::TerraneForeignError > (value.to_owned()) } } (),
        508 /* terrane-site: tests/integration/native-typed-metadata/case.trn:42:13-42:47 */) } })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0 =
        true; let __terrane_native_view_1543 =
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
        Result < _, crate ::TerraneForeignError > { Ok((&record)
        .metadata(__terrane_conversion_input_0)) })).unwrap_or_else(| payload | Err(crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::TypedRecord::metadata"))), 509 /* terrane-site: tests/integration/native-typed-metadata/case.trn:43:14-43:35 */); { let
        __terrane_native_input_0 = &__terrane_native_view_1543; __terrane_raised(| | ->
        Result < _, crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(< terrane_query_witness::MetadataText >
        ::contents(__terrane_native_input_0)) })) { Ok(result) => result ?, Err(payload)
        => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-query-witness", "terrane_query_witness::MetadataText::contents")) };
        Ok:: < _, crate ::TerraneForeignError > (value.to_owned()) } } (),
        510 /* terrane-site: tests/integration/native-typed-metadata/case.trn:43:13-43:46 */) } })
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_raised(terrane_static_trn_4d6574616461746154657874_copies(),
        511 /* terrane-site: tests/integration/native-typed-metadata/case.trn:44:13-44:34 */))
    );
    shared_record = std::sync::Arc::new(
        TerraneSharedCell::new(
            __terrane_raised(
                terrane_static_trn_54797065645265636f7264_new("record label"),

                    512 /* terrane-site: tests/integration/native-typed-metadata/case.trn:45:33-45:65 */,
            ),
        ),
    );
    key = String::from("record label");
    found = find_text(shared_record.clone(), &key);
    if (&found).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&match &found { Some(value) =>
            value, _ => unreachable!("flow-proven storage refinement") })
        );
    }
    missing = String::from("other");
    println!(
        "{}", terrane_scalar_support::scalar_text(&find_text(shared_record.clone(),
        &missing).is_none())
    );
    aliased = find_text_aliased(shared_record.clone(), &key);
    if (&aliased).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&match &aliased { Some(value) =>
            value, _ => unreachable!("flow-proven storage refinement") })
        );
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&find_text_aliased(shared_record
        .clone(), &missing).is_none())
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_raised(terrane_static_trn_4d6574616461746154657874_copies(),
        513 /* terrane-site: tests/integration/native-typed-metadata/case.trn:56:13-56:34 */))
    );
    panicking = String::from("panic");
    let __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            let _ = unexpected
                .insert({
                    let __terrane_owner_13 = &shared_record;
                    let __terrane_native_guard_14 = __terrane_owner_13
                        .lock()
                        .expect("shared reference lock poisoned");
                    let __terrane_shared_argument_0 = &panicking;
                    let __terrane_native_view_2126 = __terrane_raised_completion!(
                        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
                        Result < _, crate ::TerraneForeignError > {
                        Ok(__terrane_native_guard_14.find(__terrane_shared_argument_0))
                        })).unwrap_or_else(| payload | Err(crate
                        ::__terrane_dependency_panic(payload, "terrane-query-witness",
                        "terrane_query_witness::TypedRecord::find"))),
                        514 /* terrane-site: tests/integration/native-typed-metadata/case.trn:59:35-59:64 */
                    );
                    __terrane_raised_completion!(
                        | | -> Result < _, crate ::TerraneForeignError > { { let value =
                        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
                        -> Result < _, crate ::TerraneForeignError > {
                        Ok(__terrane_native_view_2126.map({ move | borrowed_argument_0 |
                        { own_found(borrowed_argument_0) } })) })) { Ok(result) => result
                        ?, Err(payload) => return Err(crate
                        ::__terrane_dependency_panic(payload, "std",
                        "std::option::Option::map")) }; Ok:: < _, crate
                        ::TerraneForeignError > (value) } } (), 515 /* terrane-site: tests/integration/native-typed-metadata/case.trn:59:34-59:80 */
                    )
                });
            println!(
                "{}", terrane_scalar_support::scalar_text(&unexpected.as_ref()
                .expect("flow-proven available binding").is_none())
            );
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
                        == TerraneErrorKind::Custom(DescriptorId(1))
                {
                    __terrane_handled_0 = true;
                    let _ = failure.insert(__terrane_error_0.clone());
                    println!(
                        "{}", terrane_scalar_support::scalar_text(&{ let
                        __terrane_error_text_15 = failure.as_ref()
                        .expect("flow-proven available binding").message(); let
                        __terrane_string_argument_0 = "TypedRecord::find";
                        __terrane_error_text_15.contains(std::convert::AsRef:: < str >
                        ::as_ref(&__terrane_string_argument_0)) })
                    );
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
    found_again = find_text(shared_record.clone(), &key);
    if (&found_again).is_some() {
        println!(
            "{}", terrane_scalar_support::scalar_text(&match &found_again { Some(value)
            => value, _ => unreachable!("flow-proven storage refinement") })
        );
    }
    multibyte_record = __terrane_raised(
        terrane_static_trn_54797065645265636f7264_new("café"),

            516 /* terrane-site: tests/integration/native-typed-metadata/case.trn:66:24-66:48 */,
    );
    multibyte = own_label(&multibyte_record);
    byte_lengths(&multibyte);
}
// Source: tests/integration/native-unordered-map-dead-lender-control/case.trn
// Namespace: native-unordered-map-dead-lender-control
fn test_scenario_terrane_native_unordered_map_dead_lender_control() {
    let mut holder: Holder;
    let mut unrelated: Holder;
    let mut values: terrane_collection_support::UnorderedMap<String, CopyView>;
    let mut key: String;
    let mut value: CopyView;
    holder = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            517 /* terrane-site: tests/integration/native-unordered-map-dead-lender-control/case.trn:6:14-6:26 */,
    );
    unrelated = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            518 /* terrane-site: tests/integration/native-unordered-map-dead-lender-control/case.trn:7:17-7:29 */,
    );
    values = terrane_collection_support::UnorderedMap::<String, CopyView>::new(vec![]);
    {
        let __terrane_collection_argument_0 = String::from("view");
        let __terrane_collection_argument_1 = __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > { Ok((&holder).copy_view()) }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-query-witness",
                                    "terrane_query_witness::Holder::copy_view",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),

                519 /* terrane-site: tests/integration/native-unordered-map-dead-lender-control/case.trn:9:26-9:43 */,
        );
        values.set(__terrane_collection_argument_0, __terrane_collection_argument_1);
    };
    let __terrane_iterable_0 = values;
    let mut __terrane_iterator_0 = terrane_collection_support::Iterable::terrane_iterator(
        &__terrane_iterable_0,
    );
    loop {
        let __terrane_item_0 = match __terrane_iterator_0.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        key = __terrane_item_0.key;
        let _ = &key;
        value = __terrane_item_0.value;
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(value.size()) })) { Ok(result) => result
            ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: <
            _, crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value
            as u128)) } } (), 520 /* terrane-site: tests/integration/native-unordered-map-dead-lender-control/case.trn:11:17-11:28 */))
        );
        {
            match &mut unrelated {
                __terrane_receiver => {
                    __terrane_raised(
                        std::panic::catch_unwind(
                                std::panic::AssertUnwindSafe(|| __terrane_receiver.bump()),
                            )
                            .map_err(|payload| crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::bump",
                            )),

                            521 /* terrane-site: tests/integration/native-unordered-map-dead-lender-control/case.trn:12:9-12:24 */,
                    )
                }
            }
        };
    }
    {
        match &mut holder {
            __terrane_receiver => {
                __terrane_raised(
                    std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| __terrane_receiver.bump()),
                        )
                        .map_err(|payload| crate::__terrane_dependency_panic(
                            payload,
                            "terrane-query-witness",
                            "terrane_query_witness::Holder::bump",
                        )),

                        522 /* terrane-site: tests/integration/native-unordered-map-dead-lender-control/case.trn:13:5-13:17 */,
                )
            }
        }
    };
}
// Source: tests/integration/native-view-list-rebind/case.trn
// Namespace: native-view-list-rebind
#[derive(Clone)]
pub struct Err {
    pub message: String,
}
impl Err {
    pub fn terrane_construct() -> Self {
        Self {
            message: String::from("failure"),
        }
    }
    pub fn render(&self) -> String {
        return self.message.clone();
    }
}
fn test_scenario_terrane_native_view_list_rebind() {
    let h: Holder;
    let mut v: terrane_query_witness::View<'_>;
    let mut values: terrane_collection_support::List<terrane_query_witness::View<'_>>;
    let no_read_holder: Holder;
    let mut no_read: terrane_query_witness::View<'_>;
    let mut no_read_list: terrane_collection_support::List<
        terrane_query_witness::View<'_>,
    >;
    let a: Holder;
    let mut old: terrane_query_witness::View<'_>;
    let mut other_values: terrane_collection_support::List<
        terrane_query_witness::View<'_>,
    >;
    let other: Holder;
    let mut fresh: terrane_query_witness::View<'_>;
    let literal: terrane_collection_support::List<terrane_query_witness::View<'_>>;
    let mut alias_value: terrane_query_witness::View<'_>;
    let alias_values: terrane_collection_support::List<terrane_query_witness::View<'_>>;
    let catch_holder: Holder;
    let other_lender: Holder;
    let mut unrelated: Holder;
    let mut catch_view: terrane_query_witness::CopyView<'_>;
    let mut catch_alias: terrane_query_witness::CopyView<'_>;
    let safe_holder: Holder;
    let safe_k: Holder;
    let mut safe_other: Holder;
    let safe_view: terrane_query_witness::CopyView<'_>;
    let mut safe_alias: terrane_query_witness::CopyView<'_>;
    h = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            523 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:12:9-12:21 */,
    );
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            524 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:13:9-13:16 */,
    );
    values = terrane_collection_support::List::<
        terrane_query_witness::View<'_>,
    >::new(
        vec![
            { let value : terrane_query_witness::View < '_ > = __terrane_raised(| | ->
            Result < _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((&h).view()) })) { Ok(result) => result ?,
            Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-query-witness", "terrane_query_witness::Holder::view")) }; Ok:: < _,
            crate ::TerraneForeignError > (value) } } (), 525 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:14:21-14:28 */); value }
        ],
    );
    {
        let __terrane_collection_argument_0 = v;
        values.push_unique(__terrane_collection_argument_0);
    };
    v = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&h).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            526 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:16:9-16:16 */,
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{
        terrane_int_support::Int::from_u128(match &v { __terrane_receiver =>
        __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
        __terrane_receiver.size())).map_err(| payload | crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::View::size")), 527 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:17:13-17:20 */) } as u128) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(values
        .length()))
    );
    no_read_holder = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            528 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:19:22-19:34 */,
    );
    no_read = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&no_read_holder).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            529 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:20:15-20:35 */,
    );
    no_read_list = terrane_collection_support::List::<
        terrane_query_witness::View<'_>,
    >::new(
        vec![
            { let value : terrane_query_witness::View < '_ > = __terrane_raised(| | ->
            Result < _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((&no_read_holder).view()) })) { Ok(result)
            => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::Holder::view")) }; Ok:: < _, crate
            ::TerraneForeignError > (value) } } (), 530 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:21:27-21:47 */); value }
        ],
    );
    {
        let __terrane_collection_argument_0 = no_read;
        no_read_list.push_unique(__terrane_collection_argument_0);
    };
    no_read = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&no_read_holder).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            531 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:23:15-23:35 */,
    );
    let _ = &no_read;
    a = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            532 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:24:9-24:21 */,
    );
    old = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&a).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            533 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:25:11-25:18 */,
    );
    other_values = terrane_collection_support::List::<
        terrane_query_witness::View<'_>,
    >::new(
        vec![
            { let value : terrane_query_witness::View < '_ > = __terrane_raised(| | ->
            Result < _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((&a).view()) })) { Ok(result) => result ?,
            Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-query-witness", "terrane_query_witness::Holder::view")) }; Ok:: < _,
            crate ::TerraneForeignError > (value) } } (), 534 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:26:27-26:34 */); value }
        ],
    );
    {
        let __terrane_collection_argument_0 = old;
        other_values.push_unique(__terrane_collection_argument_0);
    };
    other = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            535 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:28:13-28:25 */,
    );
    old = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&other).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            536 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:29:11-29:22 */,
    );
    let _ = &old;
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(other_values
        .length()))
    );
    fresh = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&a).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            537 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:31:13-31:20 */,
    );
    literal = terrane_collection_support::List::<
        terrane_query_witness::View<'_>,
    >::new(vec![{ let value : terrane_query_witness::View <'_ > = fresh; value }]);
    fresh = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&a).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            538 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:33:13-33:20 */,
    );
    let _ = &fresh;
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(literal
        .length()))
    );
    alias_value = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&a).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            539 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:35:19-35:26 */,
    );
    alias_values = terrane_collection_support::List::<
        terrane_query_witness::View<'_>,
    >::new(vec![{ let value : terrane_query_witness::View <'_ > = alias_value; value }]);
    alias_value = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&other).view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            540 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:37:19-37:30 */,
    );
    let _ = &alias_value;
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(alias_values
        .length()))
    );
    catch_holder = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            541 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:39:20-39:32 */,
    );
    other_lender = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            542 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:40:20-40:32 */,
    );
    unrelated = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            543 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:41:17-41:29 */,
    );
    catch_view = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&catch_holder).copy_view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::copy_view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            544 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:42:18-42:41 */,
    );
    catch_alias = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&catch_holder).copy_view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::copy_view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            545 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:43:19-43:42 */,
    );
    let __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            catch_view = __terrane_raised_completion!(
                | | -> Result < _, crate ::TerraneForeignError > { { let value = match
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
                crate ::TerraneForeignError > { Ok((&other_lender).copy_view()) })) {
                Ok(result) => result ?, Err(payload) => return Err(crate
                ::__terrane_dependency_panic(payload, "terrane-query-witness",
                "terrane_query_witness::Holder::copy_view")) }; Ok:: < _, crate
                ::TerraneForeignError > (value) } } (), 546 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:45:22-45:45 */
            );
            return TerraneCompletion::Error({
                let value = Err::terrane_construct();
                let rendered = value.render();
                let original = &value.message;
                let (message, rendered) = if &rendered == original {
                    (rendered, None)
                } else {
                    (original.clone(), Some(rendered))
                };
                TerraneError::raised_with_rendered_message(
                    TerraneErrorKind::Custom(DescriptorId(2)),
                    message,
                    rendered,

                        547 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:46:9-46:28 */,
                )
            });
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
                        == TerraneErrorKind::Custom(DescriptorId(2))
                {
                    __terrane_handled_0 = true;
                    catch_alias = catch_view;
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
    {
        match &mut unrelated {
            __terrane_receiver => {
                __terrane_raised(
                    std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| __terrane_receiver.bump()),
                        )
                        .map_err(|payload| crate::__terrane_dependency_panic(
                            payload,
                            "terrane-query-witness",
                            "terrane_query_witness::Holder::bump",
                        )),

                        548 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:49:5-49:20 */,
                )
            }
        }
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(catch_alias.size()) })) { Ok(result) => result ?,
        Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: < _,
        crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
        u128)) } } (), 549 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:50:13-50:30 */))
    );
    safe_holder = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            550 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:51:19-51:31 */,
    );
    safe_k = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            551 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:52:14-52:26 */,
    );
    safe_other = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            552 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:53:18-53:30 */,
    );
    safe_view = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&safe_holder).copy_view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::copy_view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            553 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:54:17-54:39 */,
    );
    safe_alias = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&safe_holder).copy_view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::copy_view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            554 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:55:18-55:40 */,
    );
    let __terrane_completion_1: TerraneCompletion<()> = (|| {
        let __terrane_try_1: TerraneCompletion<()> = (|| {
            let safe_view = __terrane_raised_completion!(
                | | -> Result < _, crate ::TerraneForeignError > { { let value = match
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
                crate ::TerraneForeignError > { Ok((&safe_k).copy_view()) })) {
                Ok(result) => result ?, Err(payload) => return Err(crate
                ::__terrane_dependency_panic(payload, "terrane-query-witness",
                "terrane_query_witness::Holder::copy_view")) }; Ok:: < _, crate
                ::TerraneForeignError > (value) } } (), 555 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:57:21-57:38 */
            );
            let _ = &safe_view;
            TerraneCompletion::Normal
        })();
        match __terrane_try_1 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_1) => {
                let mut __terrane_handled_1 = false;
                if !__terrane_handled_1 {
                    __terrane_handled_1 = true;
                    safe_alias = safe_view;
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
    {
        match &mut safe_other {
            __terrane_receiver => {
                __terrane_raised(
                    std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| __terrane_receiver.bump()),
                        )
                        .map_err(|payload| crate::__terrane_dependency_panic(
                            payload,
                            "terrane-query-witness",
                            "terrane_query_witness::Holder::bump",
                        )),

                        556 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:60:5-60:21 */,
                )
            }
        }
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > { Ok(safe_alias.size()) })) { Ok(result) => result ?,
        Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
        "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: < _,
        crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
        u128)) } } (), 557 /* terrane-site: tests/integration/native-view-list-rebind/case.trn:61:13-61:29 */))
    );
}
// Source: tests/integration/native-view-local-map-storage/case.trn
// Namespace: native-view-local-map-storage
fn store(mut holder: Holder) {
    let view: terrane_query_witness::CopyView<'_>;
    let mut values: terrane_collection_support::Map<
        String,
        terrane_query_witness::CopyView<'_>,
    >;
    let map_alias: &mut terrane_collection_support::Map<
        String,
        terrane_query_witness::CopyView<'_>,
    >;
    let mut unordered: terrane_collection_support::UnorderedMap<String, CopyView>;
    let unordered_alias: &mut terrane_collection_support::UnorderedMap<String, CopyView>;
    let mut nested: terrane_collection_support::Map<
        String,
        terrane_collection_support::List<terrane_query_witness::CopyView<'_>>,
    >;
    let mut items: terrane_collection_support::List<terrane_query_witness::CopyView<'_>>;
    view = __terrane_raised(
        || -> Result<_, crate::TerraneForeignError> {
            {
                let value = match std::panic::catch_unwind(
                    std::panic::AssertUnwindSafe(|| -> Result<
                        _,
                        crate::TerraneForeignError,
                    > { Ok((&holder).copy_view()) }),
                ) {
                    Ok(result) => result?,
                    Err(payload) => {
                        return Err(
                            crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::Holder::copy_view",
                            ),
                        );
                    }
                };
                Ok::<_, crate::TerraneForeignError>(value)
            }
        }(),

            558 /* terrane-site: tests/integration/native-view-local-map-storage/case.trn:6:12-6:29 */,
    );
    values = terrane_collection_support::Map::<
        String,
        terrane_query_witness::CopyView<'_>,
    >::new(vec![]);
    {
        let __terrane_collection_argument_0 = String::from("view");
        let __terrane_collection_argument_1 = view;
        values.set(__terrane_collection_argument_0, __terrane_collection_argument_1);
    };
    map_alias = &mut values;
    {
        let __terrane_collection_argument_0 = String::from("alias");
        let __terrane_collection_argument_1 = view;
        map_alias.set(__terrane_collection_argument_0, __terrane_collection_argument_1);
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_input_0 = { let
        __terrane_key = &String::from("alias"); __terrane_raised(values
        .get_or_error(__terrane_key), 559 /* terrane-site: tests/integration/native-view-local-map-storage/case.trn:11:13-11:28 */) };
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(__terrane_native_input_0.size()) })) {
        Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::CopyView::size")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128)) } }
        (), 560 /* terrane-site: tests/integration/native-view-local-map-storage/case.trn:11:13-11:34 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_input_0 = { let
        __terrane_key = &String::from("view"); __terrane_raised(values
        .get_or_error(__terrane_key), 561 /* terrane-site: tests/integration/native-view-local-map-storage/case.trn:12:13-12:27 */) };
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(__terrane_native_input_0.size()) })) {
        Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::CopyView::size")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128)) } }
        (), 562 /* terrane-site: tests/integration/native-view-local-map-storage/case.trn:12:13-12:33 */) })
    );
    unordered = terrane_collection_support::UnorderedMap::<
        String,
        CopyView,
    >::new(vec![]);
    {
        let __terrane_collection_argument_0 = String::from("view");
        let __terrane_collection_argument_1 = view.clone();
        unordered.set(__terrane_collection_argument_0, __terrane_collection_argument_1);
    };
    unordered_alias = &mut unordered;
    {
        let __terrane_collection_argument_0 = String::from("alias");
        let __terrane_collection_argument_1 = view.clone();
        unordered_alias
            .set(__terrane_collection_argument_0, __terrane_collection_argument_1);
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_input_0 = { let
        __terrane_key = &String::from("alias"); __terrane_raised(unordered
        .get_or_error(__terrane_key), 563 /* terrane-site: tests/integration/native-view-local-map-storage/case.trn:17:13-17:31 */) };
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(__terrane_native_input_0.size()) })) {
        Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::CopyView::size")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128)) } }
        (), 564 /* terrane-site: tests/integration/native-view-local-map-storage/case.trn:17:13-17:37 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_input_0 = { let
        __terrane_key = &String::from("view"); __terrane_raised(unordered
        .get_or_error(__terrane_key), 565 /* terrane-site: tests/integration/native-view-local-map-storage/case.trn:18:13-18:30 */) };
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(__terrane_native_input_0.size()) })) {
        Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::CopyView::size")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128)) } }
        (), 566 /* terrane-site: tests/integration/native-view-local-map-storage/case.trn:18:13-18:36 */) })
    );
    nested = terrane_collection_support::Map::<
        String,
        terrane_collection_support::List<terrane_query_witness::CopyView<'_>>,
    >::new(vec![]);
    {
        let __terrane_collection_argument_0 = String::from("view");
        let __terrane_collection_argument_1 = terrane_collection_support::List::<
            terrane_query_witness::CopyView<'_>,
        >::new(
            vec![{ let value : terrane_query_witness::CopyView <'_ > = view; value }],
        );
        nested.set(__terrane_collection_argument_0, __terrane_collection_argument_1);
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_input_0 =
        __terrane_raised({ let __terrane_key = &String::from("view");
        __terrane_raised(nested.get_or_error(__terrane_key), 567 /* terrane-site: tests/integration/native-view-local-map-storage/case.trn:21:13-21:27 */) }
        .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        568 /* terrane-site: tests/integration/native-view-local-map-storage/case.trn:21:28-21:29 */)),
        569 /* terrane-site: tests/integration/native-view-local-map-storage/case.trn:21:13-21:30 */);
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(__terrane_native_input_0.size()) })) {
        Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::CopyView::size")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128)) } }
        (), 570 /* terrane-site: tests/integration/native-view-local-map-storage/case.trn:21:13-21:36 */) })
    );
    items = terrane_collection_support::List::<
        terrane_query_witness::CopyView<'_>,
    >::new(vec![]);
    {
        let __terrane_collection_argument_0 = view;
        items.push_unique(__terrane_collection_argument_0);
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_native_input_0 =
        __terrane_raised(items
        .get_or_error(__terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        571 /* terrane-site: tests/integration/native-view-local-map-storage/case.trn:24:19-24:20 */)),
        572 /* terrane-site: tests/integration/native-view-local-map-storage/case.trn:24:13-24:21 */);
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let value =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
        crate ::TerraneForeignError > { Ok(__terrane_native_input_0.size()) })) {
        Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-query-witness",
        "terrane_query_witness::CopyView::size")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128)) } }
        (), 573 /* terrane-site: tests/integration/native-view-local-map-storage/case.trn:24:13-24:27 */) })
    );
    {
        match &mut holder {
            __terrane_receiver => {
                __terrane_raised(
                    std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| __terrane_receiver.bump()),
                        )
                        .map_err(|payload| crate::__terrane_dependency_panic(
                            payload,
                            "terrane-query-witness",
                            "terrane_query_witness::Holder::bump",
                        )),

                        574 /* terrane-site: tests/integration/native-view-local-map-storage/case.trn:25:5-25:17 */,
                )
            }
        }
    };
}
fn test_scenario_terrane_native_view_local_map_storage() {
    store(
        __terrane_raised(
            terrane_static_trn_486f6c646572_new(),

                575 /* terrane-site: tests/integration/native-view-local-map-storage/case.trn:28:13-28:25 */,
        ),
    );
}
// Source: tests/integration/native-view-loop-binders/case.trn
// Namespace: native-view-loop-binders
fn test_scenario_terrane_native_view_loop_binders() {
    let holder: Holder;
    let values: terrane_collection_support::List<terrane_query_witness::CopyView<'_>>;
    let mut value: &terrane_query_witness::CopyView<'_>;
    let mut value_2: terrane_query_witness::CopyView<'_>;
    let mut value_3: &terrane_query_witness::CopyView<'_>;
    let mut value_4: &terrane_query_witness::CopyView<'_>;
    let mut outer: terrane_query_witness::CopyView<'_>;
    let mut value_5: &terrane_query_witness::CopyView<'_>;
    let numbers: terrane_collection_support::List<terrane_int_support::Int>;
    let mut number: &terrane_int_support::Int;
    let mut number_2: terrane_int_support::Int;
    holder = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            576 /* terrane-site: tests/integration/native-view-loop-binders/case.trn:6:14-6:26 */,
    );
    values = terrane_collection_support::List::<
        terrane_query_witness::CopyView<'_>,
    >::new(
        vec![
            { let value : terrane_query_witness::CopyView < '_ > = __terrane_raised(| |
            -> Result < _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((&holder).copy_view()) })) { Ok(result) =>
            result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::Holder::copy_view")) }; Ok:: < _, crate
            ::TerraneForeignError > (value) } } (), 577 /* terrane-site: tests/integration/native-view-loop-binders/case.trn:7:21-7:38 */); value }
        ],
    );
    let __terrane_iterable_0 = &values;
    let mut __terrane_iterator_0 = __terrane_iterable_0.terrane_borrowing_iterator();
    loop {
        value = match __terrane_iterator_0.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((* value).size()) })) { Ok(result) =>
            result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::CopyView::size")) }; Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128))
            } } (), 578 /* terrane-site: tests/integration/native-view-loop-binders/case.trn:9:17-9:28 */))
        );
    }
    let __terrane_iterable_1 = &values;
    let mut __terrane_iterator_1 = terrane_collection_support::slice_iterator(
        __terrane_iterable_1.as_slice(),
    );
    loop {
        value_2 = match __terrane_iterator_1.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(value_2.size()) })) { Ok(result) => result
            ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: <
            _, crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value
            as u128)) } } (), 579 /* terrane-site: tests/integration/native-view-loop-binders/case.trn:11:17-11:28 */))
        );
    }
    let __terrane_iterable_2 = &values;
    let mut __terrane_iterator_2 = __terrane_iterable_2.terrane_borrowing_iterator();
    loop {
        value_3 = match __terrane_iterator_2.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((* value_3).size()) })) { Ok(result) =>
            result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::CopyView::size")) }; Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128))
            } } (), 580 /* terrane-site: tests/integration/native-view-loop-binders/case.trn:13:17-13:28 */))
        );
    }
    let __terrane_iterable_3 = &values;
    let mut __terrane_iterator_3 = __terrane_iterable_3.terrane_borrowing_iterator();
    loop {
        value_4 = match __terrane_iterator_3.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((* value_4).size()) })) { Ok(result) =>
            result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::CopyView::size")) }; Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128))
            } } (), 581 /* terrane-site: tests/integration/native-view-loop-binders/case.trn:15:17-15:28 */))
        );
    }
    let __terrane_iterable_4 = &values;
    let mut __terrane_iterator_4 = terrane_collection_support::slice_iterator(
        __terrane_iterable_4.as_slice(),
    );
    loop {
        outer = match __terrane_iterator_4.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        let __terrane_iterable_5 = &values;
        let mut __terrane_iterator_5 = __terrane_iterable_5.terrane_borrowing_iterator();
        loop {
            value_5 = match __terrane_iterator_5.next() {
                terrane_collection_support::IterationStep::Item(item) => item,
                terrane_collection_support::IterationStep::End => break,
            };
            println!(
                "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result
                < _, crate ::TerraneForeignError > { { let value = match
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
                crate ::TerraneForeignError > { Ok((* value_5).size()) })) { Ok(result)
                => result ?, Err(payload) => return Err(crate
                ::__terrane_dependency_panic(payload, "terrane-query-witness",
                "terrane_query_witness::CopyView::size")) }; Ok:: < _, crate
                ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
                u128)) } } (), 582 /* terrane-site: tests/integration/native-view-loop-binders/case.trn:18:21-18:32 */))
            );
        }
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(outer.size()) })) { Ok(result) => result
            ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: <
            _, crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value
            as u128)) } } (), 583 /* terrane-site: tests/integration/native-view-loop-binders/case.trn:19:17-19:28 */))
        );
    }
    numbers = terrane_collection_support::List::<
        terrane_int_support::Int,
    >::new(vec![terrane_int_support::Int::from(1_i128)]);
    let __terrane_iterable_6 = &numbers;
    let mut __terrane_iterator_6 = __terrane_iterable_6.terrane_borrowing_iterator();
    loop {
        number = match __terrane_iterator_6.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!("{}", terrane_scalar_support::scalar_text(&* number));
    }
    let __terrane_iterable_7 = numbers;
    let mut __terrane_iterator_7 = terrane_collection_support::slice_iterator(
        __terrane_iterable_7.as_slice(),
    );
    loop {
        number_2 = match __terrane_iterator_7.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!("{}", terrane_scalar_support::scalar_text(&number_2));
    }
}
// Source: tests/integration/native-view-map-entry-iteration/case.trn
// Namespace: native-view-map-entry-iteration
fn test_scenario_terrane_native_view_map_entry_iteration() {
    let holder: Holder;
    let mut ordered: terrane_collection_support::Map<
        String,
        terrane_query_witness::CopyView<'_>,
    >;
    let mut key: String;
    let mut value: terrane_query_witness::CopyView<'_>;
    let mut unordered: terrane_collection_support::UnorderedMap<String, CopyView>;
    let mut value_2: CopyView;
    let mut ordered_inner: terrane_collection_support::Map<
        String,
        terrane_query_witness::CopyView<'_>,
    >;
    let mut ordered_outer: terrane_collection_support::Map<
        String,
        terrane_collection_support::Map<String, terrane_query_witness::CopyView<'_>>,
    >;
    let mut outer_key: String;
    let mut inner: terrane_collection_support::Map<
        String,
        terrane_query_witness::CopyView<'_>,
    >;
    let mut inner_key: String;
    let mut value_3: terrane_query_witness::CopyView<'_>;
    let mut unordered_inner: terrane_collection_support::UnorderedMap<String, CopyView>;
    let mut unordered_outer: terrane_collection_support::UnorderedMap<
        String,
        terrane_collection_support::UnorderedMap<String, CopyView>,
    >;
    let mut inner_2: terrane_collection_support::UnorderedMap<String, CopyView>;
    let mut value_4: CopyView;
    let mut value_5: terrane_query_witness::CopyView<'_>;
    holder = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            584 /* terrane-site: tests/integration/native-view-map-entry-iteration/case.trn:6:14-6:26 */,
    );
    ordered = terrane_collection_support::Map::<
        String,
        terrane_query_witness::CopyView<'_>,
    >::new(vec![]);
    {
        let __terrane_collection_argument_0 = String::from("ordered");
        let __terrane_collection_argument_1 = __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > { Ok((&holder).copy_view()) }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-query-witness",
                                    "terrane_query_witness::Holder::copy_view",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),

                585 /* terrane-site: tests/integration/native-view-map-entry-iteration/case.trn:8:30-8:47 */,
        );
        ordered.set(__terrane_collection_argument_0, __terrane_collection_argument_1);
    };
    let __terrane_iterable_0 = ordered.clone();
    let mut __terrane_iterator_0 = terrane_collection_support::Iterable::terrane_iterator(
        &__terrane_iterable_0,
    );
    loop {
        let __terrane_item_0 = match __terrane_iterator_0.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        key = __terrane_item_0.key;
        let _ = &key;
        value = __terrane_item_0.value;
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(value.size()) })) { Ok(result) => result
            ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: <
            _, crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value
            as u128)) } } (), 586 /* terrane-site: tests/integration/native-view-map-entry-iteration/case.trn:10:17-10:28 */))
        );
    }
    unordered = terrane_collection_support::UnorderedMap::<
        String,
        CopyView,
    >::new(vec![]);
    {
        let __terrane_collection_argument_0 = String::from("unordered");
        let __terrane_collection_argument_1 = __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > { Ok((&holder).copy_view()) }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-query-witness",
                                    "terrane_query_witness::Holder::copy_view",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),

                587 /* terrane-site: tests/integration/native-view-map-entry-iteration/case.trn:13:34-13:51 */,
        );
        unordered.set(__terrane_collection_argument_0, __terrane_collection_argument_1);
    };
    let __terrane_iterable_1 = unordered;
    let mut __terrane_iterator_1 = terrane_collection_support::Iterable::terrane_iterator(
        &__terrane_iterable_1,
    );
    loop {
        let __terrane_item_1 = match __terrane_iterator_1.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        key = __terrane_item_1.key;
        let _ = &key;
        value_2 = __terrane_item_1.value;
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(value_2.size()) })) { Ok(result) => result
            ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: <
            _, crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value
            as u128)) } } (), 588 /* terrane-site: tests/integration/native-view-map-entry-iteration/case.trn:15:17-15:28 */))
        );
    }
    ordered_inner = terrane_collection_support::Map::<
        String,
        terrane_query_witness::CopyView<'_>,
    >::new(vec![]);
    {
        let __terrane_collection_argument_0 = String::from("nested");
        let __terrane_collection_argument_1 = __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > { Ok((&holder).copy_view()) }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-query-witness",
                                    "terrane_query_witness::Holder::copy_view",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),

                589 /* terrane-site: tests/integration/native-view-map-entry-iteration/case.trn:18:35-18:52 */,
        );
        ordered_inner
            .set(__terrane_collection_argument_0, __terrane_collection_argument_1);
    };
    ordered_outer = terrane_collection_support::Map::<
        String,
        terrane_collection_support::Map<String, terrane_query_witness::CopyView<'_>>,
    >::new(vec![]);
    {
        let __terrane_collection_argument_0 = String::from("outer");
        let __terrane_collection_argument_1 = ordered_inner;
        ordered_outer
            .set(__terrane_collection_argument_0, __terrane_collection_argument_1);
    };
    let __terrane_iterable_2 = ordered_outer;
    let mut __terrane_iterator_2 = terrane_collection_support::Iterable::terrane_iterator(
        &__terrane_iterable_2,
    );
    loop {
        let __terrane_item_2 = match __terrane_iterator_2.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        outer_key = __terrane_item_2.key;
        let _ = &outer_key;
        inner = __terrane_item_2.value;
        let __terrane_iterable_3 = inner;
        let mut __terrane_iterator_3 = terrane_collection_support::Iterable::terrane_iterator(
            &__terrane_iterable_3,
        );
        loop {
            let __terrane_item_3 = match __terrane_iterator_3.next() {
                terrane_collection_support::IterationStep::Item(item) => item,
                terrane_collection_support::IterationStep::End => break,
            };
            inner_key = __terrane_item_3.key;
            let _ = &inner_key;
            value_3 = __terrane_item_3.value;
            println!(
                "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result
                < _, crate ::TerraneForeignError > { { let value = match
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
                crate ::TerraneForeignError > { Ok(value_3.size()) })) { Ok(result) =>
                result ?, Err(payload) => return Err(crate
                ::__terrane_dependency_panic(payload, "terrane-query-witness",
                "terrane_query_witness::CopyView::size")) }; Ok:: < _, crate
                ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
                u128)) } } (), 590 /* terrane-site: tests/integration/native-view-map-entry-iteration/case.trn:23:21-23:32 */))
            );
        }
    }
    unordered_inner = terrane_collection_support::UnorderedMap::<
        String,
        CopyView,
    >::new(vec![]);
    {
        let __terrane_collection_argument_0 = String::from("nested");
        let __terrane_collection_argument_1 = __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > { Ok((&holder).copy_view()) }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-query-witness",
                                    "terrane_query_witness::Holder::copy_view",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),

                591 /* terrane-site: tests/integration/native-view-map-entry-iteration/case.trn:26:37-26:54 */,
        );
        unordered_inner
            .set(__terrane_collection_argument_0, __terrane_collection_argument_1);
    };
    unordered_outer = terrane_collection_support::UnorderedMap::<
        String,
        terrane_collection_support::UnorderedMap<String, CopyView>,
    >::new(vec![]);
    {
        let __terrane_collection_argument_0 = String::from("outer");
        let __terrane_collection_argument_1 = unordered_inner;
        unordered_outer
            .set(__terrane_collection_argument_0, __terrane_collection_argument_1);
    };
    let __terrane_iterable_4 = unordered_outer;
    let mut __terrane_iterator_4 = terrane_collection_support::Iterable::terrane_iterator(
        &__terrane_iterable_4,
    );
    loop {
        let __terrane_item_4 = match __terrane_iterator_4.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        outer_key = __terrane_item_4.key;
        let _ = &outer_key;
        inner_2 = __terrane_item_4.value;
        let __terrane_iterable_5 = inner_2;
        let mut __terrane_iterator_5 = terrane_collection_support::Iterable::terrane_iterator(
            &__terrane_iterable_5,
        );
        loop {
            let __terrane_item_5 = match __terrane_iterator_5.next() {
                terrane_collection_support::IterationStep::Item(item) => item,
                terrane_collection_support::IterationStep::End => break,
            };
            inner_key = __terrane_item_5.key;
            let _ = &inner_key;
            value_4 = __terrane_item_5.value;
            println!(
                "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result
                < _, crate ::TerraneForeignError > { { let value = match
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
                crate ::TerraneForeignError > { Ok(value_4.size()) })) { Ok(result) =>
                result ?, Err(payload) => return Err(crate
                ::__terrane_dependency_panic(payload, "terrane-query-witness",
                "terrane_query_witness::CopyView::size")) }; Ok:: < _, crate
                ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
                u128)) } } (), 592 /* terrane-site: tests/integration/native-view-map-entry-iteration/case.trn:31:21-31:32 */))
            );
        }
    }
    let __terrane_iterable_6 = ordered.clone();
    let mut __terrane_iterator_6 = terrane_collection_support::Iterable::terrane_iterator(
        &__terrane_iterable_6,
    );
    loop {
        let __terrane_item_6 = match __terrane_iterator_6.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        key = __terrane_item_6.key;
        let _ = &key;
        value_5 = __terrane_item_6.value;
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(value_5.size()) })) { Ok(result) => result
            ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: <
            _, crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value
            as u128)) } } (), 593 /* terrane-site: tests/integration/native-view-map-entry-iteration/case.trn:34:17-34:28 */))
        );
        {
            let __terrane_collection_argument_0 = String::from("later");
            let __terrane_collection_argument_1 = __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > { Ok((&holder).copy_view()) }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-query-witness",
                                        "terrane_query_witness::Holder::copy_view",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),

                    594 /* terrane-site: tests/integration/native-view-map-entry-iteration/case.trn:35:32-35:49 */,
            );
            ordered
                .set(__terrane_collection_argument_0, __terrane_collection_argument_1);
        };
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(ordered
        .length()))
    );
}
// Source: tests/integration/native-view-tuple-iteration/case.trn
// Namespace: native-view-tuple-iteration
fn test_scenario_terrane_native_view_tuple_iteration() {
    let holder: Holder;
    let values: terrane_collection_support::Tuple<terrane_query_witness::CopyView<'_>>;
    let mut value: terrane_query_witness::CopyView<'_>;
    let mut value_2: terrane_query_witness::CopyView<'_>;
    let inferred: terrane_collection_support::Tuple<terrane_query_witness::CopyView<'_>>;
    let mut value_3: terrane_query_witness::CopyView<'_>;
    let mut value_4: &terrane_query_witness::CopyView<'_>;
    let mut value_5: terrane_query_witness::CopyView<'_>;
    let numbers: terrane_collection_support::Tuple<terrane_int_support::Int>;
    let mut number: terrane_int_support::Int;
    holder = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            595 /* terrane-site: tests/integration/native-view-tuple-iteration/case.trn:6:14-6:26 */,
    );
    values = terrane_collection_support::Tuple::<
        terrane_query_witness::CopyView<'_>,
    >::new(
        vec![
            { let value : terrane_query_witness::CopyView < '_ > = __terrane_raised(| |
            -> Result < _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((&holder).copy_view()) })) { Ok(result) =>
            result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::Holder::copy_view")) }; Ok:: < _, crate
            ::TerraneForeignError > (value) } } (), 596 /* terrane-site: tests/integration/native-view-tuple-iteration/case.trn:7:40-7:57 */); value }
        ],
    );
    let __terrane_iterable_0 = &values;
    let mut __terrane_iterator_0 = terrane_collection_support::slice_iterator(
        __terrane_iterable_0.as_slice(),
    );
    loop {
        value = match __terrane_iterator_0.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(value.size()) })) { Ok(result) => result
            ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: <
            _, crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value
            as u128)) } } (), 597 /* terrane-site: tests/integration/native-view-tuple-iteration/case.trn:9:17-9:28 */))
        );
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(values
        .length()))
    );
    let __terrane_iterable_1 = &values;
    let mut __terrane_iterator_1 = terrane_collection_support::slice_iterator(
        __terrane_iterable_1.as_slice(),
    );
    loop {
        value_2 = match __terrane_iterator_1.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(value_2.size()) })) { Ok(result) => result
            ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: <
            _, crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value
            as u128)) } } (), 598 /* terrane-site: tests/integration/native-view-tuple-iteration/case.trn:12:17-12:28 */))
        );
    }
    inferred = terrane_collection_support::Tuple::<
        terrane_query_witness::CopyView<'_>,
    >::new(
        vec![
            { let value : terrane_query_witness::CopyView < '_ > = __terrane_raised(| |
            -> Result < _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((&holder).copy_view()) })) { Ok(result) =>
            result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::Holder::copy_view")) }; Ok:: < _, crate
            ::TerraneForeignError > (value) } } (), 599 /* terrane-site: tests/integration/native-view-tuple-iteration/case.trn:13:24-13:41 */); value
            }
        ],
    );
    let __terrane_iterable_2 = &inferred;
    let mut __terrane_iterator_2 = terrane_collection_support::slice_iterator(
        __terrane_iterable_2.as_slice(),
    );
    loop {
        value_3 = match __terrane_iterator_2.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(value_3.size()) })) { Ok(result) => result
            ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: <
            _, crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value
            as u128)) } } (), 600 /* terrane-site: tests/integration/native-view-tuple-iteration/case.trn:15:17-15:28 */))
        );
    }
    let __terrane_iterable_3 = &inferred;
    let mut __terrane_iterator_3 = __terrane_iterable_3.terrane_borrowing_iterator();
    loop {
        value_4 = match __terrane_iterator_3.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((* value_4).size()) })) { Ok(result) =>
            result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::CopyView::size")) }; Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128))
            } } (), 601 /* terrane-site: tests/integration/native-view-tuple-iteration/case.trn:17:17-17:28 */))
        );
    }
    let __terrane_iterable_4 = &terrane_collection_support::Tuple::<
        terrane_query_witness::CopyView<'_>,
    >::new(
        vec![
            __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let
            value = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
            Result < _, crate ::TerraneForeignError > { Ok((&holder).copy_view()) })) {
            Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::Holder::copy_view")) }; Ok:: < _, crate
            ::TerraneForeignError > (value) } } (), 602 /* terrane-site: tests/integration/native-view-tuple-iteration/case.trn:18:27-18:44 */)
        ],
    );
    let mut __terrane_iterator_4 = terrane_collection_support::slice_iterator(
        __terrane_iterable_4.as_slice(),
    );
    loop {
        value_5 = match __terrane_iterator_4.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(value_5.size()) })) { Ok(result) => result
            ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: <
            _, crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value
            as u128)) } } (), 603 /* terrane-site: tests/integration/native-view-tuple-iteration/case.trn:19:17-19:28 */))
        );
    }
    numbers = terrane_collection_support::Tuple::<
        terrane_int_support::Int,
    >::new(
        vec![
            terrane_int_support::Int::from(1_i128),
            terrane_int_support::Int::from(2_i128)
        ],
    );
    let __terrane_iterable_5 = numbers.clone();
    let mut __terrane_iterator_5 = terrane_collection_support::slice_iterator(
        __terrane_iterable_5.as_slice(),
    );
    loop {
        number = match __terrane_iterator_5.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!("{}", terrane_scalar_support::scalar_text(&number));
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(numbers
        .length()))
    );
}
// Source: tests/integration/native-view-value-iteration/case.trn
// Namespace: native-view-value-iteration
fn observe_terrane_native_view_value_iteration(
    values: terrane_collection_support::List<CopyView>,
) {
    let mut value: CopyView;
    let __terrane_iterable_0 = values.clone();
    let mut __terrane_iterator_0 = terrane_collection_support::slice_iterator(
        __terrane_iterable_0.as_slice(),
    );
    loop {
        value = match __terrane_iterator_0.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(value.size()) })) { Ok(result) => result
            ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: <
            _, crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value
            as u128)) } } (), 604 /* terrane-site: tests/integration/native-view-value-iteration/case.trn:7:17-7:28 */))
        );
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(values
        .length()))
    );
}
fn observe_ref(values: &terrane_collection_support::List<CopyView>) {
    let mut value: &CopyView;
    let __terrane_iterable_1 = values;
    let mut __terrane_iterator_1 = __terrane_iterable_1.terrane_borrowing_iterator();
    loop {
        value = match __terrane_iterator_1.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(value.clone().size()) })) { Ok(result) =>
            result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::CopyView::size")) }; Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128))
            } } (), 605 /* terrane-site: tests/integration/native-view-value-iteration/case.trn:12:17-12:28 */))
        );
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(values
        .length()))
    );
}
fn test_scenario_terrane_native_view_value_iteration() {
    let holder: Holder;
    let mut typed: terrane_collection_support::List<terrane_query_witness::CopyView<'_>>;
    let mut value: terrane_query_witness::CopyView<'_>;
    let mut inferred: terrane_collection_support::List<
        terrane_query_witness::CopyView<'_>,
    >;
    let mut numbers: terrane_collection_support::List<terrane_int_support::Int>;
    let mut number: terrane_int_support::Int;
    let words: terrane_collection_support::List<String>;
    let mut word: String;
    holder = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            606 /* terrane-site: tests/integration/native-view-value-iteration/case.trn:16:14-16:26 */,
    );
    typed = terrane_collection_support::List::<
        terrane_query_witness::CopyView<'_>,
    >::new(
        vec![
            { let value : terrane_query_witness::CopyView < '_ > = __terrane_raised(| |
            -> Result < _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((&holder).copy_view()) })) { Ok(result) =>
            result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::Holder::copy_view")) }; Ok:: < _, crate
            ::TerraneForeignError > (value) } } (), 607 /* terrane-site: tests/integration/native-view-value-iteration/case.trn:17:37-17:54 */); value
            }
        ],
    );
    let __terrane_iterable_2 = &typed;
    let mut __terrane_iterator_2 = terrane_collection_support::slice_iterator(
        __terrane_iterable_2.as_slice(),
    );
    loop {
        value = match __terrane_iterator_2.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(value.size()) })) { Ok(result) => result
            ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: <
            _, crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value
            as u128)) } } (), 608 /* terrane-site: tests/integration/native-view-value-iteration/case.trn:19:17-19:28 */))
        );
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(typed
            .length()))
        );
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(typed
        .length()))
    );
    let __terrane_iterable_3 = &typed;
    let mut __terrane_iterator_3 = terrane_collection_support::slice_iterator(
        __terrane_iterable_3.as_slice(),
    );
    loop {
        value = match __terrane_iterator_3.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(value.size()) })) { Ok(result) => result
            ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: <
            _, crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value
            as u128)) } } (), 609 /* terrane-site: tests/integration/native-view-value-iteration/case.trn:23:17-23:28 */))
        );
    }
    inferred = terrane_collection_support::List::<
        terrane_query_witness::CopyView<'_>,
    >::new(
        vec![
            { let value : terrane_query_witness::CopyView < '_ > = __terrane_raised(| |
            -> Result < _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((&holder).copy_view()) })) { Ok(result) =>
            result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::Holder::copy_view")) }; Ok:: < _, crate
            ::TerraneForeignError > (value) } } (), 610 /* terrane-site: tests/integration/native-view-value-iteration/case.trn:24:23-24:40 */); value
            }
        ],
    );
    let __terrane_iterable_4 = &inferred;
    let mut __terrane_iterator_4 = terrane_collection_support::slice_iterator(
        __terrane_iterable_4.as_slice(),
    );
    loop {
        value = match __terrane_iterator_4.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(value.size()) })) { Ok(result) => result
            ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: <
            _, crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value
            as u128)) } } (), 611 /* terrane-site: tests/integration/native-view-value-iteration/case.trn:26:17-26:28 */))
        );
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(inferred
            .length()))
        );
    }
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(inferred
        .length()))
    );
    let __terrane_iterable_5 = {
        terrane_collection_support::List::new((&inferred).as_slice().to_vec())
    };
    let mut __terrane_iterator_5 = terrane_collection_support::slice_iterator(
        __terrane_iterable_5.as_slice(),
    );
    loop {
        value = match __terrane_iterator_5.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        {
            let __terrane_collection_argument_0 = __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > { Ok((&holder).copy_view()) }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-query-witness",
                                        "terrane_query_witness::Holder::copy_view",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),

                    612 /* terrane-site: tests/integration/native-view-value-iteration/case.trn:30:27-30:44 */,
            );
            inferred.push_unique(__terrane_collection_argument_0);
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(value.size()) })) { Ok(result) => result
            ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: <
            _, crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value
            as u128)) } } (), 613 /* terrane-site: tests/integration/native-view-value-iteration/case.trn:31:17-31:28 */))
        );
    }
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(inferred
        .length()))
    );
    observe_terrane_native_view_value_iteration(typed.clone());
    observe_ref(&typed);
    let __terrane_iterable_6 = {
        terrane_collection_support::List::new((&typed).as_slice().to_vec())
    };
    let mut __terrane_iterator_6 = terrane_collection_support::slice_iterator(
        __terrane_iterable_6.as_slice(),
    );
    loop {
        value = match __terrane_iterator_6.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        {
            let __terrane_collection_argument_0 = __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > { Ok((&holder).copy_view()) }),
                        ) {
                            Ok(result) => result?,
                            Err(payload) => {
                                return Err(
                                    crate::__terrane_dependency_panic(
                                        payload,
                                        "terrane-query-witness",
                                        "terrane_query_witness::Holder::copy_view",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),

                    614 /* terrane-site: tests/integration/native-view-value-iteration/case.trn:36:24-36:41 */,
            );
            typed.push_unique(__terrane_collection_argument_0);
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(value.size()) })) { Ok(result) => result
            ?, Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-query-witness", "terrane_query_witness::CopyView::size")) }; Ok:: <
            _, crate ::TerraneForeignError > (terrane_int_support::Int::from_u128(value
            as u128)) } } (), 615 /* terrane-site: tests/integration/native-view-value-iteration/case.trn:37:17-37:28 */))
        );
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(typed
        .length()))
    );
    numbers = terrane_collection_support::List::<
        terrane_int_support::Int,
    >::new(vec![terrane_int_support::Int::from(1_i128)]);
    let __terrane_iterable_7 = numbers.clone();
    let mut __terrane_iterator_7 = terrane_collection_support::slice_iterator(
        __terrane_iterable_7.as_slice(),
    );
    loop {
        number = match __terrane_iterator_7.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        {
            let __terrane_collection_argument_0 = terrane_int_support::Int::from(2_i128);
            numbers.append(__terrane_collection_argument_0);
        };
        println!("{}", terrane_scalar_support::scalar_text(&number));
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(numbers
        .length()))
    );
    words = terrane_collection_support::List::<String>::new(vec![String::from("word")]);
    let __terrane_iterable_8 = words.clone();
    let mut __terrane_iterator_8 = terrane_collection_support::slice_iterator(
        __terrane_iterable_8.as_slice(),
    );
    loop {
        word = match __terrane_iterator_8.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!("{}", terrane_scalar_support::scalar_text(&word));
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(words
        .length()))
    );
}
// Source: tests/integration/nested-noncopy-view-loops/case.trn
// Namespace: nested-noncopy-view-loops
fn test_scenario_terrane_nested_noncopy_view_loops() {
    let holder: Holder;
    let nested: terrane_collection_support::List<
        terrane_collection_support::List<terrane_query_witness::View<'_>>,
    >;
    let mut outer: &terrane_collection_support::List<terrane_query_witness::View<'_>>;
    let mut inner: &terrane_query_witness::View<'_>;
    holder = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            616 /* terrane-site: tests/integration/nested-noncopy-view-loops/case.trn:6:14-6:26 */,
    );
    nested = terrane_collection_support::List::<
        terrane_collection_support::List<terrane_query_witness::View<'_>>,
    >::new(
        vec![
            terrane_collection_support::List:: < terrane_query_witness::View < '_ > >
            ::new(vec![{ let value : terrane_query_witness::View < '_ > =
            __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let
            value = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
            Result < _, crate ::TerraneForeignError > { Ok((&holder).view()) })) {
            Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::Holder::view")) }; Ok:: < _, crate
            ::TerraneForeignError > (value) } } (), 617 /* terrane-site: tests/integration/nested-noncopy-view-loops/case.trn:7:28-7:40 */); value }])
        ],
    );
    let __terrane_iterable_0 = &nested;
    let mut __terrane_iterator_0 = __terrane_iterable_0.terrane_borrowing_iterator();
    loop {
        outer = match __terrane_iterator_0.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        let __terrane_iterable_1 = outer;
        let mut __terrane_iterator_1 = __terrane_iterable_1.terrane_borrowing_iterator();
        loop {
            inner = match __terrane_iterator_1.next() {
                terrane_collection_support::IterationStep::Item(item) => item,
                terrane_collection_support::IterationStep::End => break,
            };
            println!(
                "{}", terrane_scalar_support::scalar_text(&{
                terrane_int_support::Int::from_u128(match &* inner { __terrane_receiver
                =>
                __terrane_raised(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|
                | __terrane_receiver.size())).map_err(| payload | crate
                ::__terrane_dependency_panic(payload, "terrane-query-witness",
                "terrane_query_witness::View::size")), 618 /* terrane-site: tests/integration/nested-noncopy-view-loops/case.trn:10:21-10:32 */) } as
                u128) })
            );
        }
    }
}
// Source: tests/integration/nested-view-loops/case.trn
// Namespace: nested-view-loops
fn test_scenario_terrane_nested_view_loops() {
    let holder: Holder;
    let nested: terrane_collection_support::List<
        terrane_collection_support::List<terrane_query_witness::CopyView<'_>>,
    >;
    let mut outer: &terrane_collection_support::List<
        terrane_query_witness::CopyView<'_>,
    >;
    let mut inner: &terrane_query_witness::CopyView<'_>;
    holder = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),
        619 /* terrane-site: tests/integration/nested-view-loops/case.trn:6:14-6:26 */,
    );
    nested = terrane_collection_support::List::<
        terrane_collection_support::List<terrane_query_witness::CopyView<'_>>,
    >::new(
        vec![
            terrane_collection_support::List:: < terrane_query_witness::CopyView < '_ > >
            ::new(vec![{ let value : terrane_query_witness::CopyView < '_ > =
            __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let
            value = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
            Result < _, crate ::TerraneForeignError > { Ok((&holder).copy_view()) })) {
            Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::Holder::copy_view")) }; Ok:: < _, crate
            ::TerraneForeignError > (value) } } (), 620 /* terrane-site: tests/integration/nested-view-loops/case.trn:7:28-7:45 */); value }])
        ],
    );
    let __terrane_iterable_0 = &nested;
    let mut __terrane_iterator_0 = __terrane_iterable_0.terrane_borrowing_iterator();
    loop {
        outer = match __terrane_iterator_0.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        let __terrane_iterable_1 = outer;
        let mut __terrane_iterator_1 = __terrane_iterable_1.terrane_borrowing_iterator();
        loop {
            inner = match __terrane_iterator_1.next() {
                terrane_collection_support::IterationStep::Item(item) => item,
                terrane_collection_support::IterationStep::End => break,
            };
            println!(
                "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result
                < _, crate ::TerraneForeignError > { { let value = match
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
                crate ::TerraneForeignError > { Ok((* inner).size()) })) { Ok(result) =>
                result ?, Err(payload) => return Err(crate
                ::__terrane_dependency_panic(payload, "terrane-query-witness",
                "terrane_query_witness::CopyView::size")) }; Ok:: < _, crate
                ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
                u128)) } } (), 621 /* terrane-site: tests/integration/nested-view-loops/case.trn:10:21-10:32 */))
            );
        }
    }
}
// Source: tests/integration/nested-view-ref-value-loop/case.trn
// Namespace: nested-view-ref-value-loop
fn test_scenario_terrane_nested_view_ref_value_loop() {
    let holder: Holder;
    let nested: terrane_collection_support::List<
        terrane_collection_support::List<terrane_query_witness::CopyView<'_>>,
    >;
    let mut outer: &terrane_collection_support::List<
        terrane_query_witness::CopyView<'_>,
    >;
    let mut inner: &terrane_query_witness::CopyView<'_>;
    holder = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            622 /* terrane-site: tests/integration/nested-view-ref-value-loop/case.trn:6:14-6:26 */,
    );
    nested = terrane_collection_support::List::<
        terrane_collection_support::List<terrane_query_witness::CopyView<'_>>,
    >::new(
        vec![
            terrane_collection_support::List:: < terrane_query_witness::CopyView < '_ > >
            ::new(vec![{ let value : terrane_query_witness::CopyView < '_ > =
            __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let
            value = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
            Result < _, crate ::TerraneForeignError > { Ok((&holder).copy_view()) })) {
            Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::Holder::copy_view")) }; Ok:: < _, crate
            ::TerraneForeignError > (value) } } (), 623 /* terrane-site: tests/integration/nested-view-ref-value-loop/case.trn:7:28-7:45 */); value
            }])
        ],
    );
    let __terrane_iterable_0 = &nested;
    let mut __terrane_iterator_0 = __terrane_iterable_0.terrane_borrowing_iterator();
    loop {
        outer = match __terrane_iterator_0.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        let __terrane_iterable_1 = outer;
        let mut __terrane_iterator_1 = __terrane_iterable_1.terrane_borrowing_iterator();
        loop {
            inner = match __terrane_iterator_1.next() {
                terrane_collection_support::IterationStep::Item(item) => item,
                terrane_collection_support::IterationStep::End => break,
            };
            println!(
                "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result
                < _, crate ::TerraneForeignError > { { let value = match
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
                crate ::TerraneForeignError > { Ok((* inner).size()) })) { Ok(result) =>
                result ?, Err(payload) => return Err(crate
                ::__terrane_dependency_panic(payload, "terrane-query-witness",
                "terrane_query_witness::CopyView::size")) }; Ok:: < _, crate
                ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
                u128)) } } (), 624 /* terrane-site: tests/integration/nested-view-ref-value-loop/case.trn:10:21-10:32 */))
            );
        }
    }
}
// Source: tests/integration/nested-view-value-ref-loop/case.trn
// Namespace: nested-view-value-ref-loop
fn test_scenario_terrane_nested_view_value_ref_loop() {
    let holder: Holder;
    let nested: terrane_collection_support::List<
        terrane_collection_support::List<terrane_query_witness::CopyView<'_>>,
    >;
    let mut outer: terrane_collection_support::List<terrane_query_witness::CopyView<'_>>;
    let mut inner: &terrane_query_witness::CopyView<'_>;
    holder = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            625 /* terrane-site: tests/integration/nested-view-value-ref-loop/case.trn:6:14-6:26 */,
    );
    nested = terrane_collection_support::List::<
        terrane_collection_support::List<terrane_query_witness::CopyView<'_>>,
    >::new(
        vec![
            terrane_collection_support::List:: < terrane_query_witness::CopyView < '_ > >
            ::new(vec![{ let value : terrane_query_witness::CopyView < '_ > =
            __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let
            value = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
            Result < _, crate ::TerraneForeignError > { Ok((&holder).copy_view()) })) {
            Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::Holder::copy_view")) }; Ok:: < _, crate
            ::TerraneForeignError > (value) } } (), 626 /* terrane-site: tests/integration/nested-view-value-ref-loop/case.trn:7:28-7:45 */); value
            }])
        ],
    );
    let __terrane_iterable_0 = nested;
    let mut __terrane_iterator_0 = terrane_collection_support::slice_iterator(
        __terrane_iterable_0.as_slice(),
    );
    loop {
        outer = match __terrane_iterator_0.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        let __terrane_iterable_1 = &outer;
        let mut __terrane_iterator_1 = __terrane_iterable_1.terrane_borrowing_iterator();
        loop {
            inner = match __terrane_iterator_1.next() {
                terrane_collection_support::IterationStep::Item(item) => item,
                terrane_collection_support::IterationStep::End => break,
            };
            println!(
                "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result
                < _, crate ::TerraneForeignError > { { let value = match
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
                crate ::TerraneForeignError > { Ok((* inner).size()) })) { Ok(result) =>
                result ?, Err(payload) => return Err(crate
                ::__terrane_dependency_panic(payload, "terrane-query-witness",
                "terrane_query_witness::CopyView::size")) }; Ok:: < _, crate
                ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
                u128)) } } (), 627 /* terrane-site: tests/integration/nested-view-value-ref-loop/case.trn:10:21-10:32 */))
            );
        }
    }
}
// Source: tests/integration/nested-view-value-value-loop/case.trn
// Namespace: nested-view-value-value-loop
fn test_scenario_terrane_nested_view_value_value_loop() {
    let holder: Holder;
    let nested: terrane_collection_support::List<
        terrane_collection_support::List<terrane_query_witness::CopyView<'_>>,
    >;
    let mut outer: terrane_collection_support::List<terrane_query_witness::CopyView<'_>>;
    let mut inner: terrane_query_witness::CopyView<'_>;
    holder = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            628 /* terrane-site: tests/integration/nested-view-value-value-loop/case.trn:6:14-6:26 */,
    );
    nested = terrane_collection_support::List::<
        terrane_collection_support::List<terrane_query_witness::CopyView<'_>>,
    >::new(
        vec![
            terrane_collection_support::List:: < terrane_query_witness::CopyView < '_ > >
            ::new(vec![{ let value : terrane_query_witness::CopyView < '_ > =
            __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let
            value = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
            Result < _, crate ::TerraneForeignError > { Ok((&holder).copy_view()) })) {
            Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::Holder::copy_view")) }; Ok:: < _, crate
            ::TerraneForeignError > (value) } } (), 629 /* terrane-site: tests/integration/nested-view-value-value-loop/case.trn:7:28-7:45 */); value
            }])
        ],
    );
    let __terrane_iterable_0 = nested;
    let mut __terrane_iterator_0 = terrane_collection_support::slice_iterator(
        __terrane_iterable_0.as_slice(),
    );
    loop {
        outer = match __terrane_iterator_0.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        let __terrane_iterable_1 = &outer;
        let mut __terrane_iterator_1 = terrane_collection_support::slice_iterator(
            __terrane_iterable_1.as_slice(),
        );
        loop {
            inner = match __terrane_iterator_1.next() {
                terrane_collection_support::IterationStep::Item(item) => item,
                terrane_collection_support::IterationStep::End => break,
            };
            println!(
                "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result
                < _, crate ::TerraneForeignError > { { let value = match
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
                crate ::TerraneForeignError > { Ok(inner.size()) })) { Ok(result) =>
                result ?, Err(payload) => return Err(crate
                ::__terrane_dependency_panic(payload, "terrane-query-witness",
                "terrane_query_witness::CopyView::size")) }; Ok:: < _, crate
                ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
                u128)) } } (), 630 /* terrane-site: tests/integration/nested-view-value-value-loop/case.trn:10:21-10:32 */))
            );
        }
    }
}
// Source: tests/integration/projected-deep-rustdoc/case.trn
// Namespace: projected-deep-rustdoc
fn read_again(value: &terrane_query_witness::Deep) -> terrane_int_support::Int {
    return __terrane_raised(
        read_deep(&*value),

            631 /* terrane-site: tests/integration/projected-deep-rustdoc/case.trn:6:12-6:28 */,
    );
}
fn test_scenario_terrane_projected_deep_rustdoc() {
    let value: terrane_query_witness::Deep;
    value = __terrane_raised(
        make_deep(),

            632 /* terrane-site: tests/integration/projected-deep-rustdoc/case.trn:9:18-9:28 */,
    );
    println!("{}", terrane_scalar_support::scalar_text(&read_again(&value)));
    println!(
        "{}", terrane_scalar_support::scalar_text(&__terrane_raised(read_deep(&value),
        633 /* terrane-site: tests/integration/projected-deep-rustdoc/case.trn:11:13-11:29 */))
    );
}
// Source: tests/integration/sequential-pipeline-native-copy/case.trn
// Namespace: sequential-pipeline-native-copy
fn identity_probe(value: CopyProbe) -> CopyProbe {
    return value;
}
fn positive(value: CopyProbe) -> bool {
    return {
        terrane_int_support::Int::from(
            match &value {
                __terrane_receiver => {
                    __terrane_raised(
                        std::panic::catch_unwind(
                                std::panic::AssertUnwindSafe(|| __terrane_receiver.value()),
                            )
                            .map_err(|payload| crate::__terrane_dependency_panic(
                                payload,
                                "terrane-query-witness",
                                "terrane_query_witness::CopyProbe::value",
                            )),

                            634 /* terrane-site: tests/integration/sequential-pipeline-native-copy/case.trn:11:13-11:25 */,
                    )
                }
            } as i128,
        )
    } > terrane_int_support::Int::from(0_i128);
}
fn test_scenario_terrane_sequential_pipeline_native_copy() {
    let values: terrane_collection_support::List<CopyProbe>;
    let collected: terrane_collection_support::List<CopyProbe>;
    let mapped: terrane_collection_support::List<CopyProbe>;
    values = terrane_collection_support::List::<
        CopyProbe,
    >::new(
        vec![
            { let __terrane_conversion_input_0 = terrane_int_support::Int::from(1_i128);
            __terrane_raised(terrane_static_trn_436f707950726f6265_new(__terrane_conversion_input_0),
            635 /* terrane-site: tests/integration/sequential-pipeline-native-copy/case.trn:14:21-14:38 */) },
            { let __terrane_conversion_input_0 = terrane_int_support::Int::from(2_i128);
            __terrane_raised(terrane_static_trn_436f707950726f6265_new(__terrane_conversion_input_0),
            636 /* terrane-site: tests/integration/sequential-pipeline-native-copy/case.trn:14:42-14:59 */) }
        ],
    );
    __terrane_raised(
        terrane_static_trn_436f707950726f6265_reset_clones(),

            637 /* terrane-site: tests/integration/sequential-pipeline-native-copy/case.trn:15:5-15:29 */,
    );
    collected = {
        let __terrane_pipeline_source = &values;
        let mut __terrane_pipeline_remaining_1 = {
            let __terrane_pipeline_count_1 = terrane_int_support::Int::from(1_i128);
            if __terrane_pipeline_count_1 <= terrane_int_support::Int::from(0_i64) {
                0
            } else {
                __terrane_pipeline_count_1.as_usize().unwrap_or(usize::MAX)
            }
        };
        let mut __terrane_pipeline_output: Vec<CopyProbe> = Vec::with_capacity(
            __terrane_pipeline_source
                .as_slice()
                .len()
                .min(__terrane_pipeline_remaining_1),
        );
        if !(__terrane_pipeline_remaining_1 == 0) {
            for __terrane_pipeline_item in __terrane_pipeline_source.as_slice() {
                {
                    __terrane_pipeline_remaining_1 -= 1;
                    __terrane_pipeline_output.push(*__terrane_pipeline_item);
                }
                if __terrane_pipeline_remaining_1 == 0 {
                    break;
                }
            }
        }
        terrane_collection_support::List::new(__terrane_pipeline_output)
    };
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_raised(terrane_static_trn_436f707950726f6265_clones(),
        638 /* terrane-site: tests/integration/sequential-pipeline-native-copy/case.trn:19:13-19:31 */))
    );
    mapped = {
        let __terrane_pipeline_source = &values;
        let __terrane_pipeline_callback_1 = positive;
        let __terrane_pipeline_callback_2 = identity_probe;
        let __terrane_pipeline_callback_3 = positive;
        let mut __terrane_pipeline_output: Vec<CopyProbe> = Vec::new();
        for __terrane_pipeline_item in __terrane_pipeline_source.as_slice() {
            '__terrane_pipeline_candidate: {
                if !__terrane_pipeline_callback_1(*__terrane_pipeline_item) {
                    break '__terrane_pipeline_candidate;
                }
                let __terrane_pipeline_mapped_2 = __terrane_pipeline_callback_2(
                    *__terrane_pipeline_item,
                );
                if !__terrane_pipeline_callback_3(__terrane_pipeline_mapped_2) {
                    break '__terrane_pipeline_candidate;
                }
                __terrane_pipeline_output.push(__terrane_pipeline_mapped_2);
            }
        }
        terrane_collection_support::List::new(__terrane_pipeline_output)
    };
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&__terrane_raised(terrane_static_trn_436f707950726f6265_clones(),
        639 /* terrane-site: tests/integration/sequential-pipeline-native-copy/case.trn:25:13-25:31 */))
    );
    println!(
        "{}{}{}{}{}",
        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(collected
        .length())), String::from(", "),
        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(mapped
        .length())), String::from(", "),
        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(values
        .length()))
    );
}
// Source: tests/integration/shared-loop-read-control/case.trn
// Namespace: shared-loop-read-control
fn test_scenario_terrane_shared_loop_read_control() {
    let mut values: terrane_collection_support::List<terrane_int_support::Int>;
    let alias: &terrane_collection_support::List<terrane_int_support::Int>;
    let mut value: &terrane_int_support::Int;
    let mut nested: &terrane_int_support::Int;
    let mut value_2: terrane_int_support::Int;
    let holder: Holder;
    let mut views: terrane_collection_support::List<terrane_query_witness::CopyView<'_>>;
    let mut view: &terrane_query_witness::CopyView<'_>;
    let mut nested_2: &terrane_query_witness::CopyView<'_>;
    values = terrane_collection_support::List::<
        terrane_int_support::Int,
    >::new(vec![terrane_int_support::Int::from(1_i128)]);
    alias = &values;
    let __terrane_iterable_0 = alias;
    let mut __terrane_iterator_0 = __terrane_iterable_0.terrane_borrowing_iterator();
    loop {
        value = match __terrane_iterator_0.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!("{}", terrane_scalar_support::scalar_text(&* value));
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(values
            .length()))
        );
        let __terrane_iterable_1 = &values;
        let mut __terrane_iterator_1 = __terrane_iterable_1.terrane_borrowing_iterator();
        loop {
            nested = match __terrane_iterator_1.next() {
                terrane_collection_support::IterationStep::Item(item) => item,
                terrane_collection_support::IterationStep::End => break,
            };
            println!("{}", terrane_scalar_support::scalar_text(&* nested));
        }
    }
    {
        let __terrane_collection_argument_0 = terrane_int_support::Int::from(2_i128);
        values.append(__terrane_collection_argument_0);
    };
    let __terrane_iterable_2 = values.clone();
    let mut __terrane_iterator_2 = terrane_collection_support::slice_iterator(
        __terrane_iterable_2.as_slice(),
    );
    loop {
        value_2 = match __terrane_iterator_2.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        {
            let __terrane_collection_argument_0 = terrane_int_support::Int::from(3_i128);
            values.append(__terrane_collection_argument_0);
        };
        println!("{}", terrane_scalar_support::scalar_text(&value_2));
    }
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(values
        .length()))
    );
    holder = __terrane_raised(
        terrane_static_trn_486f6c646572_new(),

            640 /* terrane-site: tests/integration/shared-loop-read-control/case.trn:18:14-18:26 */,
    );
    views = terrane_collection_support::List::<
        terrane_query_witness::CopyView<'_>,
    >::new(
        vec![
            { let value : terrane_query_witness::CopyView < '_ > = __terrane_raised(| |
            -> Result < _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((&holder).copy_view()) })) { Ok(result) =>
            result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::Holder::copy_view")) }; Ok:: < _, crate
            ::TerraneForeignError > (value) } } (), 641 /* terrane-site: tests/integration/shared-loop-read-control/case.trn:19:20-19:37 */); value }
        ],
    );
    let __terrane_iterable_3 = &views;
    let mut __terrane_iterator_3 = __terrane_iterable_3.terrane_borrowing_iterator();
    loop {
        view = match __terrane_iterator_3.next() {
            terrane_collection_support::IterationStep::Item(item) => item,
            terrane_collection_support::IterationStep::End => break,
        };
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((* view).size()) })) { Ok(result) =>
            result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-query-witness",
            "terrane_query_witness::CopyView::size")) }; Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128))
            } } (), 642 /* terrane-site: tests/integration/shared-loop-read-control/case.trn:21:17-21:27 */))
        );
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(views
            .length()))
        );
        let __terrane_iterable_4 = &views;
        let mut __terrane_iterator_4 = __terrane_iterable_4.terrane_borrowing_iterator();
        loop {
            nested_2 = match __terrane_iterator_4.next() {
                terrane_collection_support::IterationStep::Item(item) => item,
                terrane_collection_support::IterationStep::End => break,
            };
            println!(
                "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result
                < _, crate ::TerraneForeignError > { { let value = match
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
                crate ::TerraneForeignError > { Ok((* nested_2).size()) })) { Ok(result)
                => result ?, Err(payload) => return Err(crate
                ::__terrane_dependency_panic(payload, "terrane-query-witness",
                "terrane_query_witness::CopyView::size")) }; Ok:: < _, crate
                ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as
                u128)) } } (), 643 /* terrane-site: tests/integration/shared-loop-read-control/case.trn:24:21-24:33 */))
            );
        }
    }
    {
        let __terrane_collection_argument_0 = __terrane_raised(
            || -> Result<_, crate::TerraneForeignError> {
                {
                    let value = match std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| -> Result<
                            _,
                            crate::TerraneForeignError,
                        > { Ok((&holder).copy_view()) }),
                    ) {
                        Ok(result) => result?,
                        Err(payload) => {
                            return Err(
                                crate::__terrane_dependency_panic(
                                    payload,
                                    "terrane-query-witness",
                                    "terrane_query_witness::Holder::copy_view",
                                ),
                            );
                        }
                    };
                    Ok::<_, crate::TerraneForeignError>(value)
                }
            }(),

                644 /* terrane-site: tests/integration/shared-loop-read-control/case.trn:25:20-25:37 */,
        );
        views.push_unique(__terrane_collection_argument_0);
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(views
        .length()))
    );
}
// Source: <compiler-generated test registry>
// Namespace: core/testing/runner
fn __terrane_test_hex(value: &str) -> String {
    use std::fmt::Write as _;
    let mut encoded = String::with_capacity(value.len() * 2);
    for byte in value.as_bytes() {
        write!(encoded, "{byte:02x}").expect("writing to a string cannot fail");
    }
    encoded
}
fn __terrane_test_record(outcome: &str, error: &TerraneError) {
    let Ok(path) = std::env::var("TERRANE_TEST_RESULT") else {
        return;
    };
    let details = error.structured_details();
    let frames = error.source_frames();
    let mut record = format!(
        "1\n{}\n{}\n{}\n{}\n{}\n", outcome, __terrane_test_hex(&error.descriptor_name()),
        __terrane_test_hex(error.message()), details.len(), frames.len(),
    );
    for detail in details {
        record.push_str(&__terrane_test_hex(detail));
        record.push('\n');
    }
    for frame in frames {
        record.push_str(&__terrane_test_hex(&frame));
        record.push('\n');
    }
    let _ = std::fs::write(path, record);
}
fn main() {
    let selected = std::env::args().nth(1).unwrap_or_default();
    match selected.as_str() {
        "0" => {
            test_scenario_terrane_completion_finally_view_post_read();
        }
        "1" => {
            test_scenario_terrane_completion_native_catch_post_read();
        }
        "2" => {
            test_scenario_terrane_completion_native_post_read();
        }
        "3" => {
            test_scenario_terrane_generic_method_native_explicit();
        }
        "4" => {
            test_scenario_terrane_generic_method_native_inferred();
        }
        "5" => {
            test_scenario_terrane_generic_method_native_inline();
        }
        "6" => {
            test_scenario_terrane_generic_method_native_typed();
        }
        "7" => {
            test_scenario_terrane_native_alias_branch_rebind();
        }
        "8" => {
            test_scenario_terrane_native_alias_helper_rebind();
        }
        "9" => {
            test_scenario_terrane_native_alias_local_rebind();
        }
        "10" => {
            test_scenario_terrane_native_alias_opposite_branch_helper();
        }
        "11" => {
            test_scenario_terrane_native_alias_opposite_branch_ordinary();
        }
        "12" => {
            test_scenario_terrane_native_alias_transitive_rebind();
        }
        "13" => {
            test_scenario_terrane_native_borrowed_byte_ranges();
        }
        "14" => {
            if let Err(error) = test_scenario_terrane_native_borrowed_bytes() {
                let skipped = error.descriptor_name() == "/core/testing::test-skip";
                __terrane_test_record(
                    if skipped { "skipped" } else { "failed" },
                    &error,
                );
                std::process::exit(if skipped { 102 } else { 101 });
            }
        }
        "15" => {
            test_scenario_terrane_native_borrowed_iterator();
        }
        "16" => {
            test_scenario_terrane_native_borrowed_slice();
        }
        "17" => {
            test_scenario_terrane_native_borrowed_sum();
        }
        "18" => {
            if let Err(error) = test_scenario_terrane_native_checked_ordinal() {
                let skipped = error.descriptor_name() == "/core/testing::test-skip";
                __terrane_test_record(
                    if skipped { "skipped" } else { "failed" },
                    &error,
                );
                std::process::exit(if skipped { 102 } else { 101 });
            }
        }
        "19" => {
            test_scenario_terrane_native_copy_view_list_lender();
        }
        "20" => {
            test_scenario_terrane_native_copy_view_reassignment_snapshot();
        }
        "21" => {
            if let Err(error) = test_scenario_terrane_native_field_copy_clone_conversion() {
                let skipped = error.descriptor_name() == "/core/testing::test-skip";
                __terrane_test_record(
                    if skipped { "skipped" } else { "failed" },
                    &error,
                );
                std::process::exit(if skipped { 102 } else { 101 });
            }
        }
        "22" => {
            test_scenario_terrane_native_field_text();
        }
        "23" => {
            test_scenario_terrane_native_finally_only_rewrite();
        }
        "24" => {
            test_scenario_terrane_native_from_conversion();
        }
        "25" => {
            test_scenario_terrane_native_inferred_copy_view();
        }
        "26" => {
            test_scenario_terrane_native_loan_append_transfer();
        }
        "27" => {
            test_scenario_terrane_native_loan_chain_rebind_receiver();
        }
        "28" => {
            test_scenario_terrane_native_loan_exclusive_branch();
        }
        "29" => {
            test_scenario_terrane_native_loan_finally_copy_rebind();
        }
        "30" => {
            test_scenario_terrane_native_loan_fluent_nested_rebind();
        }
        "31" => {
            test_scenario_terrane_native_loan_helper_view_origin();
        }
        "32" => {
            test_scenario_terrane_native_loan_last_use_control();
        }
        "33" => {
            test_scenario_terrane_native_loan_loop_live_lender();
        }
        "34" => {
            test_scenario_terrane_native_loan_loop_refreshed();
        }
        "35" => {
            test_scenario_terrane_native_loan_map_set_lender();
        }
        "36" => {
            test_scenario_terrane_native_loan_owned_observation();
        }
        "37" => {
            test_scenario_terrane_native_loan_predicate_last_use();
        }
        "38" => {
            test_scenario_terrane_native_loan_predicate_switch();
        }
        "39" => {
            test_scenario_terrane_native_loan_predicate_three_arms();
        }
        "40" => {
            test_scenario_terrane_native_loan_rebound_alias_chain();
        }
        "41" => {
            test_scenario_terrane_native_loan_rebound_other();
        }
        "42" => {
            test_scenario_terrane_native_loan_rebound_same();
        }
        "43" => {
            test_scenario_terrane_native_loan_return_branch();
        }
        "44" => {
            test_scenario_terrane_native_loan_storage_alias_last_use();
        }
        "45" => {
            test_scenario_terrane_native_loan_try_finally_last_use();
        }
        "46" => {
            test_scenario_terrane_native_loan_try_local();
        }
        "47" => {
            test_scenario_terrane_native_loan_whole_last_use();
        }
        "48" => {
            test_scenario_terrane_native_loan_whole_move_last_use();
        }
        "49" => {
            test_scenario_terrane_native_loan_whole_mutate_last_use();
        }
        "50" => {
            test_scenario_terrane_native_loop_consuming_condition_break();
        }
        "51" => {
            test_scenario_terrane_native_loop_exit_conditional_break();
        }
        "52" => {
            test_scenario_terrane_native_loop_exit_for_break();
        }
        "53" => {
            test_scenario_terrane_native_loop_exit_nested_break();
        }
        "54" => {
            test_scenario_terrane_native_loop_exit_object_break();
        }
        "55" => {
            test_scenario_terrane_native_loop_exit_return();
        }
        "56" => {
            test_scenario_terrane_native_loop_exit_while_break();
        }
        "57" => {
            test_scenario_terrane_native_noncopy_view_loop_append();
        }
        "58" => {
            if let Err(error) = test_scenario_terrane_native_optional_text() {
                let skipped = error.descriptor_name() == "/core/testing::test-skip";
                __terrane_test_record(
                    if skipped { "skipped" } else { "failed" },
                    &error,
                );
                std::process::exit(if skipped { 102 } else { 101 });
            }
        }
        "59" => {
            if let Err(error) = test_scenario_terrane_native_ref_clone_repeat() {
                let skipped = error.descriptor_name() == "/core/testing::test-skip";
                __terrane_test_record(
                    if skipped { "skipped" } else { "failed" },
                    &error,
                );
                std::process::exit(if skipped { 102 } else { 101 });
            }
        }
        "60" => {
            if let Err(error) = test_scenario_terrane_native_required_enum_field() {
                let skipped = error.descriptor_name() == "/core/testing::test-skip";
                __terrane_test_record(
                    if skipped { "skipped" } else { "failed" },
                    &error,
                );
                std::process::exit(if skipped { 102 } else { 101 });
            }
        }
        "61" => {
            test_scenario_terrane_native_return_parameter_single();
        }
        "62" => {
            test_scenario_terrane_native_scoped_text();
        }
        "63" => {
            test_scenario_terrane_native_try_body_rewrite_control();
        }
        "64" => {
            test_scenario_terrane_native_try_catch_dominating_rewrite();
        }
        "65" => {
            test_scenario_terrane_native_try_conditional_rewrite();
        }
        "66" => {
            test_scenario_terrane_native_try_copy_finally_control();
        }
        "67" => {
            test_scenario_terrane_native_try_finally_dominating_rewrite();
        }
        "68" => {
            test_scenario_terrane_native_try_finally_rewrite_control();
        }
        "69" => {
            test_scenario_terrane_native_try_local_consume();
        }
        "70" => {
            test_scenario_terrane_native_try_outer_holder_argument();
        }
        "71" => {
            test_scenario_terrane_native_try_outer_holder_loop();
        }
        "72" => {
            test_scenario_terrane_native_try_outer_holder_once();
        }
        "73" => {
            test_scenario_terrane_native_try_unconditional_rewrite_control();
        }
        "74" => {
            test_scenario_terrane_native_typed_metadata();
        }
        "75" => {
            test_scenario_terrane_native_unordered_map_dead_lender_control();
        }
        "76" => {
            test_scenario_terrane_native_view_list_rebind();
        }
        "77" => {
            test_scenario_terrane_native_view_local_map_storage();
        }
        "78" => {
            test_scenario_terrane_native_view_loop_binders();
        }
        "79" => {
            test_scenario_terrane_native_view_map_entry_iteration();
        }
        "80" => {
            test_scenario_terrane_native_view_tuple_iteration();
        }
        "81" => {
            test_scenario_terrane_native_view_value_iteration();
        }
        "82" => {
            test_scenario_terrane_nested_noncopy_view_loops();
        }
        "83" => {
            test_scenario_terrane_nested_view_loops();
        }
        "84" => {
            test_scenario_terrane_nested_view_ref_value_loop();
        }
        "85" => {
            test_scenario_terrane_nested_view_value_ref_loop();
        }
        "86" => {
            test_scenario_terrane_nested_view_value_value_loop();
        }
        "87" => {
            test_scenario_terrane_projected_deep_rustdoc();
        }
        "88" => {
            test_scenario_terrane_sequential_pipeline_native_copy();
        }
        "89" => {
            test_scenario_terrane_shared_loop_read_control();
        }
        _ => {
            eprintln!("unknown Terrane test case");
            std::process::exit(103);
        }
    }
}
