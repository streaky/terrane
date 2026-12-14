// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: resources/base.trn
// Namespace: resources
#[derive(Clone)]
pub struct Base {
    __terrane_lifetime: std::sync::Arc<()>,
}
impl Base {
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
    pub fn destruct(&mut self) -> Result<(), TerraneError> {
        println!("{}", String::from("base"));
        return Err(
            TerraneError::raised(
                TerraneErrorKind::CoercionError,
                0 /* terrane-site: resources/base.trn:7:9-7:29 */,
            ),
        );
    }
}
impl Drop for Base {
    fn drop(&mut self) {
        if std::sync::Arc::strong_count(&self.__terrane_lifetime) != 1 {
            return;
        }
        if let Err(error) = self.destruct() {
            __terrane_uncaught(error);
        }
    }
}
// Source: src/main.trn
// Namespace: app
#[derive(Clone)]
pub struct Resource {
    __terrane_lifetime: std::sync::Arc<()>,
}
impl Resource {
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
    #[allow(unused_mut)]
    pub async fn destruct(mut self: &mut Self) -> Result<(), TerraneError> {
        __terrane_await(
                terrane_time_sleep_after(
                    __terrane_traced_err(
                            Duration::terrane_static_milliseconds(
                                terrane_int_support::Int::from(1_i128),
                            ),
                            1 /* terrane-site: src/main.trn:7:30-7:55 */,
                        )?
                        .total_nanoseconds
                        .clone(),
                ),
            )
            .await;
        println!("{}", String::from("derived"));
        Ok(())
    }
    pub fn terrane_destruct_0(&mut self) -> Result<(), TerraneError> {
        println!("{}", String::from("base"));
        return Err(
            TerraneError::raised(
                TerraneErrorKind::CoercionError,
                0 /* terrane-site: resources/base.trn:7:9-7:29 */,
            ),
        );
    }
}
impl Drop for Resource {
    fn drop(&mut self) {
        if std::sync::Arc::strong_count(&self.__terrane_lifetime) != 1 {
            return;
        }
        __terrane_await_destructor(async {
            if let Err(error) = self.destruct().await {
                __terrane_uncaught(error);
            }
            if let Err(error) = self.terrane_destruct_0() {
                __terrane_uncaught(error);
            }
        });
    }
}
fn release() {
    let value: std::sync::Arc<TerraneSharedCell<Resource>>;
    value = std::sync::Arc::new(TerraneSharedCell::new(Resource::terrane_construct()));
    {
        let _: std::sync::Arc<TerraneSharedCell<Resource>> = value.clone();
    }
    println!("{}", String::from("body"));
}
fn main() {
    __terrane_run(async move {
        release();
        println!("{}", String::from("unexpected success"));
    });
}
