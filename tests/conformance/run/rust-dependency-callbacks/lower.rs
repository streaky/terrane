// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
fn add_two(value: terrane_int_support::Int) -> terrane_int_support::Int {
    return &value + &terrane_int_support::Int::from(2_i128);
}
fn keep_string(value: String) -> String {
    return value;
}
async fn keep_string_async(value: String) -> String {
    return value;
}
async fn stay_pending(value: terrane_int_support::Int) -> terrane_int_support::Int {
    let result: terrane_int_support::Int;
    result = __terrane_traced(
        __terrane_await({
                let __terrane_future = pending_value(value.clone());
                async move {
                    __terrane_raised_err(
                        __terrane_future.await,
                        0 /* terrane-site: src/main.trn:20:24-20:44 */,
                    )
                }
            })
            .await,
        0 /* terrane-site: src/main.trn:20:24-20:44 */,
    );
    return result.clone();
}
async fn run_retained() -> terrane_int_support::Int {
    let __terrane_completion_0: TerraneCompletion<terrane_int_support::Int> = async {
        let __terrane_try_0: TerraneCompletion<terrane_int_support::Int> = async {
            return TerraneCompletion::Return(
                __terrane_traced_completion!(
                    __terrane_await({ let __terrane_future =
                    invoke_retained(std::sync::Arc::new(move | argument_0 :
                    terrane_int_support::Int | -> std::pin::Pin < Box < dyn Future <
                    Output = _ > + Send >> { Box::pin(stay_pending(argument_0)) }));
                    async move { __terrane_raised_err(__terrane_future. await,
                    1 /* terrane-site: src/main.trn:25:22-25:51 */) } }). await,
                    1 /* terrane-site: src/main.trn:25:22-25:51 */
                ),
            );
        }
            .await;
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
                    return TerraneCompletion::Return(
                        terrane_int_support::Int::from(0_i128),
                    );
                }
                if !__terrane_handled_0 {
                    return TerraneCompletion::Error(__terrane_error_0);
                }
            }
        }
        TerraneCompletion::Normal
    }
        .await;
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
fn render(label: String, enabled: bool) -> String {
    if enabled {
        return terrane_string_support::upper(&label);
    }
    return label;
}
fn borrowed_through_reference(value: &Renderable) -> String {
    return (&*value).borrowed("reference wrapper");
}
#[derive(Clone)]
pub struct ProjectedMessage {}
impl ProjectedMessage {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn render(&self, label: String) -> String {
        return terrane_string_support::upper(&label);
    }
}
impl RenderableProtocol for ProjectedMessage {
    fn clone_box(&self) -> Box<dyn RenderableProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn RenderableProtocol> {
        Box::new(self.clone())
    }
    fn borrowed(&self, label_: &str) -> String {
        <ProjectedMessage as terrane_render_witness::Renderable>::borrowed(
            &*self,
            label_,
        )
    }
    fn decorated(&self, label_: String) -> String {
        <ProjectedMessage as terrane_render_witness::Renderable>::decorated(
            &*self,
            label_,
        )
    }
    fn parsed(&self, text: String) -> Result<terrane_int_support::Int, TerraneError> {
        || -> Result<terrane_int_support::Int, crate::TerraneForeignError> {
            let __terrane_default = match <ProjectedMessage as terrane_render_witness::Renderable>::parsed(
                &*self,
                text,
            ) {
                Ok(value) => value,
                Err(error) => {
                    return Err(
                        crate::TerraneForeignError(
                            crate::TerraneError::custom_raised(
                                crate::TERRANE_DEPENDENCY_ERROR,
                                format!(
                                    "Rust dependency `terrane_render_witness::Renderable` member `parsed` failed: {error}"
                                ),
                                crate::TERRANE_NO_SITE,
                            ),
                        ),
                    );
                }
            };
            Ok(terrane_int_support::Int::from(i128::from(__terrane_default)))
        }()
            .map_err(|error| error.raised(crate::TERRANE_NO_SITE))
    }
    fn render(&self, label_: String) -> String {
        ProjectedMessage::render(&*self, label_)
    }
}
impl From<ProjectedMessage> for Renderable {
    fn from(value: ProjectedMessage) -> Self {
        Self(Box::new(value))
    }
}
impl terrane_render_witness::Renderable for ProjectedMessage {
    fn render(&self, label_: String) -> String {
        <ProjectedMessage>::render(&*self, label_)
    }
}
#[derive(Clone)]
pub struct ProjectedCounter {
    pub total: terrane_int_support::Int,
}
impl ProjectedCounter {
    pub fn terrane_construct() -> Self {
        Self {
            total: terrane_int_support::Int::from(0_i128),
        }
    }
    pub fn adjust(
        &mut self,
        delta: terrane_int_support::Int,
    ) -> terrane_int_support::Int {
        {
            let __terrane_value: terrane_int_support::Int = &self.total.clone() + &delta;
            self.total = __terrane_value;
        }
        return self.total.clone();
    }
    pub fn current(&self) -> terrane_int_support::Int {
        return self.total.clone();
    }
}
impl AdjustableProtocol for ProjectedCounter {
    fn clone_box(&self) -> Box<dyn AdjustableProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn AdjustableProtocol> {
        Box::new(self.clone())
    }
    fn adjust(&mut self, delta: terrane_int_support::Int) -> terrane_int_support::Int {
        ProjectedCounter::adjust(&mut *self, delta)
    }
    fn current(&self) -> terrane_int_support::Int {
        ProjectedCounter::current(&*self)
    }
}
impl From<ProjectedCounter> for Adjustable {
    fn from(value: ProjectedCounter) -> Self {
        Self(Box::new(value))
    }
}
impl terrane_callback_witness::Adjustable for ProjectedCounter {
    fn adjust(&mut self, delta: i64) -> i64 {
        {
            let callback_value = <ProjectedCounter>::adjust(
                &mut *self,
                terrane_int_support::Int::from(i128::from(delta)),
            );
            (|| Ok::<
                _,
                crate::TerraneForeignError,
            >(
                terrane_int_support::coerce::<i64>(&callback_value)
                    .map_err(|error| crate::TerraneForeignError(
                        crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
                    ))?,
            ))()
                .unwrap_or_else(|error| std::panic::resume_unwind(
                    std::boxed::Box::new(error.render()),
                ))
        }
    }
    fn current(&self) -> i64 {
        {
            let callback_value = <ProjectedCounter>::current(&*self);
            (|| Ok::<
                _,
                crate::TerraneForeignError,
            >(
                terrane_int_support::coerce::<i64>(&callback_value)
                    .map_err(|error| crate::TerraneForeignError(
                        crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
                    ))?,
            ))()
                .unwrap_or_else(|error| std::panic::resume_unwind(
                    std::boxed::Box::new(error.render()),
                ))
        }
    }
}
#[derive(Clone)]
pub struct ProjectedLocalCounter {
    pub total: terrane_int_support::Int,
}
impl ProjectedLocalCounter {
    pub fn terrane_construct() -> Self {
        Self {
            total: terrane_int_support::Int::from(0_i128),
        }
    }
    pub fn adjust(
        &mut self,
        delta: terrane_int_support::Int,
    ) -> terrane_int_support::Int {
        {
            let __terrane_value: terrane_int_support::Int = &self.total.clone() + &delta;
            self.total = __terrane_value;
        }
        return self.total.clone();
    }
    pub fn current(&self) -> terrane_int_support::Int {
        return self.total.clone();
    }
}
impl LocalAdjustableProtocol for ProjectedLocalCounter {
    fn clone_box(&self) -> Box<dyn LocalAdjustableProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn LocalAdjustableProtocol> {
        Box::new(self.clone())
    }
    fn adjust(&mut self, delta: terrane_int_support::Int) -> terrane_int_support::Int {
        ProjectedLocalCounter::adjust(&mut *self, delta)
    }
    fn current(&self) -> terrane_int_support::Int {
        ProjectedLocalCounter::current(&*self)
    }
}
impl From<ProjectedLocalCounter> for LocalAdjustable {
    fn from(value: ProjectedLocalCounter) -> Self {
        Self(Box::new(value))
    }
}
impl terrane_callback_witness::LocalAdjustable for ProjectedLocalCounter {
    fn adjust(&mut self, delta: i64) -> i64 {
        {
            let callback_value = <ProjectedLocalCounter>::adjust(
                &mut *self,
                terrane_int_support::Int::from(i128::from(delta)),
            );
            (|| Ok::<
                _,
                crate::TerraneForeignError,
            >(
                terrane_int_support::coerce::<i64>(&callback_value)
                    .map_err(|error| crate::TerraneForeignError(
                        crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
                    ))?,
            ))()
                .unwrap_or_else(|error| std::panic::resume_unwind(
                    std::boxed::Box::new(error.render()),
                ))
        }
    }
    fn current(&self) -> i64 {
        {
            let callback_value = <ProjectedLocalCounter>::current(&*self);
            (|| Ok::<
                _,
                crate::TerraneForeignError,
            >(
                terrane_int_support::coerce::<i64>(&callback_value)
                    .map_err(|error| crate::TerraneForeignError(
                        crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
                    ))?,
            ))()
                .unwrap_or_else(|error| std::panic::resume_unwind(
                    std::boxed::Box::new(error.render()),
                ))
        }
    }
}
pub struct DropAwareValue {
    pub token: DropToken,
}
impl DropAwareValue {
    pub fn terrane_construct() -> Self {
        Self {
            token: __terrane_raised(
                drop_token(),
                2 /* terrane-site: src/main.trn:63:24-63:40 */,
            ),
        }
    }
    pub fn label(&self) -> String {
        return String::from("drop-aware");
    }
    pub fn destruct(&mut self) {
        println!("{}", String::from("drop-aware-destruct"));
    }
}
impl terrane_callback_witness::DropAware for DropAwareValue {
    fn label(&self) -> String {
        <DropAwareValue>::label(&*self)
    }
}
impl Drop for DropAwareValue {
    fn drop(&mut self) {
        self.destruct();
    }
}
#[derive(Clone)]
pub struct ProjectedAsyncEntry {
    __terrane_lifetime: std::sync::Arc<()>,
}
impl ProjectedAsyncEntry {
    pub fn terrane_construct() -> Self {
        Self {
            __terrane_lifetime: std::sync::Arc::new(()),
        }
    }
    pub fn terrane_separate(&self) -> Self {
        let mut value = self.clone();
        value.__terrane_lifetime = std::sync::Arc::new(());
        value
    }
    pub async fn shared(&self) -> terrane_int_support::Int {
        let mut __terrane_finally_guard_1 = __terrane_finally_guard();
        let __terrane_maybe_completion_1: Option<
            TerraneCompletion<terrane_int_support::Int>,
        > = __terrane_cancel_operation(
                &__terrane_finally_guard_1,
                async {
                    let __terrane_try_1: TerraneCompletion<terrane_int_support::Int> = async {
                        let mut __terrane_finally_guard_2 = __terrane_finally_guard();
                        let __terrane_maybe_completion_2: Option<
                            TerraneCompletion<terrane_int_support::Int>,
                        > = __terrane_cancel_operation(
                                &__terrane_finally_guard_2,
                                async {
                                    let __terrane_try_2: TerraneCompletion<
                                        terrane_int_support::Int,
                                    > = async {
                                        return TerraneCompletion::Return(
                                            __terrane_traced_completion!(
                                                __terrane_await({ let __terrane_future =
                                                pending_value(terrane_int_support::Int::from(0_i128)); async
                                                move { __terrane_raised_err(__terrane_future. await,
                                                3 /* terrane-site: src/main.trn:75:30-75:46 */) } }).
                                                await, 3 /* terrane-site: src/main.trn:75:30-75:46 */
                                            ),
                                        );
                                    }
                                        .await;
                                    match __terrane_try_2 {
                                        TerraneCompletion::Return(value) => {
                                            return TerraneCompletion::Return(value);
                                        }
                                        TerraneCompletion::Break => return TerraneCompletion::Break,
                                        TerraneCompletion::Continue => {
                                            return TerraneCompletion::Continue;
                                        }
                                        TerraneCompletion::Normal => {}
                                        TerraneCompletion::Error(__terrane_error_2) => {
                                            let mut __terrane_handled_2 = false;
                                            if !__terrane_handled_2 {
                                                return TerraneCompletion::Error(__terrane_error_2);
                                            }
                                        }
                                    }
                                    TerraneCompletion::Normal
                                },
                            )
                            .await;
                        let __terrane_cancelled_2 = __terrane_maybe_completion_2
                            .is_none();
                        let mut __terrane_completion_2 = __terrane_maybe_completion_2
                            .unwrap_or(TerraneCompletion::Normal);
                        let __terrane_finally_2: TerraneCompletion<
                            terrane_int_support::Int,
                        > = (|| {
                            __terrane_raised_completion!(
                                record_async_entry_cleanup(), 4 /* terrane-site: src/main.trn:77:17-77:44 */
                            );
                            TerraneCompletion::Normal
                        })();
                        match __terrane_finally_2 {
                            TerraneCompletion::Normal => {}
                            replacement => __terrane_completion_2 = replacement,
                        }
                        if __terrane_cancelled_2
                            && matches!(
                                &__terrane_completion_2, TerraneCompletion::Normal
                            )
                        {
                            __terrane_finish_cancelled_finally(__terrane_finally_guard_2)
                                .await;
                        }
                        __terrane_finally_guard_2.finish();
                        match __terrane_completion_2 {
                            TerraneCompletion::Normal => {
                                __terrane_generated_defect(
                                    "non-fallthrough try completed normally",
                                )
                            }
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
                    }
                        .await;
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
                },
            )
            .await;
        let __terrane_cancelled_1 = __terrane_maybe_completion_1.is_none();
        let mut __terrane_completion_1 = __terrane_maybe_completion_1
            .unwrap_or(TerraneCompletion::Normal);
        let __terrane_finally_1: TerraneCompletion<terrane_int_support::Int> = (|| {
            __terrane_raised_completion!(
                record_async_entry_cleanup(), 5 /* terrane-site: src/main.trn:79:13-79:40 */
            );
            TerraneCompletion::Normal
        })();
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
    pub async fn __terrane_shared_async_shared(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
    ) -> terrane_int_support::Int {
        let mut __terrane_finally_guard_3 = __terrane_finally_guard();
        let __terrane_maybe_completion_3: Option<
            TerraneCompletion<terrane_int_support::Int>,
        > = __terrane_cancel_operation(
                &__terrane_finally_guard_3,
                async {
                    let __terrane_try_3: TerraneCompletion<terrane_int_support::Int> = async {
                        let mut __terrane_finally_guard_4 = __terrane_finally_guard();
                        let __terrane_maybe_completion_4: Option<
                            TerraneCompletion<terrane_int_support::Int>,
                        > = __terrane_cancel_operation(
                                &__terrane_finally_guard_4,
                                async {
                                    let __terrane_try_4: TerraneCompletion<
                                        terrane_int_support::Int,
                                    > = async {
                                        return TerraneCompletion::Return(
                                            __terrane_traced_completion!(
                                                __terrane_await({ let __terrane_future =
                                                pending_value(terrane_int_support::Int::from(0_i128)); async
                                                move { __terrane_raised_err(__terrane_future. await,
                                                3 /* terrane-site: src/main.trn:75:30-75:46 */) } }).
                                                await, 3 /* terrane-site: src/main.trn:75:30-75:46 */
                                            ),
                                        );
                                    }
                                        .await;
                                    match __terrane_try_4 {
                                        TerraneCompletion::Return(value) => {
                                            return TerraneCompletion::Return(value);
                                        }
                                        TerraneCompletion::Break => return TerraneCompletion::Break,
                                        TerraneCompletion::Continue => {
                                            return TerraneCompletion::Continue;
                                        }
                                        TerraneCompletion::Normal => {}
                                        TerraneCompletion::Error(__terrane_error_4) => {
                                            let mut __terrane_handled_4 = false;
                                            if !__terrane_handled_4 {
                                                return TerraneCompletion::Error(__terrane_error_4);
                                            }
                                        }
                                    }
                                    TerraneCompletion::Normal
                                },
                            )
                            .await;
                        let __terrane_cancelled_4 = __terrane_maybe_completion_4
                            .is_none();
                        let mut __terrane_completion_4 = __terrane_maybe_completion_4
                            .unwrap_or(TerraneCompletion::Normal);
                        let __terrane_finally_4: TerraneCompletion<
                            terrane_int_support::Int,
                        > = (|| {
                            __terrane_raised_completion!(
                                record_async_entry_cleanup(), 4 /* terrane-site: src/main.trn:77:17-77:44 */
                            );
                            TerraneCompletion::Normal
                        })();
                        match __terrane_finally_4 {
                            TerraneCompletion::Normal => {}
                            replacement => __terrane_completion_4 = replacement,
                        }
                        if __terrane_cancelled_4
                            && matches!(
                                &__terrane_completion_4, TerraneCompletion::Normal
                            )
                        {
                            __terrane_finish_cancelled_finally(__terrane_finally_guard_4)
                                .await;
                        }
                        __terrane_finally_guard_4.finish();
                        match __terrane_completion_4 {
                            TerraneCompletion::Normal => {
                                __terrane_generated_defect(
                                    "non-fallthrough try completed normally",
                                )
                            }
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
                    }
                        .await;
                    match __terrane_try_3 {
                        TerraneCompletion::Return(value) => {
                            return TerraneCompletion::Return(value);
                        }
                        TerraneCompletion::Break => return TerraneCompletion::Break,
                        TerraneCompletion::Continue => return TerraneCompletion::Continue,
                        TerraneCompletion::Normal => {}
                        TerraneCompletion::Error(__terrane_error_3) => {
                            let mut __terrane_handled_3 = false;
                            if !__terrane_handled_3 {
                                return TerraneCompletion::Error(__terrane_error_3);
                            }
                        }
                    }
                    TerraneCompletion::Normal
                },
            )
            .await;
        let __terrane_cancelled_3 = __terrane_maybe_completion_3.is_none();
        let mut __terrane_completion_3 = __terrane_maybe_completion_3
            .unwrap_or(TerraneCompletion::Normal);
        let __terrane_finally_3: TerraneCompletion<terrane_int_support::Int> = (|| {
            __terrane_raised_completion!(
                record_async_entry_cleanup(), 5 /* terrane-site: src/main.trn:79:13-79:40 */
            );
            TerraneCompletion::Normal
        })();
        match __terrane_finally_3 {
            TerraneCompletion::Normal => {}
            replacement => __terrane_completion_3 = replacement,
        }
        if __terrane_cancelled_3
            && matches!(&__terrane_completion_3, TerraneCompletion::Normal)
        {
            __terrane_finish_cancelled_finally(__terrane_finally_guard_3).await;
        }
        __terrane_finally_guard_3.finish();
        match __terrane_completion_3 {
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
    pub async fn mutable(&mut self) -> terrane_int_support::Int {
        let mut __terrane_finally_guard_5 = __terrane_finally_guard();
        let __terrane_maybe_completion_5: Option<
            TerraneCompletion<terrane_int_support::Int>,
        > = __terrane_cancel_operation(
                &__terrane_finally_guard_5,
                async {
                    let __terrane_try_5: TerraneCompletion<terrane_int_support::Int> = async {
                        let mut __terrane_finally_guard_6 = __terrane_finally_guard();
                        let __terrane_maybe_completion_6: Option<
                            TerraneCompletion<terrane_int_support::Int>,
                        > = __terrane_cancel_operation(
                                &__terrane_finally_guard_6,
                                async {
                                    let __terrane_try_6: TerraneCompletion<
                                        terrane_int_support::Int,
                                    > = async {
                                        return TerraneCompletion::Return(
                                            __terrane_traced_completion!(
                                                __terrane_await({ let __terrane_future =
                                                pending_value(terrane_int_support::Int::from(0_i128)); async
                                                move { __terrane_raised_err(__terrane_future. await,
                                                6 /* terrane-site: src/main.trn:84:30-84:46 */) } }).
                                                await, 6 /* terrane-site: src/main.trn:84:30-84:46 */
                                            ),
                                        );
                                    }
                                        .await;
                                    match __terrane_try_6 {
                                        TerraneCompletion::Return(value) => {
                                            return TerraneCompletion::Return(value);
                                        }
                                        TerraneCompletion::Break => return TerraneCompletion::Break,
                                        TerraneCompletion::Continue => {
                                            return TerraneCompletion::Continue;
                                        }
                                        TerraneCompletion::Normal => {}
                                        TerraneCompletion::Error(__terrane_error_6) => {
                                            let mut __terrane_handled_6 = false;
                                            if !__terrane_handled_6 {
                                                return TerraneCompletion::Error(__terrane_error_6);
                                            }
                                        }
                                    }
                                    TerraneCompletion::Normal
                                },
                            )
                            .await;
                        let __terrane_cancelled_6 = __terrane_maybe_completion_6
                            .is_none();
                        let mut __terrane_completion_6 = __terrane_maybe_completion_6
                            .unwrap_or(TerraneCompletion::Normal);
                        let __terrane_finally_6: TerraneCompletion<
                            terrane_int_support::Int,
                        > = (|| {
                            __terrane_raised_completion!(
                                record_async_entry_cleanup(), 7 /* terrane-site: src/main.trn:86:17-86:44 */
                            );
                            TerraneCompletion::Normal
                        })();
                        match __terrane_finally_6 {
                            TerraneCompletion::Normal => {}
                            replacement => __terrane_completion_6 = replacement,
                        }
                        if __terrane_cancelled_6
                            && matches!(
                                &__terrane_completion_6, TerraneCompletion::Normal
                            )
                        {
                            __terrane_finish_cancelled_finally(__terrane_finally_guard_6)
                                .await;
                        }
                        __terrane_finally_guard_6.finish();
                        match __terrane_completion_6 {
                            TerraneCompletion::Normal => {
                                __terrane_generated_defect(
                                    "non-fallthrough try completed normally",
                                )
                            }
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
                    }
                        .await;
                    match __terrane_try_5 {
                        TerraneCompletion::Return(value) => {
                            return TerraneCompletion::Return(value);
                        }
                        TerraneCompletion::Break => return TerraneCompletion::Break,
                        TerraneCompletion::Continue => return TerraneCompletion::Continue,
                        TerraneCompletion::Normal => {}
                        TerraneCompletion::Error(__terrane_error_5) => {
                            let mut __terrane_handled_5 = false;
                            if !__terrane_handled_5 {
                                return TerraneCompletion::Error(__terrane_error_5);
                            }
                        }
                    }
                    TerraneCompletion::Normal
                },
            )
            .await;
        let __terrane_cancelled_5 = __terrane_maybe_completion_5.is_none();
        let mut __terrane_completion_5 = __terrane_maybe_completion_5
            .unwrap_or(TerraneCompletion::Normal);
        let __terrane_finally_5: TerraneCompletion<terrane_int_support::Int> = (|| {
            __terrane_raised_completion!(
                record_async_entry_cleanup(), 8 /* terrane-site: src/main.trn:88:13-88:40 */
            );
            TerraneCompletion::Normal
        })();
        match __terrane_finally_5 {
            TerraneCompletion::Normal => {}
            replacement => __terrane_completion_5 = replacement,
        }
        if __terrane_cancelled_5
            && matches!(&__terrane_completion_5, TerraneCompletion::Normal)
        {
            __terrane_finish_cancelled_finally(__terrane_finally_guard_5).await;
        }
        __terrane_finally_guard_5.finish();
        match __terrane_completion_5 {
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
    pub async fn __terrane_shared_async_mutable(
        __terrane_shared_handle: impl TerraneSharedHandle<Self> + Clone,
    ) -> terrane_int_support::Int {
        let mut __terrane_finally_guard_7 = __terrane_finally_guard();
        let __terrane_maybe_completion_7: Option<
            TerraneCompletion<terrane_int_support::Int>,
        > = __terrane_cancel_operation(
                &__terrane_finally_guard_7,
                async {
                    let __terrane_try_7: TerraneCompletion<terrane_int_support::Int> = async {
                        let mut __terrane_finally_guard_8 = __terrane_finally_guard();
                        let __terrane_maybe_completion_8: Option<
                            TerraneCompletion<terrane_int_support::Int>,
                        > = __terrane_cancel_operation(
                                &__terrane_finally_guard_8,
                                async {
                                    let __terrane_try_8: TerraneCompletion<
                                        terrane_int_support::Int,
                                    > = async {
                                        return TerraneCompletion::Return(
                                            __terrane_traced_completion!(
                                                __terrane_await({ let __terrane_future =
                                                pending_value(terrane_int_support::Int::from(0_i128)); async
                                                move { __terrane_raised_err(__terrane_future. await,
                                                6 /* terrane-site: src/main.trn:84:30-84:46 */) } }).
                                                await, 6 /* terrane-site: src/main.trn:84:30-84:46 */
                                            ),
                                        );
                                    }
                                        .await;
                                    match __terrane_try_8 {
                                        TerraneCompletion::Return(value) => {
                                            return TerraneCompletion::Return(value);
                                        }
                                        TerraneCompletion::Break => return TerraneCompletion::Break,
                                        TerraneCompletion::Continue => {
                                            return TerraneCompletion::Continue;
                                        }
                                        TerraneCompletion::Normal => {}
                                        TerraneCompletion::Error(__terrane_error_8) => {
                                            let mut __terrane_handled_8 = false;
                                            if !__terrane_handled_8 {
                                                return TerraneCompletion::Error(__terrane_error_8);
                                            }
                                        }
                                    }
                                    TerraneCompletion::Normal
                                },
                            )
                            .await;
                        let __terrane_cancelled_8 = __terrane_maybe_completion_8
                            .is_none();
                        let mut __terrane_completion_8 = __terrane_maybe_completion_8
                            .unwrap_or(TerraneCompletion::Normal);
                        let __terrane_finally_8: TerraneCompletion<
                            terrane_int_support::Int,
                        > = (|| {
                            __terrane_raised_completion!(
                                record_async_entry_cleanup(), 7 /* terrane-site: src/main.trn:86:17-86:44 */
                            );
                            TerraneCompletion::Normal
                        })();
                        match __terrane_finally_8 {
                            TerraneCompletion::Normal => {}
                            replacement => __terrane_completion_8 = replacement,
                        }
                        if __terrane_cancelled_8
                            && matches!(
                                &__terrane_completion_8, TerraneCompletion::Normal
                            )
                        {
                            __terrane_finish_cancelled_finally(__terrane_finally_guard_8)
                                .await;
                        }
                        __terrane_finally_guard_8.finish();
                        match __terrane_completion_8 {
                            TerraneCompletion::Normal => {
                                __terrane_generated_defect(
                                    "non-fallthrough try completed normally",
                                )
                            }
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
                    }
                        .await;
                    match __terrane_try_7 {
                        TerraneCompletion::Return(value) => {
                            return TerraneCompletion::Return(value);
                        }
                        TerraneCompletion::Break => return TerraneCompletion::Break,
                        TerraneCompletion::Continue => return TerraneCompletion::Continue,
                        TerraneCompletion::Normal => {}
                        TerraneCompletion::Error(__terrane_error_7) => {
                            let mut __terrane_handled_7 = false;
                            if !__terrane_handled_7 {
                                return TerraneCompletion::Error(__terrane_error_7);
                            }
                        }
                    }
                    TerraneCompletion::Normal
                },
            )
            .await;
        let __terrane_cancelled_7 = __terrane_maybe_completion_7.is_none();
        let mut __terrane_completion_7 = __terrane_maybe_completion_7
            .unwrap_or(TerraneCompletion::Normal);
        let __terrane_finally_7: TerraneCompletion<terrane_int_support::Int> = (|| {
            __terrane_raised_completion!(
                record_async_entry_cleanup(), 8 /* terrane-site: src/main.trn:88:13-88:40 */
            );
            TerraneCompletion::Normal
        })();
        match __terrane_finally_7 {
            TerraneCompletion::Normal => {}
            replacement => __terrane_completion_7 = replacement,
        }
        if __terrane_cancelled_7
            && matches!(&__terrane_completion_7, TerraneCompletion::Normal)
        {
            __terrane_finish_cancelled_finally(__terrane_finally_guard_7).await;
        }
        __terrane_finally_guard_7.finish();
        match __terrane_completion_7 {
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
    pub async fn consuming(self) -> terrane_int_support::Int {
        let mut __terrane_finally_guard_9 = __terrane_finally_guard();
        let __terrane_maybe_completion_9: Option<
            TerraneCompletion<terrane_int_support::Int>,
        > = __terrane_cancel_operation(
                &__terrane_finally_guard_9,
                async {
                    let __terrane_try_9: TerraneCompletion<terrane_int_support::Int> = async {
                        let mut __terrane_finally_guard_10 = __terrane_finally_guard();
                        let __terrane_maybe_completion_10: Option<
                            TerraneCompletion<terrane_int_support::Int>,
                        > = __terrane_cancel_operation(
                                &__terrane_finally_guard_10,
                                async {
                                    let __terrane_try_10: TerraneCompletion<
                                        terrane_int_support::Int,
                                    > = async {
                                        return TerraneCompletion::Return(
                                            __terrane_traced_completion!(
                                                __terrane_await({ let __terrane_future =
                                                pending_value(terrane_int_support::Int::from(0_i128)); async
                                                move { __terrane_raised_err(__terrane_future. await,
                                                9 /* terrane-site: src/main.trn:93:30-93:46 */) } }).
                                                await, 9 /* terrane-site: src/main.trn:93:30-93:46 */
                                            ),
                                        );
                                    }
                                        .await;
                                    match __terrane_try_10 {
                                        TerraneCompletion::Return(value) => {
                                            return TerraneCompletion::Return(value);
                                        }
                                        TerraneCompletion::Break => return TerraneCompletion::Break,
                                        TerraneCompletion::Continue => {
                                            return TerraneCompletion::Continue;
                                        }
                                        TerraneCompletion::Normal => {}
                                        TerraneCompletion::Error(__terrane_error_10) => {
                                            let mut __terrane_handled_10 = false;
                                            if !__terrane_handled_10 {
                                                return TerraneCompletion::Error(__terrane_error_10);
                                            }
                                        }
                                    }
                                    TerraneCompletion::Normal
                                },
                            )
                            .await;
                        let __terrane_cancelled_10 = __terrane_maybe_completion_10
                            .is_none();
                        let mut __terrane_completion_10 = __terrane_maybe_completion_10
                            .unwrap_or(TerraneCompletion::Normal);
                        let __terrane_finally_10: TerraneCompletion<
                            terrane_int_support::Int,
                        > = (|| {
                            __terrane_raised_completion!(
                                record_async_entry_cleanup(), 10 /* terrane-site: src/main.trn:95:17-95:44 */
                            );
                            TerraneCompletion::Normal
                        })();
                        match __terrane_finally_10 {
                            TerraneCompletion::Normal => {}
                            replacement => __terrane_completion_10 = replacement,
                        }
                        if __terrane_cancelled_10
                            && matches!(
                                &__terrane_completion_10, TerraneCompletion::Normal
                            )
                        {
                            __terrane_finish_cancelled_finally(
                                    __terrane_finally_guard_10,
                                )
                                .await;
                        }
                        __terrane_finally_guard_10.finish();
                        match __terrane_completion_10 {
                            TerraneCompletion::Normal => {
                                __terrane_generated_defect(
                                    "non-fallthrough try completed normally",
                                )
                            }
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
                    }
                        .await;
                    match __terrane_try_9 {
                        TerraneCompletion::Return(value) => {
                            return TerraneCompletion::Return(value);
                        }
                        TerraneCompletion::Break => return TerraneCompletion::Break,
                        TerraneCompletion::Continue => return TerraneCompletion::Continue,
                        TerraneCompletion::Normal => {}
                        TerraneCompletion::Error(__terrane_error_9) => {
                            let mut __terrane_handled_9 = false;
                            if !__terrane_handled_9 {
                                return TerraneCompletion::Error(__terrane_error_9);
                            }
                        }
                    }
                    TerraneCompletion::Normal
                },
            )
            .await;
        let __terrane_cancelled_9 = __terrane_maybe_completion_9.is_none();
        let mut __terrane_completion_9 = __terrane_maybe_completion_9
            .unwrap_or(TerraneCompletion::Normal);
        let __terrane_finally_9: TerraneCompletion<terrane_int_support::Int> = (|| {
            __terrane_raised_completion!(
                record_async_entry_cleanup(), 11 /* terrane-site: src/main.trn:97:13-97:40 */
            );
            TerraneCompletion::Normal
        })();
        match __terrane_finally_9 {
            TerraneCompletion::Normal => {}
            replacement => __terrane_completion_9 = replacement,
        }
        if __terrane_cancelled_9
            && matches!(&__terrane_completion_9, TerraneCompletion::Normal)
        {
            __terrane_finish_cancelled_finally(__terrane_finally_guard_9).await;
        }
        __terrane_finally_guard_9.finish();
        match __terrane_completion_9 {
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
    pub fn destruct(&mut self) {
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&__terrane_raised(async_entry_cleanup_count(),
            12 /* terrane-site: src/main.trn:100:17-100:43 */))
        );
    }
}
impl AsyncEntryProtocol for ProjectedAsyncEntry {
    fn __terrane_callback_snapshot(&self) -> Box<dyn AsyncEntryProtocol> {
        Box::new(self.clone())
    }
    fn consuming(
        self: Box<Self>,
    ) -> std::pin::Pin<
        Box<dyn Future<Output = terrane_int_support::Int> + Send + 'static>,
    > {
        Box::pin(async move { ProjectedAsyncEntry::consuming(*self).await })
    }
    fn mutable(
        &mut self,
    ) -> std::pin::Pin<Box<dyn Future<Output = terrane_int_support::Int> + Send + '_>> {
        Box::pin(async move { ProjectedAsyncEntry::mutable(&mut *self).await })
    }
    fn shared(
        &self,
    ) -> std::pin::Pin<Box<dyn Future<Output = terrane_int_support::Int> + Send + '_>> {
        Box::pin(async move { ProjectedAsyncEntry::shared(&*self).await })
    }
}
impl From<ProjectedAsyncEntry> for AsyncEntry {
    fn from(value: ProjectedAsyncEntry) -> Self {
        Self(Box::new(value))
    }
}
impl terrane_callback_witness::AsyncEntry for ProjectedAsyncEntry {
    async fn shared(&self) -> i64 {
        {
            let callback_value = {
                let __terrane_receiver = self.clone();
                __terrane_projected_async_entry(async move {
                        <ProjectedAsyncEntry>::shared(&__terrane_receiver).await
                    })
                    .await
            };
            (|| Ok::<
                _,
                crate::TerraneForeignError,
            >(
                terrane_int_support::coerce::<i64>(&callback_value)
                    .map_err(|error| crate::TerraneForeignError(
                        crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
                    ))?,
            ))()
                .unwrap_or_else(|error| std::panic::resume_unwind(
                    std::boxed::Box::new(error.render()),
                ))
        }
    }
    async fn mutable(&mut self) -> i64 {
        {
            let callback_value = {
                let mut __terrane_receiver = self.clone();
                let (__terrane_output, __terrane_receiver) = __terrane_projected_async_entry(async move {
                        let __terrane_output = <ProjectedAsyncEntry>::mutable(
                                &mut __terrane_receiver,
                            )
                            .await;
                        (__terrane_output, __terrane_receiver)
                    })
                    .await;
                *self = __terrane_receiver;
                __terrane_output
            };
            (|| Ok::<
                _,
                crate::TerraneForeignError,
            >(
                terrane_int_support::coerce::<i64>(&callback_value)
                    .map_err(|error| crate::TerraneForeignError(
                        crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
                    ))?,
            ))()
                .unwrap_or_else(|error| std::panic::resume_unwind(
                    std::boxed::Box::new(error.render()),
                ))
        }
    }
    async fn consuming(self) -> i64 {
        {
            let callback_value = __terrane_projected_async_entry(async move {
                    <ProjectedAsyncEntry>::consuming(self).await
                })
                .await;
            (|| Ok::<
                _,
                crate::TerraneForeignError,
            >(
                terrane_int_support::coerce::<i64>(&callback_value)
                    .map_err(|error| crate::TerraneForeignError(
                        crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
                    ))?,
            ))()
                .unwrap_or_else(|error| std::panic::resume_unwind(
                    std::boxed::Box::new(error.render()),
                ))
        }
    }
}
impl Drop for ProjectedAsyncEntry {
    fn drop(&mut self) {
        if std::sync::Arc::strong_count(&self.__terrane_lifetime) != 1 {
            return;
        }
        self.destruct();
    }
}
#[derive(Clone)]
pub struct ProjectedCounterHolder {
    pub inner: ProjectedCounter,
}
impl ProjectedCounterHolder {
    pub fn terrane_construct() -> Self {
        Self {
            inner: ProjectedCounter::terrane_construct(),
        }
    }
}
fn main() {
    __terrane_run(async move {
        let mut failure: Option<TerraneError> = None;
        let mut detail: Option<String> = None;
        let changed: String;
        let offset: i64;
        let add_offset: std::sync::Arc<
            dyn Fn(
                terrane_int_support::Int,
            ) -> std::pin::Pin<
                    Box<dyn Future<Output = terrane_int_support::Int> + Send>,
                > + Send + Sync,
        >;
        let concurrent: terrane_int_support::Int;
        let callback_registry: Registrar;
        let retained_scope: TerraneTaskScope;
        let retained_child: TerraneScopedTask<terrane_int_support::Int>;
        let active: bool;
        let retained_outcome: TerraneTaskOutcome<terrane_int_support::Int>;
        let message: ProjectedMessage;
        let interface_message: Renderable;
        let impl_message: ProjectedMessage;
        let mut counter: ProjectedCounter;
        let mut overflow_counter: ProjectedCounter;
        let mut failure_2: Option<TerraneError> = None;
        let mut holder: ProjectedCounterHolder;
        let mut retained_counter: terrane_callback_witness::AdjustableOwner;
        let boxed_counter: ProjectedCounter;
        let mut boxed_owner: AdjustableOwner;
        let erased_boxed: Adjustable;
        let mut erased_owner: AdjustableOwner;
        let mut local_owner: terrane_callback_witness::LocalAdjustableOwner;
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = terrane_int_support::Int::from(40_i128); let __terrane_conversion_input_1 =
            std::sync::Arc::new(add_two);
            __terrane_raised(apply_shared(__terrane_conversion_input_0,
            __terrane_conversion_input_1), 13 /* terrane-site: src/main.trn:106:13-106:38 */) })
        );
        let __terrane_completion_11: TerraneCompletion<()> = (|| {
            let __terrane_try_11: TerraneCompletion<()> = (|| {
                println!(
                    "{}", terrane_scalar_support::scalar_text(&{ let
                    __terrane_conversion_input_0 =
                    terrane_int_support::Int::from(9223372036854775807_i128); let
                    __terrane_conversion_input_1 = std::sync::Arc::new(add_two);
                    __terrane_raised_completion!(apply_shared(__terrane_conversion_input_0,
                    __terrane_conversion_input_1), 14 /* terrane-site: src/main.trn:108:17-108:59 */) })
                );
                TerraneCompletion::Normal
            })();
            match __terrane_try_11 {
                TerraneCompletion::Return(value) => {
                    return TerraneCompletion::Return(value);
                }
                TerraneCompletion::Break => return TerraneCompletion::Break,
                TerraneCompletion::Continue => return TerraneCompletion::Continue,
                TerraneCompletion::Normal => {}
                TerraneCompletion::Error(__terrane_error_11) => {
                    let mut __terrane_handled_11 = false;
                    if !__terrane_handled_11
                        && __terrane_error_11.kind
                            == TerraneErrorKind::Custom(DescriptorId(1))
                    {
                        __terrane_handled_11 = true;
                        let _ = failure.insert(__terrane_error_11.clone());
                        let _ = detail
                            .insert(
                                failure
                                    .as_ref()
                                    .expect("flow-proven available binding")
                                    .message()
                                    .to_owned(),
                            );
                        println!(
                            "{}{}", String::from("callback overflow: "),
                            terrane_scalar_support::scalar_text(&{ let
                            __terrane_string_argument_0 = "integer-conversion-overflow";
                            detail.as_ref().expect("flow-proven available binding")
                            .contains(std::convert::AsRef:: < str >
                            ::as_ref(&__terrane_string_argument_0)) })
                        );
                    }
                    if !__terrane_handled_11 {
                        return TerraneCompletion::Error(__terrane_error_11);
                    }
                }
            }
            TerraneCompletion::Normal
        })();
        match __terrane_completion_11 {
            TerraneCompletion::Normal => {}
            TerraneCompletion::Return(value) => return value,
            TerraneCompletion::Error(error) => __terrane_uncaught(error),
            TerraneCompletion::Break | TerraneCompletion::Continue => {
                __terrane_generated_defect("loop control escaped a non-loop try")
            }
        }
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = terrane_int_support::Int::from(10_i128); let __terrane_conversion_input_1 =
            TerraneMutableCallable::new(move | (argument_0,) :
            (terrane_int_support::Int,) | add_two(argument_0));
            __terrane_raised(apply_mutable(__terrane_conversion_input_0,
            __terrane_conversion_input_1), 15 /* terrane-site: src/main.trn:112:13-112:39 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = String::from("HELLO"); let __terrane_conversion_input_1 =
            TerraneConsumingCallable::new(move | (argument_0,) : (String,) |
            keep_string(argument_0));
            __terrane_raised(apply_once(__terrane_conversion_input_0,
            __terrane_conversion_input_1), 16 /* terrane-site: src/main.trn:113:13-113:45 */) })
        );
        changed = __terrane_traced(
            __terrane_await({
                    let __terrane_future = apply_async(
                        String::from("hello"),
                        std::sync::Arc::new(move |
                            argument_0: String,
                        | -> std::pin::Pin<Box<dyn Future<Output = _> + Send>> {
                            Box::pin(keep_string_async(argument_0))
                        }),
                    );
                    async move {
                        __terrane_raised_err(
                            __terrane_future.await,
                            17 /* terrane-site: src/main.trn:114:28-114:67 */,
                        )
                    }
                })
                .await,
            17 /* terrane-site: src/main.trn:114:28-114:67 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&changed));
        offset = 10;
        add_offset = {
            let offset = offset.clone();
            std::sync::Arc::new(move |
                value: terrane_int_support::Int,
            | -> std::pin::Pin<
                Box<dyn Future<Output = terrane_int_support::Int> + Send>,
            > {
                let offset = offset.clone();
                Box::pin(async move {
                    return &value + &terrane_int_support::Int::from(offset as i128);
                })
            })
        };
        concurrent = __terrane_traced(
            __terrane_await({
                    let __terrane_future = apply_async_concurrently(
                        terrane_int_support::Int::from(20_i128),
                        add_offset.clone(),
                    );
                    async move {
                        __terrane_raised_err(
                            __terrane_future.await,
                            18 /* terrane-site: src/main.trn:119:28-119:68 */,
                        )
                    }
                })
                .await,
            18 /* terrane-site: src/main.trn:119:28-119:68 */,
        );
        println!("{}", terrane_scalar_support::scalar_text(&concurrent));
        callback_registry = __terrane_raised(
            registrar(),
            19 /* terrane-site: src/main.trn:121:25-121:35 */,
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = terrane_int_support::Int::from(5_i128); let
            __terrane_checked_native_input_0 = __terrane_raised(| | -> Result < _, crate
            ::TerraneForeignError > { Ok(terrane_int_support::coerce:: < i64 >
            (&__terrane_conversion_input_0).map_err(| error | crate
            ::TerraneForeignError(crate ::TerraneRaised::raised(error, crate
            ::TERRANE_NO_SITE))) ?) } (), 20 /* terrane-site: src/main.trn:122:38-122:39 */); __terrane_raised(| | -> Result < _, crate
            ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((&callback_registry)
            .apply(__terrane_checked_native_input_0, { let callback = add_two; move |
            callback_argument_0 : i64 | { { let callback_value =
            callback(terrane_int_support::Int::from(i128::from(callback_argument_0))); (|
            | Ok:: < _, crate ::TerraneForeignError > (terrane_int_support::coerce:: <
            i64 > (&callback_value).map_err(| error | crate ::TerraneForeignError(crate
            ::TerraneRaised::raised(error, crate ::TERRANE_NO_SITE))) ?)) ()
            .unwrap_or_else(| error |
            std::panic::resume_unwind(std::boxed::Box::new(error.render()))) } } })) }))
            { Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-callback-witness",
            "terrane_callback_witness::Registrar::apply")) }; Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) }
            } (), 21 /* terrane-site: src/main.trn:122:13-122:48 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = String::from("dissimilar"); let __terrane_conversion_input_1 = true; let
            __terrane_conversion_input_2 = std::sync::Arc::new(render);
            __terrane_raised(dispatch(__terrane_conversion_input_0,
            __terrane_conversion_input_1, __terrane_conversion_input_2),
            22 /* terrane-site: src/main.trn:124:13-124:49 */) })
        );
        retained_scope = TerraneTaskScope::new(None);
        retained_child = {
            let __terrane_scope = retained_scope.clone();
            let __terrane_cancel = __terrane_scope.cancellation();
            let __terrane_deadline = __terrane_scope.deadline;
            TerraneScopedTask::spawn(async move {
                match __terrane_cancellable(
                        std::sync::Arc::new(move || -> std::pin::Pin<
                            Box<dyn Future<Output = _> + Send>,
                        > { Box::pin(run_retained()) })(),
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
        active = __terrane_traced(
            __terrane_await({
                    let __terrane_future = wait_until_retained_invocation_active();
                    async move {
                        __terrane_raised_err(
                            __terrane_future.await,
                            23 /* terrane-site: src/main.trn:127:25-127:63 */,
                        )
                    }
                })
                .await,
            23 /* terrane-site: src/main.trn:127:25-127:63 */,
        );
        retained_scope.cancel();
        retained_outcome = __terrane_await(retained_scope.join(retained_child)).await;
        println!(
            "{}{}{}", terrane_scalar_support::scalar_text(&active),
            terrane_scalar_support::scalar_text(&retained_outcome.cancelled),
            terrane_scalar_support::scalar_text(&__terrane_raised(active_retained_invocations(),
            24 /* terrane-site: src/main.trn:130:49-130:77 */))
        );
        message = ProjectedMessage::terrane_construct();
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1
            = String::from("interface"); __terrane_raised(| | -> Result < _, crate
            ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > {
            Ok(terrane_render_witness::render_value(&message,
            __terrane_conversion_input_1)) })) { Ok(result) => result ?, Err(payload) =>
            return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-render-witness", "terrane_render_witness::render_value")) }; Ok:: <
            _, crate ::TerraneForeignError > (value) } } (), 25 /* terrane-site: src/main.trn:132:13-132:47 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1
            = String::from("default"); __terrane_raised(| | -> Result < _, crate
            ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > {
            Ok(terrane_render_witness::render_decorated(&message,
            __terrane_conversion_input_1)) })) { Ok(result) => result ?, Err(payload) =>
            return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-render-witness", "terrane_render_witness::render_decorated")) };
            Ok:: < _, crate ::TerraneForeignError > (value) } } (),
            26 /* terrane-site: src/main.trn:133:13-133:49 */) })
        );
        interface_message = <Renderable>::from(message);
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = String::from("provided"); (&interface_message)
            .decorated(__terrane_conversion_input_0) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&(&interface_message)
            .borrowed("borrowed"))
        );
        println!(
            "{}",
            terrane_scalar_support::scalar_text(&borrowed_through_reference(&interface_message))
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = String::from("7"); __terrane_traced((&interface_message)
            .parsed(__terrane_conversion_input_0), 27 /* terrane-site: src/main.trn:138:13-138:42 */) })
        );
        impl_message = ProjectedMessage::terrane_construct();
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1
            = String::from("opaque"); __terrane_raised(| | -> Result < _, crate
            ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > {
            Ok(terrane_render_witness::render_impl(&impl_message,
            __terrane_conversion_input_1)) })) { Ok(result) => result ?, Err(payload) =>
            return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-render-witness", "terrane_render_witness::render_impl")) }; Ok:: <
            _, crate ::TerraneForeignError > (value) } } (), 28 /* terrane-site: src/main.trn:140:13-140:48 */) })
        );
        counter = ProjectedCounter::terrane_construct();
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1
            = terrane_int_support::Int::from(7_i128); let
            __terrane_checked_native_input_1 = __terrane_raised(| | -> Result < _, crate
            ::TerraneForeignError > { Ok(terrane_int_support::coerce:: < i64 >
            (&__terrane_conversion_input_1).map_err(| error | crate
            ::TerraneForeignError(crate ::TerraneRaised::raised(error, crate
            ::TERRANE_NO_SITE))) ?) } (), 29 /* terrane-site: src/main.trn:142:36-142:37 */); __terrane_raised(| | -> Result < _, crate
            ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > {
            Ok(terrane_callback_witness::adjust_value(&mut counter,
            __terrane_checked_native_input_1)) })) { Ok(result) => result ?, Err(payload)
            => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-callback-witness", "terrane_callback_witness::adjust_value")) };
            Ok:: < _, crate ::TerraneForeignError >
            (terrane_int_support::Int::from(i128::from(value))) } } (),
            30 /* terrane-site: src/main.trn:142:13-142:37 */) })
        );
        overflow_counter = ProjectedCounter::terrane_construct();
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1
            = terrane_int_support::Int::from(9223372036854775807_i128); let
            __terrane_checked_native_input_1 = __terrane_raised(| | -> Result < _, crate
            ::TerraneForeignError > { Ok(terrane_int_support::coerce:: < i64 >
            (&__terrane_conversion_input_1).map_err(| error | crate
            ::TerraneForeignError(crate ::TerraneRaised::raised(error, crate
            ::TERRANE_NO_SITE))) ?) } (), 31 /* terrane-site: src/main.trn:144:45-144:64 */); __terrane_raised(| | -> Result < _, crate
            ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > {
            Ok(terrane_callback_witness::adjust_value(&mut overflow_counter,
            __terrane_checked_native_input_1)) })) { Ok(result) => result ?, Err(payload)
            => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-callback-witness", "terrane_callback_witness::adjust_value")) };
            Ok:: < _, crate ::TerraneForeignError >
            (terrane_int_support::Int::from(i128::from(value))) } } (),
            32 /* terrane-site: src/main.trn:144:13-144:64 */) })
        );
        let __terrane_completion_12: TerraneCompletion<()> = (|| {
            let __terrane_try_12: TerraneCompletion<()> = (|| {
                println!(
                    "{}", terrane_scalar_support::scalar_text(&{ let
                    __terrane_conversion_input_1 =
                    terrane_int_support::Int::from(1_i128); let
                    __terrane_checked_native_input_1 = __terrane_raised_completion!(| |
                    -> Result < _, crate ::TerraneForeignError > {
                    Ok(terrane_int_support::coerce:: < i64 >
                    (&__terrane_conversion_input_1).map_err(| error | crate
                    ::TerraneForeignError(crate ::TerraneRaised::raised(error, crate
                    ::TERRANE_NO_SITE))) ?) } (), 33 /* terrane-site: src/main.trn:146:49-146:50 */); __terrane_raised_completion!(| | ->
                    Result < _, crate ::TerraneForeignError > { { let value = match
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result <
                    _, crate ::TerraneForeignError > {
                    Ok(terrane_callback_witness::adjust_value(&mut overflow_counter,
                    __terrane_checked_native_input_1)) })) { Ok(result) => result ?,
                    Err(payload) => return Err(crate
                    ::__terrane_dependency_panic(payload, "terrane-callback-witness",
                    "terrane_callback_witness::adjust_value")) }; Ok:: < _, crate
                    ::TerraneForeignError >
                    (terrane_int_support::Int::from(i128::from(value))) } } (),
                    34 /* terrane-site: src/main.trn:146:17-146:50 */) })
                );
                TerraneCompletion::Normal
            })();
            match __terrane_try_12 {
                TerraneCompletion::Return(value) => {
                    return TerraneCompletion::Return(value);
                }
                TerraneCompletion::Break => return TerraneCompletion::Break,
                TerraneCompletion::Continue => return TerraneCompletion::Continue,
                TerraneCompletion::Normal => {}
                TerraneCompletion::Error(__terrane_error_12) => {
                    let mut __terrane_handled_12 = false;
                    if !__terrane_handled_12
                        && __terrane_error_12.kind
                            == TerraneErrorKind::Custom(DescriptorId(1))
                    {
                        __terrane_handled_12 = true;
                        let _ = failure_2.insert(__terrane_error_12.clone());
                        let _ = detail
                            .insert(
                                failure_2
                                    .as_ref()
                                    .expect("flow-proven available binding")
                                    .message()
                                    .to_owned(),
                            );
                        println!(
                            "{}{}", String::from("adjust overflow: "),
                            terrane_scalar_support::scalar_text(&{ let
                            __terrane_string_argument_0 = "integer-conversion-overflow";
                            detail.as_ref().expect("flow-proven available binding")
                            .contains(std::convert::AsRef:: < str >
                            ::as_ref(&__terrane_string_argument_0)) })
                        );
                    }
                    if !__terrane_handled_12 {
                        return TerraneCompletion::Error(__terrane_error_12);
                    }
                }
            }
            TerraneCompletion::Normal
        })();
        match __terrane_completion_12 {
            TerraneCompletion::Normal => {}
            TerraneCompletion::Return(value) => return value,
            TerraneCompletion::Error(error) => __terrane_uncaught(error),
            TerraneCompletion::Break | TerraneCompletion::Continue => {
                __terrane_generated_defect("loop control escaped a non-loop try")
            }
        }
        println!("{}", terrane_scalar_support::scalar_text(&overflow_counter.current()));
        holder = ProjectedCounterHolder::terrane_construct();
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_1
            = terrane_int_support::Int::from(9_i128); let
            __terrane_checked_native_input_1 = __terrane_raised(| | -> Result < _, crate
            ::TerraneForeignError > { Ok(terrane_int_support::coerce:: < i64 >
            (&__terrane_conversion_input_1).map_err(| error | crate
            ::TerraneForeignError(crate ::TerraneRaised::raised(error, crate
            ::TERRANE_NO_SITE))) ?) } (), 35 /* terrane-site: src/main.trn:152:41-152:42 */); __terrane_raised(| | -> Result < _, crate
            ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > {
            Ok(terrane_callback_witness::adjust_value(&mut holder.inner,
            __terrane_checked_native_input_1)) })) { Ok(result) => result ?, Err(payload)
            => return Err(crate ::__terrane_dependency_panic(payload,
            "terrane-callback-witness", "terrane_callback_witness::adjust_value")) };
            Ok:: < _, crate ::TerraneForeignError >
            (terrane_int_support::Int::from(i128::from(value))) } } (),
            36 /* terrane-site: src/main.trn:152:13-152:42 */) })
        );
        retained_counter = {
            let __terrane_conversion_input_0 = counter;
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > {
                                Ok(
                                    terrane_callback_witness::retain_adjustable(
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
                                        "terrane-callback-witness",
                                        "terrane_callback_witness::retain_adjustable",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),
                37 /* terrane-site: src/main.trn:153:24-153:50 */,
            )
        };
        println!(
            "{}{}", terrane_scalar_support::scalar_text(&{ let
            __terrane_conversion_input_0 = terrane_int_support::Int::from(5_i128);
            __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let
            value = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
            Result < _, crate ::TerraneForeignError > { Ok(retained_counter
            .adjust(terrane_int_support::coerce:: < i64 > (&__terrane_conversion_input_0)
            .map_err(| error | crate ::TerraneForeignError(crate
            ::TerraneRaised::raised(error, crate ::TERRANE_NO_SITE))) ?)) })) {
            Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-callback-witness",
            "terrane_callback_witness::AdjustableOwner::adjust")) }; Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) }
            } (), 38 /* terrane-site: src/main.trn:154:13-154:39 */) }),
            terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
            crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((&retained_counter).current()) })) {
            Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-callback-witness",
            "terrane_callback_witness::AdjustableOwner::current")) }; Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) }
            } (), 39 /* terrane-site: src/main.trn:154:43-154:68 */))
        );
        boxed_counter = ProjectedCounter::terrane_construct();
        boxed_owner = {
            let __terrane_conversion_input_0 = boxed_counter;
            __terrane_raised(
                retain_boxed_adjustable(__terrane_conversion_input_0),
                40 /* terrane-site: src/main.trn:156:19-156:57 */,
            )
        };
        println!(
            "{}{}", terrane_scalar_support::scalar_text(&{ let
            __terrane_conversion_input_0 = terrane_int_support::Int::from(11_i128);
            __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let
            value = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
            Result < _, crate ::TerraneForeignError > { Ok(boxed_owner
            .adjust(terrane_int_support::coerce:: < i64 > (&__terrane_conversion_input_0)
            .map_err(| error | crate ::TerraneForeignError(crate
            ::TerraneRaised::raised(error, crate ::TERRANE_NO_SITE))) ?)) })) {
            Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-callback-witness",
            "terrane_callback_witness::AdjustableOwner::adjust")) }; Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) }
            } (), 41 /* terrane-site: src/main.trn:157:13-157:35 */) }),
            terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
            crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((&boxed_owner).current()) })) { Ok(result)
            => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-callback-witness",
            "terrane_callback_witness::AdjustableOwner::current")) }; Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) }
            } (), 42 /* terrane-site: src/main.trn:157:39-157:59 */))
        );
        erased_boxed = <Adjustable>::from(ProjectedCounter::terrane_construct());
        erased_owner = {
            let __terrane_conversion_input_0 = erased_boxed;
            __terrane_raised(
                retain_boxed_adjustable(__terrane_conversion_input_0),
                43 /* terrane-site: src/main.trn:159:20-159:57 */,
            )
        };
        println!(
            "{}{}", terrane_scalar_support::scalar_text(&{ let
            __terrane_conversion_input_0 = terrane_int_support::Int::from(4_i128);
            __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let
            value = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
            Result < _, crate ::TerraneForeignError > { Ok(erased_owner
            .adjust(terrane_int_support::coerce:: < i64 > (&__terrane_conversion_input_0)
            .map_err(| error | crate ::TerraneForeignError(crate
            ::TerraneRaised::raised(error, crate ::TERRANE_NO_SITE))) ?)) })) {
            Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-callback-witness",
            "terrane_callback_witness::AdjustableOwner::adjust")) }; Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) }
            } (), 44 /* terrane-site: src/main.trn:160:13-160:35 */) }),
            terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
            crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((&erased_owner).current()) })) {
            Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-callback-witness",
            "terrane_callback_witness::AdjustableOwner::current")) }; Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) }
            } (), 45 /* terrane-site: src/main.trn:160:39-160:60 */))
        );
        local_owner = {
            let __terrane_conversion_input_0 = ProjectedLocalCounter::terrane_construct();
            __terrane_raised(
                || -> Result<_, crate::TerraneForeignError> {
                    {
                        let value = match std::panic::catch_unwind(
                            std::panic::AssertUnwindSafe(|| -> Result<
                                _,
                                crate::TerraneForeignError,
                            > {
                                Ok(
                                    terrane_callback_witness::retain_local_adjustable(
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
                                        "terrane-callback-witness",
                                        "terrane_callback_witness::retain_local_adjustable",
                                    ),
                                );
                            }
                        };
                        Ok::<_, crate::TerraneForeignError>(value)
                    }
                }(),
                46 /* terrane-site: src/main.trn:161:19-161:79 */,
            )
        };
        println!(
            "{}{}", terrane_scalar_support::scalar_text(&{ let
            __terrane_conversion_input_0 = terrane_int_support::Int::from(3_i128);
            __terrane_raised(| | -> Result < _, crate ::TerraneForeignError > { { let
            value = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | ->
            Result < _, crate ::TerraneForeignError > { Ok(local_owner
            .adjust(terrane_int_support::coerce:: < i64 > (&__terrane_conversion_input_0)
            .map_err(| error | crate ::TerraneForeignError(crate
            ::TerraneRaised::raised(error, crate ::TERRANE_NO_SITE))) ?)) })) {
            Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-callback-witness",
            "terrane_callback_witness::LocalAdjustableOwner::adjust")) }; Ok:: < _, crate
            ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) }
            } (), 47 /* terrane-site: src/main.trn:162:13-162:34 */) }),
            terrane_scalar_support::scalar_text(&__terrane_raised(| | -> Result < _,
            crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > { Ok((&local_owner).current()) })) { Ok(result)
            => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-callback-witness",
            "terrane_callback_witness::LocalAdjustableOwner::current")) }; Ok:: < _,
            crate ::TerraneForeignError >
            (terrane_int_support::Int::from(i128::from(value))) } } (),
            48 /* terrane-site: src/main.trn:162:38-162:58 */))
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0
            = DropAwareValue::terrane_construct(); __terrane_raised(| | -> Result < _,
            crate ::TerraneForeignError > { { let value = match
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _,
            crate ::TerraneForeignError > {
            Ok(terrane_callback_witness::consume_drop(__terrane_conversion_input_0)) }))
            { Ok(result) => result ?, Err(payload) => return Err(crate
            ::__terrane_dependency_panic(payload, "terrane-callback-witness",
            "terrane_callback_witness::consume_drop")) }; Ok:: < _, crate
            ::TerraneForeignError > (value) } } (), 49 /* terrane-site: src/main.trn:163:13-163:55 */) })
        );
        println!(
            "{}", terrane_scalar_support::scalar_text(&__terrane_traced(__terrane_await({
            let __terrane_source_input_0 = ProjectedAsyncEntry::terrane_construct(); {
            let __terrane_future = { let __terrane_call =
            terrane_callback_witness::cancel_async_entry(__terrane_raised(| | -> Result <
            _, crate ::TerraneForeignError > { Ok(__terrane_source_input_0) } (),
            50 /* terrane-site: src/main.trn:164:40-164:71 */)); Box::pin(async move {
            { let value = crate ::__terrane_dependency_await_unwind(__terrane_call).
            await .map_err(| payload | crate ::__terrane_dependency_panic(payload,
            "terrane-callback-witness", "terrane_callback_witness::cancel_async_entry"))
            ?; Ok:: < _, crate ::TerraneForeignError > (value) } }) }; async move {
            __terrane_raised_err(__terrane_future. await, 51 /* terrane-site: src/main.trn:164:19-164:72 */) } } }). await, 51 /* terrane-site: src/main.trn:164:19-164:72 */))
        );
    });
}
