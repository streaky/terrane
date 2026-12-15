// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn produce() -> terrane_int_support::Int {
    return terrane_int_support::Int::from(42_i128);
}
fn length(value: String) -> terrane_int_support::Int {
    return terrane_int_support::Int::from(
        terrane_string_support::length(&value) as i128,
    );
}
async fn produce_async() -> terrane_int_support::Int {
    return terrane_int_support::Int::from(42_i128);
}
async fn produce_async_one_argument(
    value: terrane_int_support::Int,
) -> terrane_int_support::Int {
    return &value + &terrane_int_support::Int::from(1_i128);
}
async fn produce_async_output() -> terrane_int_support::Int {
    return terrane_int_support::Int::from(300_i128);
}
fn initial() -> String {
    return String::from("value");
}
fn initial_message() -> terrane_int_support::Int {
    return terrane_int_support::Int::from(7_i128);
}
fn combine(state: String, message: terrane_int_support::Int) -> String {
    let _ = &message;
    return state;
}
fn no_argument() -> terrane_int_support::Int {
    return terrane_int_support::Int::from(0_i128);
}
fn one_argument(value: terrane_int_support::Int) -> terrane_int_support::Int {
    return value.clone();
}
fn view_value(state: &terrane_int_support::Int) -> terrane_int_support::Int {
    return state.clone() + terrane_int_support::Int::from(0_i128);
}
fn main() {
    __terrane_run(async move {
        let mut router: MethodRouter;
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(terrane_callable_recipe_witness::invoke({
            let callback = produce; move | | { { let callback_value = callback(); (| |
            Ok:: < _, crate ::TerraneForeignError > (terrane_int_support::coerce:: < i64
            > (&callback_value).map_err(| error | crate ::TerraneForeignError(crate
            ::TerraneRaised::raised(error, crate ::TERRANE_NO_SITE))) ?)) ()
            .unwrap_or_else(| error |
            std::panic::resume_unwind(std::boxed::Box::new(error.render()))) } } })) }))
            { Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-callable-recipe-witness",
            "terrane_callable_recipe_witness::invoke")) }; Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) }
            } (), 0 /* terrane-site: src/main.trn:41:13-41:28 */))
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = String::from("one"); __terrane_raised(| | -> Result < _, crate
            ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > {
            Ok(terrane_callable_recipe_witness::transform(__terrane_conversion_input_0, {
            let callback = length; move | callback_argument_0 : String | { { let
            callback_value = callback(callback_argument_0); (| | Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::coerce:: < i64 >
            (&callback_value).map_err(| error | crate ::TerraneForeignError(crate
            ::TerraneRaised::raised(error, crate ::TERRANE_NO_SITE))) ?)) ()
            .unwrap_or_else(| error |
            std::panic::resume_unwind(std::boxed::Box::new(error.render()))) } } })) }))
            { Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-callable-recipe-witness",
            "terrane_callable_recipe_witness::transform")) }; Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) }
            } (), 1 /* terrane-site: src/main.trn:42:13-42:37 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = String::from("two"); __terrane_raised(| | -> Result < _, crate
            ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > {
            Ok(terrane_callable_recipe_witness::mutate(__terrane_conversion_input_0, {
            let callback = length; move | callback_argument_0 : String | { { let
            callback_value = callback(callback_argument_0); (| | Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::coerce:: < i64 >
            (&callback_value).map_err(| error | crate ::TerraneForeignError(crate
            ::TerraneRaised::raised(error, crate ::TERRANE_NO_SITE))) ?)) ()
            .unwrap_or_else(| error |
            std::panic::resume_unwind(std::boxed::Box::new(error.render()))) } } })) }))
            { Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-callable-recipe-witness",
            "terrane_callable_recipe_witness::mutate")) }; Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) }
            } (), 2 /* terrane-site: src/main.trn:43:13-43:34 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = std::sync::Arc::new(move | | -> std::pin::Pin < Box < dyn Future < Output =
            _ > + Send > > { Box::pin(produce_async()) }); __terrane_raised(| | -> Result
            < _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(terrane_callable_recipe_witness::install({
            let callback = __terrane_conversion_input_0; move | | { let callback =
            callback.clone(); let callback_future = callback(); Box::pin(async move { {
            let callback_value = callback_future. await; (| | Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::coerce:: < i64 >
            (&callback_value).map_err(| error | crate ::TerraneForeignError(crate
            ::TerraneRaised::raised(error, crate ::TERRANE_NO_SITE))) ?)) ()
            .unwrap_or_else(| error |
            std::panic::resume_unwind(std::boxed::Box::new(error.render()))) } }) } }))
            })) { Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-callable-recipe-witness",
            "terrane_callable_recipe_witness::install")) }; Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::Int::from_u128(value as u128))
            } } (), 3 /* terrane-site: src/main.trn:44:13-44:35 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1
            = terrane_int_support::Int::from(7_i128); let
            __terrane_checked_native_input_1 = __terrane_raised(| | -> Result < _, crate
            ::TerraneForeignError > { Ok(terrane_int_support::coerce:: < i64 >
            (&__terrane_conversion_input_1).map_err(| error | crate
            ::TerraneForeignError(crate ::TerraneRaised::raised(error, crate
            ::TERRANE_NO_SITE))) ?) } (), 4 /* terrane-site: src/main.trn:45:38-45:39 */); __terrane_raised(| | -> Result < _, crate
            ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > {
            Ok(terrane_callable_recipe_witness::run_correlated(initial,
            __terrane_checked_native_input_1, { let callback = combine; move |
            callback_argument_0 : String, callback_argument_1 : i64 | {
            callback(callback_argument_0,
            terrane_int_support::Int::from(i128::from(callback_argument_1))) } })) })) {
            Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-callable-recipe-witness",
            "terrane_callable_recipe_witness::run_correlated")) }; Ok:: < _, crate
            ::TerraneForeignError > (value) } } (), 5 /* terrane-site: src/main.trn:45:13-45:48 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > {
            Ok(terrane_callable_recipe_witness::compose(initial, { let callback =
            initial_message; move | | { { let callback_value = callback(); (| | Ok:: < _,
            crate ::TerraneForeignError > (terrane_int_support::coerce:: < i64 >
            (&callback_value).map_err(| error | crate ::TerraneForeignError(crate
            ::TerraneRaised::raised(error, crate ::TERRANE_NO_SITE))) ?)) ()
            .unwrap_or_else(| error |
            std::panic::resume_unwind(std::boxed::Box::new(error.render()))) } } }, { let
            callback = combine; move | callback_argument_0 : String, callback_argument_1
            : i64 | { callback(callback_argument_0,
            terrane_int_support::Int::from(i128::from(callback_argument_1))) } })) })) {
            Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-callable-recipe-witness",
            "terrane_callable_recipe_witness::compose")) }; Ok:: < _, crate
            ::TerraneForeignError > (value) } } (), 6 /* terrane-site: src/main.trn:46:13-46:55 */))
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > {
            Ok(terrane_callable_recipe_witness::accepts_handler({ let callback =
            no_argument; move | | { { let callback_value = callback(); (| | Ok:: < _,
            crate ::TerraneForeignError > (terrane_int_support::coerce:: < i64 >
            (&callback_value).map_err(| error | crate ::TerraneForeignError(crate
            ::TerraneRaised::raised(error, crate ::TERRANE_NO_SITE))) ?)) ()
            .unwrap_or_else(| error |
            std::panic::resume_unwind(std::boxed::Box::new(error.render()))) } } })) }))
            { Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-callable-recipe-witness",
            "terrane_callable_recipe_witness::accepts_handler")) }; Ok:: < _, crate
            ::TerraneForeignError > (value) } } (), 7 /* terrane-site: src/main.trn:47:13-47:41 */))
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > {
            Ok(terrane_callable_recipe_witness::accepts_handler({ let callback =
            one_argument; move | callback_argument_0 : i64 | { { let callback_value =
            callback(terrane_int_support::Int::from(i128::from(callback_argument_0))); (|
            | Ok:: < _, crate ::TerraneForeignError > (terrane_int_support::coerce:: <
            i64 > (&callback_value).map_err(| error | crate ::TerraneForeignError(crate
            ::TerraneRaised::raised(error, crate ::TERRANE_NO_SITE))) ?)) ()
            .unwrap_or_else(| error |
            std::panic::resume_unwind(std::boxed::Box::new(error.render()))) } } })) }))
            { Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-callable-recipe-witness",
            "terrane_callable_recipe_witness::accepts_handler")) }; Ok:: < _, crate
            ::TerraneForeignError > (value) } } (), 8 /* terrane-site: src/main.trn:48:13-48:42 */))
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1
            = std::sync::Arc::new(view_value); let __terrane_checked_native_input_1 =
            __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { Ok({ let
            callback = __terrane_conversion_input_1; move | callback_argument_0 : &'_ i64
            | { { let callback_value =
            callback(&terrane_int_support::Int::from(i128::from(* callback_argument_0)));
            (| | Ok:: < _, crate ::TerraneForeignError > (terrane_int_support::coerce:: <
            i64 > (&callback_value).map_err(| error | crate ::TerraneForeignError(crate
            ::TerraneRaised::raised(error, crate ::TERRANE_NO_SITE))) ?)) ()
            .unwrap_or_else(| error |
            std::panic::resume_unwind(std::boxed::Box::new(error.render()))) } } }) } (),
            9 /* terrane-site: src/main.trn:49:24-49:34 */); __terrane_raised(| | ->
            Result < _, crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok(terrane_callable_recipe_witness::render::
            < i64 > (&4, __terrane_checked_native_input_1)) })) { Ok(result) => result ?,
            Err(payload) => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-callable-recipe-witness",
            "terrane_callable_recipe_witness::render")) }; Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) }
            } (), 10 /* terrane-site: src/main.trn:49:13-49:34 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = __terrane_raised(blank(), 11 /* terrane-site: src/main.trn:50:22-50:28 */);
            __terrane_raised(accept(__terrane_conversion_input_0), 12 /* terrane-site: src/main.trn:50:13-50:29 */) })
        );
        router = __terrane_raised(
            terrane_static_trn_4d6574686f64526f75746572_new(),
            13 /* terrane-site: src/main.trn:51:27-51:45 */,
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_traced(__terrane_await({
            let __terrane_native_input_0 = router; let __terrane_source_input_0 =
            std::sync::Arc::new(move | | -> std::pin::Pin < Box < dyn Future < Output = _
            > + Send > > { Box::pin(produce_async()) }); let __terrane_shared_argument_0
            = __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { Ok({
            let callback = __terrane_source_input_0; move | | { let callback = callback
            .clone(); let callback_future = callback(); Box::pin(async move { { let
            callback_value = callback_future. await; (| | Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::coerce:: < i64 >
            (&callback_value).map_err(| error | crate ::TerraneForeignError(crate
            ::TerraneRaised::raised(error, crate ::TERRANE_NO_SITE))) ?)) ()
            .unwrap_or_else(| error |
            std::panic::resume_unwind(std::boxed::Box::new(error.render()))) } }) } }) }
            (), 14 /* terrane-site: src/main.trn:52:36-52:49 */); { let
            __terrane_future = { let __terrane_call = crate
            ::__terrane_dependency_unwind(| | __terrane_native_input_0
            .dispatch(__terrane_shared_argument_0)); Box::pin(async move { { let value =
            crate ::__terrane_dependency_await_unwind(__terrane_call,
            std::convert::identity). await .map_err(| payload | crate
            ::__terrane_dependency_panic(payload, "terrane-callable-recipe-witness",
            "terrane_callable_recipe_witness::MethodRouter::dispatch")) ?; Ok:: < _,
            crate ::TerraneForeignError > (value) } }) }; async move {
            __terrane_raised_err(__terrane_future. await, 15 /* terrane-site: src/main.trn:52:19-52:49 */) } } }). await, 15 /* terrane-site: src/main.trn:52:19-52:49 */))
        );
        router = __terrane_raised(
            terrane_static_trn_4d6574686f64526f75746572_new(),
            16 /* terrane-site: src/main.trn:53:27-53:45 */,
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_traced(__terrane_await({
            let __terrane_native_input_0 = router; let __terrane_source_input_0 =
            std::sync::Arc::new(move | | -> std::pin::Pin < Box < dyn Future < Output = _
            > + Send > > { Box::pin(produce_async_output()) }); let
            __terrane_shared_argument_0 = __terrane_raised(| | -> Result < _, crate
            ::TerraneForeignError > { Ok({ let callback = __terrane_source_input_0; move
            | | { let callback = callback.clone(); let callback_future = callback();
            Box::pin(async move { { let callback_value = callback_future. await; (| |
            Ok:: < _, crate ::TerraneForeignError > (terrane_int_support::coerce:: < i64
            > (&callback_value).map_err(| error | crate ::TerraneForeignError(crate
            ::TerraneRaised::raised(error, crate ::TERRANE_NO_SITE))) ?)) ()
            .unwrap_or_else(| error |
            std::panic::resume_unwind(std::boxed::Box::new(error.render()))) } }) } }) }
            (), 17 /* terrane-site: src/main.trn:54:36-54:56 */); { let
            __terrane_future = { let __terrane_call = crate
            ::__terrane_dependency_unwind(| | __terrane_native_input_0
            .dispatch(__terrane_shared_argument_0)); Box::pin(async move { { let value =
            crate ::__terrane_dependency_await_unwind(__terrane_call,
            std::convert::identity). await .map_err(| payload | crate
            ::__terrane_dependency_panic(payload, "terrane-callable-recipe-witness",
            "terrane_callable_recipe_witness::MethodRouter::dispatch")) ?; Ok:: < _,
            crate ::TerraneForeignError > (value) } }) }; async move {
            __terrane_raised_err(__terrane_future. await, 18 /* terrane-site: src/main.trn:54:19-54:56 */) } } }). await, 18 /* terrane-site: src/main.trn:54:19-54:56 */))
        );
        router = __terrane_raised(
            terrane_static_trn_4d6574686f64526f75746572_new(),
            19 /* terrane-site: src/main.trn:55:27-55:45 */,
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_traced(__terrane_await({
            let __terrane_native_input_0 = router; let __terrane_source_input_0 =
            std::sync::Arc::new(move | argument_0 : terrane_int_support::Int | ->
            std::pin::Pin < Box < dyn Future < Output = _ > + Send > > {
            Box::pin(produce_async_one_argument(argument_0)) }); let
            __terrane_shared_argument_0 = __terrane_raised(| | -> Result < _, crate
            ::TerraneForeignError > { Ok({ let callback = __terrane_source_input_0; move
            | callback_argument_0 : i64 | { let callback = callback.clone(); let
            callback_future =
            callback(terrane_int_support::Int::from(i128::from(callback_argument_0)));
            Box::pin(async move { { let callback_value = callback_future. await; (| |
            Ok:: < _, crate ::TerraneForeignError > (terrane_int_support::coerce:: < i64
            > (&callback_value).map_err(| error | crate ::TerraneForeignError(crate
            ::TerraneRaised::raised(error, crate ::TERRANE_NO_SITE))) ?)) ()
            .unwrap_or_else(| error |
            std::panic::resume_unwind(std::boxed::Box::new(error.render()))) } }) } }) }
            (), 20 /* terrane-site: src/main.trn:56:36-56:62 */); { let
            __terrane_future = { let __terrane_call = crate
            ::__terrane_dependency_unwind(| | __terrane_native_input_0
            .dispatch(__terrane_shared_argument_0)); Box::pin(async move { { let value =
            crate ::__terrane_dependency_await_unwind(__terrane_call,
            std::convert::identity). await .map_err(| payload | crate
            ::__terrane_dependency_panic(payload, "terrane-callable-recipe-witness",
            "terrane_callable_recipe_witness::MethodRouter::dispatch")) ?; Ok:: < _,
            crate ::TerraneForeignError > (value) } }) }; async move {
            __terrane_raised_err(__terrane_future. await, 21 /* terrane-site: src/main.trn:56:19-56:62 */) } } }). await, 21 /* terrane-site: src/main.trn:56:19-56:62 */))
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = __terrane_traced(__terrane_await({ let __terrane_source_input_0 =
            std::sync::Arc::new(move | argument_0 : terrane_int_support::Int | ->
            std::pin::Pin < Box < dyn Future < Output = _ > + Send > > {
            Box::pin(produce_async_one_argument(argument_0)) }); let
            __terrane_shared_argument_0 = __terrane_raised(| | -> Result < _, crate
            ::TerraneForeignError > { Ok({ let callback = __terrane_source_input_0; move
            | callback_argument_0 : i64 | { let callback = callback.clone(); let
            callback_future =
            callback(terrane_int_support::Int::from(i128::from(callback_argument_0)));
            Box::pin(async move { { let callback_value = callback_future. await; (| |
            Ok:: < _, crate ::TerraneForeignError > (terrane_int_support::coerce:: < i64
            > (&callback_value).map_err(| error | crate ::TerraneForeignError(crate
            ::TerraneRaised::raised(error, crate ::TERRANE_NO_SITE))) ?)) ()
            .unwrap_or_else(| error |
            std::panic::resume_unwind(std::boxed::Box::new(error.render()))) } }) } }) }
            (), 22 /* terrane-site: src/main.trn:57:52-57:78 */); { let
            __terrane_future = { let __terrane_call = crate
            ::__terrane_dependency_unwind(| |
            terrane_callable_recipe_witness::registered(__terrane_shared_argument_0));
            Box::pin(async move { { let value = crate
            ::__terrane_dependency_await_unwind(__terrane_call, std::convert::identity).
            await .map_err(| payload | crate ::__terrane_dependency_panic(payload,
            "terrane-callable-recipe-witness",
            "terrane_callable_recipe_witness::registered")) ?; Ok:: < _, crate
            ::TerraneForeignError > (value) } }) }; async move {
            __terrane_raised_err(__terrane_future. await, 23 /* terrane-site: src/main.trn:57:40-57:78 */) } } }). await, 23 /* terrane-site: src/main.trn:57:40-57:78 */);
            __terrane_raised(registration_value(__terrane_conversion_input_0),
            24 /* terrane-site: src/main.trn:57:13-57:79 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = __terrane_traced(__terrane_await({ let __terrane_source_input_0 =
            std::sync::Arc::new(move | argument_0 : terrane_int_support::Int | ->
            std::pin::Pin < Box < dyn Future < Output = _ > + Send > > {
            Box::pin(produce_async_one_argument(argument_0)) }); let
            __terrane_shared_argument_0 = __terrane_raised(| | -> Result < _, crate
            ::TerraneForeignError > { Ok({ let callback = __terrane_source_input_0; move
            | callback_argument_0 : i64 | { let callback = callback.clone(); let
            callback_future =
            callback(terrane_int_support::Int::from(i128::from(callback_argument_0)));
            Box::pin(async move { { let callback_value = callback_future. await; (| |
            Ok:: < _, crate ::TerraneForeignError > (terrane_int_support::coerce:: < i64
            > (&callback_value).map_err(| error | crate ::TerraneForeignError(crate
            ::TerraneRaised::raised(error, crate ::TERRANE_NO_SITE))) ?)) ()
            .unwrap_or_else(| error |
            std::panic::resume_unwind(std::boxed::Box::new(error.render()))) } }) } }) }
            (), 25 /* terrane-site: src/main.trn:58:63-58:89 */); { let
            __terrane_future = { let __terrane_call = crate
            ::__terrane_dependency_unwind(| |
            terrane_callable_recipe_witness::registered(__terrane_shared_argument_0));
            Box::pin(async move { { let value = crate
            ::__terrane_dependency_await_unwind(__terrane_call, std::convert::identity).
            await .map_err(| payload | crate ::__terrane_dependency_panic(payload,
            "terrane-callable-recipe-witness",
            "terrane_callable_recipe_witness::registered")) ?; Ok:: < _, crate
            ::TerraneForeignError > (value) } }) }; async move {
            __terrane_raised_err(__terrane_future. await, 26 /* terrane-site: src/main.trn:58:51-58:89 */) } } }). await, 26 /* terrane-site: src/main.trn:58:51-58:89 */);
            __terrane_raised(registration_value_with_state(__terrane_conversion_input_0),
            27 /* terrane-site: src/main.trn:58:13-58:90 */) })
        );
    });
}
