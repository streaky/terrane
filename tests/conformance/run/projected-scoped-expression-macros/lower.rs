// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn render<'view>(state: &'view State) -> witness::Element<'view, ()> {
    let mut children: Option<
        terrane_collection_support::List<witness::Element<'_, ()>>,
    > = None;
    let mut child: &State;
    let _ = children
        .insert(
            terrane_collection_support::List::<witness::Element<'_, ()>>::new(vec![]),
        );
    let __terrane_iterable_0 = &state.children;
    let mut __terrane_iterator_0 = __terrane_iterable_0.iter();
    loop {
        child = match __terrane_iterator_0.next() {
            Some(item) => item,
            None => break,
        };
        {
            let __terrane_collection_argument_0 = render(child);
            children
                .as_mut()
                .expect("flow-proven available binding")
                .push_unique(__terrane_collection_argument_0);
        };
    }
    let mut __terrane_completion_0: TerraneCompletion<witness::Element<'_, ()>> = (|| {
        let __terrane_try_0: TerraneCompletion<witness::Element<'_, ()>> = (|| {
            return TerraneCompletion::Return({
                let value: witness::Element<'_, ()> = witness::container(
                        __terrane_raised_completion!(
                            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
                            Result < _, crate ::TerraneMacroError > {
                            Ok(witness::column!(witness::text!("macro {}", 7_i64),
                            witness::row!(witness::text!("nested {}", 11_i64), { let
                            __terrane_conversion_input_0 = __terrane_raised_err(| | ->
                            Result < _, crate ::TerraneForeignError > { { let value =
                            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|
                            | -> Result < _, crate ::TerraneForeignError > { Ok((&*
                            state).get_label()) })) { Ok(result) => result ?,
                            Err(payload) => return Err(crate
                            ::__terrane_dependency_panic(payload,
                            "terrane-scoped-macro-witness", "witness::State::get_label"))
                            }; Ok:: < _, crate ::TerraneForeignError > (value.to_owned())
                            } } (), 0 /* terrane-site: src/main.trn:10:138-10:154 */)
                            ?; __terrane_raised_err(| | -> Result < _, crate
                            ::TerraneForeignError > { { let value = match
                            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
                            Result < _, crate ::TerraneForeignError > {
                            Ok(witness::text(__terrane_conversion_input_0)) })) {
                            Ok(result) => result ?, Err(payload) => return Err(crate
                            ::__terrane_dependency_panic(payload,
                            "terrane-scoped-macro-witness", "witness::text")) }; Ok:: <
                            _, crate ::TerraneForeignError > (value) } } (),
                            1 /* terrane-site: src/main.trn:10:122-10:155 */) ? }),
                            witness::row(children.take()
                            .expect("flow-proven availability").into_unique_vec()
                            .into_iter().map(Into::into).collect:: < Vec < _ > > ())))
                            })).unwrap_or_else(| payload | Err(crate
                            ::__terrane_dependency_panic(payload,
                            "terrane-scoped-macro-witness", "witness::column").into())),
                            2 /* terrane-site: src/main.trn:10:35-10:183 */
                        ),
                    )
                    .into();
                value
            });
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
    let __terrane_finally_0: TerraneCompletion<witness::Element<'_, ()>> = (|| {
        println!("{}", String::from("render finally"));
        TerraneCompletion::Normal
    })();
    match __terrane_finally_0 {
        TerraneCompletion::Normal => {}
        replacement => __terrane_completion_0 = replacement,
    }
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
fn main() {
    let mut children: terrane_collection_support::List<State>;
    let state: State;
    children = terrane_collection_support::List::<State>::new(vec![]);
    {
        let __terrane_collection_argument_0 = {
            let __terrane_conversion_input_0 = String::from("first borrowed leaf");
            __terrane_raised(
                terrane_static_trn_5374617465_new(__terrane_conversion_input_0),
                3 /* terrane-site: src/main.trn:15:23-15:56 */,
            )
        };
        children.append(__terrane_collection_argument_0);
    };
    {
        let __terrane_collection_argument_0 = {
            let __terrane_conversion_input_0 = String::from("second borrowed leaf");
            __terrane_raised(
                terrane_static_trn_5374617465_new(__terrane_conversion_input_0),
                4 /* terrane-site: src/main.trn:16:23-16:57 */,
            )
        };
        children.append(__terrane_collection_argument_0);
    };
    state = {
        let __terrane_conversion_input_0 = String::from("borrowed root");
        let __terrane_conversion_input_1 = children;
        __terrane_raised(
            terrane_static_trn_5374617465_branch(
                __terrane_conversion_input_0,
                __terrane_conversion_input_1,
            ),
            5 /* terrane-site: src/main.trn:17:13-17:53 */,
        )
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1 =
        render; __terrane_raised(inspect(&state, __terrane_conversion_input_1),
        6 /* terrane-site: src/main.trn:18:13-18:35 */) })
    );
}
