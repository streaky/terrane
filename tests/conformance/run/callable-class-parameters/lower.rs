// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: callable-class-parameters
fn increment(value: terrane_int_support::Int) -> terrane_int_support::Int {
    return &value + &terrane_int_support::Int::from(1_i128);
}
#[derive(Clone)]
pub struct DirectHolder {
    pub stored: terrane_int_support::Int,
}
impl DirectHolder {
    pub fn terrane_construct(
        operation: std::sync::Arc<
            dyn Fn(terrane_int_support::Int) -> terrane_int_support::Int + Send + Sync,
        >,
    ) -> Self {
        let mut __terrane_constructed_value = Self {
            stored: terrane_int_support::Int::from(0_i128),
        };
        __terrane_constructed_value.construct(operation);
        __terrane_constructed_value
    }
    pub fn construct(
        &mut self,
        operation: std::sync::Arc<
            dyn Fn(terrane_int_support::Int) -> terrane_int_support::Int + Send + Sync,
        >,
    ) {
        {
            let __terrane_value: terrane_int_support::Int = operation(
                terrane_int_support::Int::from(1_i128),
            );
            self.stored = __terrane_value;
        }
    }
    pub fn apply(
        &self,
        operation: std::sync::Arc<
            dyn Fn(terrane_int_support::Int) -> terrane_int_support::Int + Send + Sync,
        >,
        value: terrane_int_support::Int,
    ) -> terrane_int_support::Int {
        return operation(&self.stored.clone() + &value);
    }
    pub fn ignore(
        &self,
        operation: std::sync::Arc<
            dyn Fn(terrane_int_support::Int) -> terrane_int_support::Int + Send + Sync,
        >,
        value: terrane_int_support::Int,
    ) -> terrane_int_support::Int {
        let _ = &operation;
        return value.clone();
    }
}
#[derive(Clone)]
pub struct BaseHolderStorage {
    pub stored: terrane_int_support::Int,
}
impl BaseHolderStorage {
    pub fn terrane_construct(
        operation: std::sync::Arc<
            dyn Fn(terrane_int_support::Int) -> terrane_int_support::Int + Send + Sync,
        >,
    ) -> Self {
        let mut __terrane_constructed_value = Self {
            stored: terrane_int_support::Int::from(0_i128),
        };
        __terrane_constructed_value.construct(operation);
        __terrane_constructed_value
    }
    pub fn construct(
        &mut self,
        operation: std::sync::Arc<
            dyn Fn(terrane_int_support::Int) -> terrane_int_support::Int + Send + Sync,
        >,
    ) {
        {
            let __terrane_value: terrane_int_support::Int = operation(
                terrane_int_support::Int::from(1_i128),
            );
            self.stored = __terrane_value;
        }
    }
    pub fn apply(
        &self,
        operation: std::sync::Arc<
            dyn Fn(terrane_int_support::Int) -> terrane_int_support::Int + Send + Sync,
        >,
        value: terrane_int_support::Int,
    ) -> terrane_int_support::Int {
        return operation(&self.stored.clone() + &value);
    }
}
#[derive(Clone)]
pub enum BaseHolder {
    Own(BaseHolderStorage),
    ChildHolder(ChildHolder),
}
impl BaseHolder {
    pub fn terrane_construct(
        operation: std::sync::Arc<
            dyn Fn(terrane_int_support::Int) -> terrane_int_support::Int + Send + Sync,
        >,
    ) -> Self {
        Self::Own(BaseHolderStorage::terrane_construct(operation))
    }
    pub fn apply(
        &self,
        operation: std::sync::Arc<
            dyn Fn(terrane_int_support::Int) -> terrane_int_support::Int + Send + Sync,
        >,
        value: terrane_int_support::Int,
    ) -> terrane_int_support::Int {
        match self {
            Self::Own(value_) => value_.apply(operation, value),
            Self::ChildHolder(value_) => value_.apply(operation, value),
        }
    }
    pub fn terrane_field_stored(&self) -> &terrane_int_support::Int {
        match self {
            Self::Own(value) => &value.stored,
            Self::ChildHolder(value) => &value.stored,
        }
    }
    pub fn terrane_field_stored_mut(&mut self) -> &mut terrane_int_support::Int {
        match self {
            Self::Own(value) => &mut value.stored,
            Self::ChildHolder(value) => &mut value.stored,
        }
    }
}
#[derive(Clone)]
pub struct ChildHolder {
    pub stored: terrane_int_support::Int,
}
impl ChildHolder {
    pub fn terrane_construct(
        operation: std::sync::Arc<
            dyn Fn(terrane_int_support::Int) -> terrane_int_support::Int + Send + Sync,
        >,
    ) -> Self {
        let mut __terrane_constructed_value = Self {
            stored: terrane_int_support::Int::from(0_i128),
        };
        __terrane_constructed_value.construct(operation);
        __terrane_constructed_value
    }
    pub fn construct(
        &mut self,
        operation: std::sync::Arc<
            dyn Fn(terrane_int_support::Int) -> terrane_int_support::Int + Send + Sync,
        >,
    ) {
        {
            let __terrane_value: terrane_int_support::Int = operation(
                terrane_int_support::Int::from(1_i128),
            );
            self.stored = __terrane_value;
        }
    }
    pub fn apply(
        &self,
        operation: std::sync::Arc<
            dyn Fn(terrane_int_support::Int) -> terrane_int_support::Int + Send + Sync,
        >,
        value: terrane_int_support::Int,
    ) -> terrane_int_support::Int {
        return operation(&self.stored.clone() + &value);
    }
}
fn main() {
    let operation: std::sync::Arc<
        dyn Fn(terrane_int_support::Int) -> terrane_int_support::Int + Send + Sync,
    >;
    let direct: DirectHolder;
    let base: BaseHolder;
    let child: ChildHolder;
    operation = std::sync::Arc::new(increment);
    direct = DirectHolder::terrane_construct(operation.clone());
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_shared_argument_0 =
        operation.clone(); let __terrane_shared_argument_1 =
        terrane_int_support::Int::from(4_i128); direct.apply(__terrane_shared_argument_0,
        __terrane_shared_argument_1) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_shared_argument_0 =
        operation.clone(); let __terrane_shared_argument_1 =
        terrane_int_support::Int::from(9_i128); direct
        .ignore(__terrane_shared_argument_0, __terrane_shared_argument_1) })
    );
    base = BaseHolder::terrane_construct(operation.clone());
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_shared_argument_0 =
        operation.clone(); let __terrane_shared_argument_1 =
        terrane_int_support::Int::from(5_i128); base.apply(__terrane_shared_argument_0,
        __terrane_shared_argument_1) })
    );
    child = ChildHolder::terrane_construct(operation.clone());
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_shared_argument_0 =
        operation.clone(); let __terrane_shared_argument_1 =
        terrane_int_support::Int::from(6_i128); child.apply(__terrane_shared_argument_0,
        __terrane_shared_argument_1) })
    );
}
