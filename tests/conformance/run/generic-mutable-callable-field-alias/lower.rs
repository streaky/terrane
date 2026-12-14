// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: generic-mutable-callable-field-alias
#[derive(Clone)]
pub struct DecodeError {
    pub message: String,
}
impl DecodeError {
    pub fn terrane_construct() -> Self {
        Self {
            message: String::from("invalid input"),
        }
    }
    pub fn render(&self) -> String {
        return self.message.clone();
    }
}
#[derive(Clone)]
pub struct Store<TerraneType54> {
    __terrane_phantom: std::marker::PhantomData<fn(TerraneType54)>,
    pub decoder: Option<
        std::sync::Arc<
            dyn Fn(
                terrane_int_support::Int,
            ) -> Result<TerraneType54, TerraneError> + Send + Sync,
        >,
    >,
    pub validator: Option<
        std::sync::Arc<dyn Fn(&TerraneType54) -> Option<String> + Send + Sync>,
    >,
    pub value: Option<TerraneType54>,
}
impl<TerraneType54> Store<TerraneType54> {
    pub fn terrane_construct(
        decode: std::sync::Arc<
            dyn Fn(
                terrane_int_support::Int,
            ) -> Result<TerraneType54, TerraneError> + Send + Sync,
        >,
        validate: Option<
            std::sync::Arc<dyn Fn(&TerraneType54) -> Option<String> + Send + Sync>,
        >,
        value: TerraneType54,
    ) -> Self {
        let mut __terrane_constructed_value = Self {
            __terrane_phantom: std::marker::PhantomData,
            decoder: None,
            validator: None,
            value: None,
        };
        __terrane_constructed_value.construct(decode, validate, value);
        __terrane_constructed_value
    }
    pub fn construct(
        &mut self,
        decode: std::sync::Arc<
            dyn Fn(
                terrane_int_support::Int,
            ) -> Result<TerraneType54, TerraneError> + Send + Sync,
        >,
        validate: Option<
            std::sync::Arc<dyn Fn(&TerraneType54) -> Option<String> + Send + Sync>,
        >,
        value: TerraneType54,
    ) {
        {
            let __terrane_value: std::sync::Arc<
                dyn Fn(
                    terrane_int_support::Int,
                ) -> Result<TerraneType54, TerraneError> + Send + Sync,
            > = decode;
            self.decoder = Some(__terrane_value);
        }
        {
            let __terrane_value: Option<
                std::sync::Arc<dyn Fn(&TerraneType54) -> Option<String> + Send + Sync>,
            > = validate;
            self.validator = __terrane_value;
        }
        {
            let __terrane_value: TerraneType54 = value;
            self.value = Some(__terrane_value);
        }
    }
    pub fn update(
        &mut self,
        input: terrane_int_support::Int,
    ) -> Result<(), TerraneError> {
        let decode: std::sync::Arc<
            dyn Fn(
                terrane_int_support::Int,
            ) -> Result<TerraneType54, TerraneError> + Send + Sync,
        >;
        let candidate: TerraneType54;
        let validate: Option<
            std::sync::Arc<dyn Fn(&TerraneType54) -> Option<String> + Send + Sync>,
        >;
        let message: Option<String>;
        decode = self.decoder.as_ref().expect("required field initialized").clone();
        candidate = __terrane_traced_err(
            decode(input.clone()),
            0 /* terrane-site: case.trn:22:21-22:34 */,
        )?;
        validate = self.validator.clone();
        if (&validate).is_some() {
            message = match &validate {
                Some(value) => value,
                _ => unreachable!("flow-proven storage refinement"),
            }(&candidate);
            if (&message).is_some() {
                println!(
                    "{}", terrane_scalar_support::scalar_text(&match &message {
                    Some(value) => value, _ =>
                    unreachable!("flow-proven storage refinement") })
                );
                return Ok(());
            }
        }
        {
            let __terrane_value: TerraneType54 = candidate;
            self.value = Some(__terrane_value);
        }
        Ok(())
    }
}
fn decode_number(
    value: terrane_int_support::Int,
) -> Result<terrane_int_support::Int, TerraneError> {
    if value < terrane_int_support::Int::from(0_i128) {
        return Err({
            let value = DecodeError::terrane_construct();
            let rendered = value.render();
            let original = &value.message;
            let (message, rendered) = if &rendered == original {
                (rendered, None)
            } else {
                (original.clone(), Some(rendered))
            };
            TerraneError::raised_with_rendered_message(
                TerraneErrorKind::Custom(DescriptorId(0)),
                message,
                rendered,
                1 /* terrane-site: case.trn:33:9-33:37 */,
            )
        });
    }
    return Ok(&value * &terrane_int_support::Int::from(2_i128));
}
fn validate_number(value: &terrane_int_support::Int) -> Option<String> {
    if *value > terrane_int_support::Int::from(10_i128) {
        return Some(String::from("rejected"));
    }
    return None;
}
fn main() {
    let mut checked: Store<terrane_int_support::Int>;
    let mut error: Option<TerraneError> = None;
    let mut unchecked: Store<terrane_int_support::Int>;
    checked = Store::<
        terrane_int_support::Int,
    >::terrane_construct(
        std::sync::Arc::new(decode_number),
        Some(std::sync::Arc::new(validate_number)),
        terrane_int_support::Int::from(0_i128),
    );
    {
        let __terrane_shared_argument_0 = terrane_int_support::Int::from(3_i128);
        __terrane_traced(
            checked.update(__terrane_shared_argument_0),
            2 /* terrane-site: case.trn:43:5-43:22 */,
        )
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&checked.value.as_ref()
        .expect("required field initialized"))
    );
    {
        let __terrane_shared_argument_0 = terrane_int_support::Int::from(6_i128);
        __terrane_traced(
            checked.update(__terrane_shared_argument_0),
            3 /* terrane-site: case.trn:45:5-45:22 */,
        )
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&checked.value.as_ref()
        .expect("required field initialized"))
    );
    let __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            {
                let __terrane_shared_argument_0 = terrane_int_support::Int::from(
                    -1_i128,
                );
                __terrane_traced_completion!(
                    checked.update(__terrane_shared_argument_0), 4 /* terrane-site: case.trn:48:9-48:27 */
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
                        == TerraneErrorKind::Custom(DescriptorId(0))
                {
                    __terrane_handled_0 = true;
                    let _ = error.insert(__terrane_error_0.clone());
                    {
                        let __terrane_error_text_0 = error
                            .as_ref()
                            .expect("flow-proven available binding")
                            .message();
                        println!("{}", __terrane_error_text_0);
                    };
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
        "{}", terrane_scalar_support::scalar_text(&checked.value.as_ref()
        .expect("required field initialized"))
    );
    unchecked = Store::<
        terrane_int_support::Int,
    >::terrane_construct(
        std::sync::Arc::new(decode_number),
        None,
        terrane_int_support::Int::from(0_i128),
    );
    {
        let __terrane_shared_argument_0 = terrane_int_support::Int::from(6_i128);
        __terrane_traced(
            unchecked.update(__terrane_shared_argument_0),
            5 /* terrane-site: case.trn:53:5-53:24 */,
        )
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&unchecked.value.as_ref()
        .expect("required field initialized"))
    );
}
