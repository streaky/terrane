// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: finalizer-task-group
async fn child(value: terrane_int_support::Int) -> terrane_int_support::Int {
    return value.clone();
}
async fn trial(stop: bool) -> terrane_int_support::Int {
    __terrane_group_frame(async move {
            let group: TerraneTaskGroup<terrane_int_support::Int>;
            let mut nested: Option<TerraneTaskGroup<terrane_int_support::Int>> = None;
            let mut nested_results: Option<
                terrane_collection_support::List<
                    TerraneTaskOutcome<terrane_int_support::Int>,
                >,
            > = None;
            let mut outcomes: Option<
                terrane_collection_support::List<
                    TerraneTaskOutcome<terrane_int_support::Int>,
                >,
            > = None;
            group = TerraneTaskGroup::<terrane_int_support::Int>::new();
            {
                let __terrane_child = {
                    let __terrane_scope = group.scope();
                    let __terrane_cancel = __terrane_scope.cancellation();
                    let __terrane_deadline = __terrane_scope.deadline.clone();
                    let __terrane_spawned_task = child(
                        terrane_int_support::Int::from(1_i128),
                    );
                    TerraneScopedTask::spawn(async move {
                        match __terrane_cancellable(
                                __terrane_spawned_task,
                                __terrane_cancel,
                                __terrane_deadline,
                            )
                            .await
                        {
                            Some(value) => TerraneTaskResult::Completed(value),
                            None => TerraneTaskResult::Cancelled,
                        }
                    })
                };
                group.spawn(__terrane_child);
            };
            let mut __terrane_finally_guard_0 = __terrane_finally_guard();
            let __terrane_maybe_completion_0: Option<
                TerraneCompletion<terrane_int_support::Int>,
            > = __terrane_cancel_operation(
                    &__terrane_finally_guard_0,
                    async {
                        let __terrane_try_0: TerraneCompletion<
                            terrane_int_support::Int,
                        > = async {
                            if stop {
                                return TerraneCompletion::Return(
                                    terrane_int_support::Int::from(4_i128),
                                );
                            }
                            TerraneCompletion::Normal
                        }
                            .await;
                        match __terrane_try_0 {
                            TerraneCompletion::Return(value) => {
                                return TerraneCompletion::Return(value);
                            }
                            TerraneCompletion::Break => return TerraneCompletion::Break,
                            TerraneCompletion::Continue => {
                                return TerraneCompletion::Continue;
                            }
                            TerraneCompletion::Normal => {}
                            TerraneCompletion::Error(__terrane_error_0) => {
                                let mut __terrane_handled_0 = false;
                                if !__terrane_handled_0 {
                                    return TerraneCompletion::Error(__terrane_error_0);
                                }
                            }
                        }
                        TerraneCompletion::Normal
                    },
                )
                .await;
            let __terrane_cancelled_0 = __terrane_maybe_completion_0.is_none();
            let mut __terrane_completion_0 = __terrane_maybe_completion_0
                .unwrap_or(TerraneCompletion::Normal);
            let __terrane_finally_0: TerraneCompletion<terrane_int_support::Int> = async {
                let mut __terrane_finally_guard_1 = __terrane_finally_guard();
                let __terrane_maybe_completion_1: Option<
                    TerraneCompletion<terrane_int_support::Int>,
                > = __terrane_cancel_operation(
                        &__terrane_finally_guard_1,
                        async {
                            let __terrane_try_1: TerraneCompletion<
                                terrane_int_support::Int,
                            > = async {
                                let _ = nested
                                    .insert(
                                        TerraneTaskGroup::<terrane_int_support::Int>::new(),
                                    );
                                {
                                    let __terrane_child = {
                                        let __terrane_scope = nested
                                            .as_ref()
                                            .expect("flow-proven available binding")
                                            .scope();
                                        let __terrane_cancel = __terrane_scope.cancellation();
                                        let __terrane_deadline = __terrane_scope.deadline.clone();
                                        let __terrane_spawned_task = child(
                                            terrane_int_support::Int::from(2_i128),
                                        );
                                        TerraneScopedTask::spawn(async move {
                                            match __terrane_cancellable(
                                                    __terrane_spawned_task,
                                                    __terrane_cancel,
                                                    __terrane_deadline,
                                                )
                                                .await
                                            {
                                                Some(value) => TerraneTaskResult::Completed(value),
                                                None => TerraneTaskResult::Cancelled,
                                            }
                                        })
                                    };
                                    nested
                                        .as_ref()
                                        .expect("flow-proven available binding")
                                        .spawn(__terrane_child);
                                };
                                let _ = nested_results
                                    .insert(
                                        __terrane_await(
                                                std::boxed::Box::pin(
                                                    nested
                                                        .take()
                                                        .expect("flow-proven availability")
                                                        .prepare_drain(),
                                                ),
                                            )
                                            .await,
                                    );
                                println!(
                                    "{}",
                                    terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(nested_results
                                    .as_ref().expect("flow-proven available binding").length()))
                                );
                                TerraneCompletion::Normal
                            }
                                .await;
                            match __terrane_try_1 {
                                TerraneCompletion::Return(value) => {
                                    return TerraneCompletion::Return(value);
                                }
                                TerraneCompletion::Break => return TerraneCompletion::Break,
                                TerraneCompletion::Continue => {
                                    return TerraneCompletion::Continue;
                                }
                                TerraneCompletion::Normal => {}
                                TerraneCompletion::Error(__terrane_error_1) => {
                                    let mut __terrane_handled_1 = false;
                                    if !__terrane_handled_1 {
                                        return TerraneCompletion::Error(__terrane_error_1);
                                    }
                                }
                            }
                            TerraneCompletion::Normal
                        },
                    )
                    .await;
                let __terrane_cancelled_1 = __terrane_maybe_completion_1.is_none();
                let mut __terrane_completion_1 = __terrane_maybe_completion_1
                    .unwrap_or(TerraneCompletion::Normal);
                let __terrane_finally_1: TerraneCompletion<terrane_int_support::Int> = async {
                    let _ = outcomes
                        .insert(
                            __terrane_await(std::boxed::Box::pin(group.prepare_drain()))
                                .await,
                        );
                    println!(
                        "{}",
                        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(outcomes
                        .as_ref().expect("flow-proven available binding").length()))
                    );
                    TerraneCompletion::Normal
                }
                    .await;
                match __terrane_finally_1 {
                    TerraneCompletion::Normal => {}
                    replacement => __terrane_completion_1 = replacement,
                }
                if __terrane_cancelled_1
                    && matches!(&__terrane_completion_1, TerraneCompletion::Normal)
                {
                    __terrane_finish_cancelled_finally(__terrane_finally_guard_1).await;
                }
                __terrane_finally_guard_1.finish();
                match __terrane_completion_1 {
                    TerraneCompletion::Normal => {}
                    TerraneCompletion::Return(value) => {
                        return TerraneCompletion::Return(value);
                    }
                    TerraneCompletion::Error(error) => {
                        return TerraneCompletion::Error(error);
                    }
                    TerraneCompletion::Break => return TerraneCompletion::Break,
                    TerraneCompletion::Continue => {
                        __terrane_generated_defect(
                            "non-continuing try produced continue",
                        )
                    }
                }
                TerraneCompletion::Normal
            }
                .await;
            match __terrane_finally_0 {
                TerraneCompletion::Normal => {}
                replacement => __terrane_completion_0 = replacement,
            }
            if __terrane_cancelled_0
                && matches!(&__terrane_completion_0, TerraneCompletion::Normal)
            {
                __terrane_finish_cancelled_finally(__terrane_finally_guard_0).await;
            }
            __terrane_finally_guard_0.finish();
            match __terrane_completion_0 {
                TerraneCompletion::Normal => {}
                TerraneCompletion::Return(value) => return value,
                TerraneCompletion::Error(error) => __terrane_uncaught(error),
                TerraneCompletion::Break | TerraneCompletion::Continue => {
                    __terrane_generated_defect("loop control escaped a non-loop try")
                }
            }
            return terrane_int_support::Int::from(7_i128);
        })
        .await
}
fn main() {
    __terrane_run(async move {
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_await(trial(true)).
            await)
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_await(trial(false)).
            await)
        );
    });
}
