// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn identity(value: terrane_int_support::Int) -> terrane_int_support::Int {
    return value.clone();
}
async fn identity_async(value: terrane_int_support::Int) -> terrane_int_support::Int {
    return value.clone();
}
fn use_local(offset: &terrane_int_support::Int) {
    let add_offset: std::boxed::Box<
        dyn Fn(terrane_int_support::Int) -> terrane_int_support::Int + '_,
    >;
    add_offset = {
        let offset = offset;
        std::boxed::Box::new(move |
            value: terrane_int_support::Int,
        | -> terrane_int_support::Int {
            return &value + &offset.clone();
        })
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0 =
        terrane_int_support::Int::from(2_i128); let __terrane_checked_native_input_0 =
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > {
        Ok(terrane_int_support::coerce:: < i64 > (&__terrane_conversion_input_0)
        .map_err(| error | crate ::TerraneForeignError(crate
        ::TerraneRaised::raised(error, crate ::TERRANE_NO_SITE))) ?) } (),
        0 /* terrane-site: src/main.trn:11:28-11:29 */); let
        __terrane_conversion_input_1 = &add_offset; __terrane_raised(| | -> Result < _,
        crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > {
        Ok(terrane_callback_witness::open_callback(__terrane_checked_native_input_0, {
        let callback = __terrane_conversion_input_1; move | callback_argument_0 : i64 | {
        { let callback_value =
        callback(terrane_int_support::Int::from(i128::from(callback_argument_0))); (| |
        Ok:: < _, crate ::TerraneForeignError > (terrane_int_support::coerce:: < i64 >
        (&callback_value).map_err(| error | crate ::TerraneForeignError(crate
        ::TerraneRaised::raised(error, crate ::TERRANE_NO_SITE))) ?)) ().unwrap_or_else(|
        error | std::panic::resume_unwind(std::boxed::Box::new(error.render()))) } } }))
        })) { Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-callback-witness",
        "terrane_callback_witness::open_callback")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) } }
        (), 1 /* terrane-site: src/main.trn:11:13-11:41 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1 =
        &add_offset; let __terrane_conversion_input_0 =
        terrane_int_support::Int::from(3_i128); let __terrane_checked_native_input_0 =
        __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > {
        Ok(terrane_int_support::coerce:: < i64 > (&__terrane_conversion_input_0)
        .map_err(| error | crate ::TerraneForeignError(crate
        ::TerraneRaised::raised(error, crate ::TERRANE_NO_SITE))) ?) } (),
        2 /* terrane-site: src/main.trn:12:59-12:60 */); __terrane_raised(| | ->
        Result < _, crate ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > {
        Ok(terrane_callback_witness::open_callback(__terrane_checked_native_input_0, {
        let callback = __terrane_conversion_input_1; move | callback_argument_0 : i64 | {
        { let callback_value =
        callback(terrane_int_support::Int::from(i128::from(callback_argument_0))); (| |
        Ok:: < _, crate ::TerraneForeignError > (terrane_int_support::coerce:: < i64 >
        (&callback_value).map_err(| error | crate ::TerraneForeignError(crate
        ::TerraneRaised::raised(error, crate ::TERRANE_NO_SITE))) ?)) ().unwrap_or_else(|
        error | std::panic::resume_unwind(std::boxed::Box::new(error.render()))) } } }))
        })) { Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-callback-witness",
        "terrane_callback_witness::open_callback")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) } }
        (), 3 /* terrane-site: src/main.trn:12:13-12:60 */) })
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&add_offset(terrane_int_support::Int::from(4_i128)))
    );
    drop(add_offset);
}
fn main() {
    __terrane_run(async move {
        let offset: terrane_int_support::Int;
        let values: terrane_collection_support::List<terrane_int_support::Int>;
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = terrane_int_support::Int::from(1_i128); let
            __terrane_checked_native_input_0 = __terrane_raised(| | -> Result < _, crate
            ::TerraneForeignError > { Ok(terrane_int_support::coerce:: < i64 >
            (&__terrane_conversion_input_0).map_err(| error | crate
            ::TerraneForeignError(crate ::TerraneRaised::raised(error, crate
            ::TERRANE_NO_SITE))) ?) } (), 4 /* terrane-site: src/main.trn:15:28-15:29 */); __terrane_raised(| | -> Result < _, crate
            ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > {
            Ok(terrane_callback_witness::open_callback(__terrane_checked_native_input_0,
            { let callback = identity; move | callback_argument_0 : i64 | { { let
            callback_value =
            callback(terrane_int_support::Int::from(i128::from(callback_argument_0))); (|
            | Ok:: < _, crate ::TerraneForeignError > (terrane_int_support::coerce:: <
            i64 > (&callback_value).map_err(| error | crate ::TerraneForeignError(crate
            ::TerraneRaised::raised(error, crate ::TERRANE_NO_SITE))) ?)) ()
            .unwrap_or_else(| error |
            std::panic::resume_unwind(std::boxed::Box::new(error.render()))) } } })) }))
            { Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-callback-witness",
            "terrane_callback_witness::open_callback")) }; Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) }
            } (), 5 /* terrane-site: src/main.trn:15:13-15:39 */) })
        );
        offset = terrane_int_support::Int::from(5_i128);
        use_local(&offset);
        values = terrane_collection_support::List::<
            terrane_int_support::Int,
        >::new(
            vec![
                terrane_int_support::Int::from(2_i128),
                terrane_int_support::Int::from(3_i128)
            ],
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = values; __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > {
            { let value = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| |
            -> Result < _, crate ::TerraneForeignError > {
            Ok(terrane_callback_witness::render_many(__terrane_conversion_input_0
            .into_vec().into_iter().map(| item | -> Result < _, crate
            ::TerraneForeignError > { Ok(terrane_int_support::coerce:: < i64 > (&item)
            .map_err(| error | crate ::TerraneForeignError(crate
            ::TerraneRaised::raised(error, crate ::TERRANE_NO_SITE))) ?) }).collect:: <
            Result < std::vec::Vec < i64 >, _ > > () ?)) })) { Ok(result) => result ?,
            Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-callback-witness", "terrane_callback_witness::render_many")) }; Ok::
            < _, crate ::TerraneForeignError > (value) } } (), 6 /* terrane-site: src/main.trn:19:13-19:32 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = terrane_int_support::Int::from(4_i128); let
            __terrane_checked_native_input_0 = __terrane_raised(| | -> Result < _, crate
            ::TerraneForeignError > { Ok(terrane_int_support::coerce:: < i64 >
            (&__terrane_conversion_input_0).map_err(| error | crate
            ::TerraneForeignError(crate ::TerraneRaised::raised(error, crate
            ::TERRANE_NO_SITE))) ?) } (), 7 /* terrane-site: src/main.trn:21:31-21:32 */); let __terrane_shared_argument_0 =
            __terrane_checked_native_input_0; let __terrane_conversion_input_1 =
            std::sync::Arc::new(move | argument_0 : terrane_int_support::Int | ->
            std::pin::Pin < Box < dyn Future < Output = _ > + Send > > {
            Box::pin(identity_async(argument_0)) }); let __terrane_shared_argument_1 = {
            let callback = __terrane_conversion_input_1; move | callback_argument_0 : i64
            | { let callback = callback.clone(); let callback_future =
            callback(terrane_int_support::Int::from(i128::from(callback_argument_0)));
            Box::pin(async move { { let callback_value = callback_future. await; (| |
            Ok:: < _, crate ::TerraneForeignError > (terrane_int_support::coerce:: < i64
            > (&callback_value).map_err(| error | crate ::TerraneForeignError(crate
            ::TerraneRaised::raised(error, crate ::TERRANE_NO_SITE))) ?)) ()
            .unwrap_or_else(| error |
            std::panic::resume_unwind(std::boxed::Box::new(error.render()))) } }) } };
            __terrane_traced(__terrane_await({ let __terrane_future = { let
            __terrane_call = crate ::__terrane_dependency_unwind(| |
            terrane_callback_witness::open_async(__terrane_shared_argument_0,
            __terrane_shared_argument_1)); Box::pin(async move { { let value = crate
            ::__terrane_dependency_await_unwind(__terrane_call, std::convert::identity).
            await .map_err(| payload | crate ::__terrane_dependency_panic(payload,
            "terrane-callback-witness", "terrane_callback_witness::open_async")) ?; Ok::
            < _, crate ::TerraneForeignError >
            (terrane_int_support::Int::from(i128::from(value))) } }) }; async move {
            __terrane_raised_err(__terrane_future. await, 8 /* terrane-site: src/main.trn:21:19-21:48 */) } }). await, 9 /* terrane-site: src/main.trn:21:18-21:49 */) })
        );
    });
}
