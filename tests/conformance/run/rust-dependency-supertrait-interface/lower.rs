// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
#[derive(Clone)]
pub struct Values {}
impl Values {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn middle(&self) -> terrane_int_support::Int {
        return terrane_int_support::Int::from(12_i128);
    }
    pub fn child(&self) -> terrane_int_support::Int {
        return terrane_int_support::Int::from(20_i128);
    }
}
impl ChildProtocol for Values {
    fn clone_box(&self) -> Box<dyn ChildProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn ChildProtocol> {
        Box::new(self.clone())
    }
    fn base(&self) -> terrane_int_support::Int {
        || -> Result<terrane_int_support::Int, crate::TerraneForeignError> {
            let __terrane_default = <Values as terrane_supertrait_witness::Base>::base(
                &*self,
            );
            Ok(terrane_int_support::Int::from(i128::from(__terrane_default)))
        }()
            .unwrap_or_else(|error| std::panic::resume_unwind(
                std::boxed::Box::new(error.render()),
            ))
    }
    fn child(&self) -> terrane_int_support::Int {
        Values::child(&*self)
    }
    fn middle(&self) -> terrane_int_support::Int {
        Values::middle(&*self)
    }
}
impl From<Values> for Child {
    fn from(value: Values) -> Self {
        Self(Box::new(value))
    }
}
impl terrane_supertrait_witness::Child for Values {
    fn child(&self) -> i64 {
        {
            let callback_value = <Values>::child(&*self);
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
impl MiddleProtocol for Values {
    fn clone_box(&self) -> Box<dyn MiddleProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn MiddleProtocol> {
        Box::new(self.clone())
    }
    fn base(&self) -> terrane_int_support::Int {
        || -> Result<terrane_int_support::Int, crate::TerraneForeignError> {
            let __terrane_default = <Values as terrane_supertrait_witness::Base>::base(
                &*self,
            );
            Ok(terrane_int_support::Int::from(i128::from(__terrane_default)))
        }()
            .unwrap_or_else(|error| std::panic::resume_unwind(
                std::boxed::Box::new(error.render()),
            ))
    }
    fn middle(&self) -> terrane_int_support::Int {
        Values::middle(&*self)
    }
}
impl From<Values> for Middle {
    fn from(value: Values) -> Self {
        Self(Box::new(value))
    }
}
impl terrane_supertrait_witness::Middle for Values {
    fn middle(&self) -> i64 {
        {
            let callback_value = <Values>::middle(&*self);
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
impl BaseProtocol for Values {
    fn clone_box(&self) -> Box<dyn BaseProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn BaseProtocol> {
        Box::new(self.clone())
    }
    fn base(&self) -> terrane_int_support::Int {
        || -> Result<terrane_int_support::Int, crate::TerraneForeignError> {
            let __terrane_default = <Values as terrane_supertrait_witness::Base>::base(
                &*self,
            );
            Ok(terrane_int_support::Int::from(i128::from(__terrane_default)))
        }()
            .unwrap_or_else(|error| std::panic::resume_unwind(
                std::boxed::Box::new(error.render()),
            ))
    }
}
impl From<Values> for Base {
    fn from(value: Values) -> Self {
        Self(Box::new(value))
    }
}
impl terrane_supertrait_witness::Base for Values {}
#[derive(Clone)]
pub struct DiamondValues {}
impl DiamondValues {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn left(&self) -> terrane_int_support::Int {
        return terrane_int_support::Int::from(1_i128);
    }
    pub fn right(&self) -> terrane_int_support::Int {
        return terrane_int_support::Int::from(2_i128);
    }
    pub fn diamond(&self) -> terrane_int_support::Int {
        return terrane_int_support::Int::from(3_i128);
    }
}
impl DiamondProtocol for DiamondValues {
    fn clone_box(&self) -> Box<dyn DiamondProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn DiamondProtocol> {
        Box::new(self.clone())
    }
    fn base(&self) -> terrane_int_support::Int {
        || -> Result<terrane_int_support::Int, crate::TerraneForeignError> {
            let __terrane_default = <DiamondValues as terrane_supertrait_witness::Base>::base(
                &*self,
            );
            Ok(terrane_int_support::Int::from(i128::from(__terrane_default)))
        }()
            .unwrap_or_else(|error| std::panic::resume_unwind(
                std::boxed::Box::new(error.render()),
            ))
    }
    fn diamond(&self) -> terrane_int_support::Int {
        DiamondValues::diamond(&*self)
    }
    fn left(&self) -> terrane_int_support::Int {
        DiamondValues::left(&*self)
    }
    fn right(&self) -> terrane_int_support::Int {
        DiamondValues::right(&*self)
    }
}
impl From<DiamondValues> for Diamond {
    fn from(value: DiamondValues) -> Self {
        Self(Box::new(value))
    }
}
impl terrane_supertrait_witness::Diamond for DiamondValues {
    fn diamond(&self) -> i64 {
        {
            let callback_value = <DiamondValues>::diamond(&*self);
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
impl LeftProtocol for DiamondValues {
    fn clone_box(&self) -> Box<dyn LeftProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn LeftProtocol> {
        Box::new(self.clone())
    }
    fn base(&self) -> terrane_int_support::Int {
        || -> Result<terrane_int_support::Int, crate::TerraneForeignError> {
            let __terrane_default = <DiamondValues as terrane_supertrait_witness::Base>::base(
                &*self,
            );
            Ok(terrane_int_support::Int::from(i128::from(__terrane_default)))
        }()
            .unwrap_or_else(|error| std::panic::resume_unwind(
                std::boxed::Box::new(error.render()),
            ))
    }
    fn left(&self) -> terrane_int_support::Int {
        DiamondValues::left(&*self)
    }
}
impl From<DiamondValues> for Left {
    fn from(value: DiamondValues) -> Self {
        Self(Box::new(value))
    }
}
impl terrane_supertrait_witness::Left for DiamondValues {
    fn left(&self) -> i64 {
        {
            let callback_value = <DiamondValues>::left(&*self);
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
impl BaseProtocol for DiamondValues {
    fn clone_box(&self) -> Box<dyn BaseProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn BaseProtocol> {
        Box::new(self.clone())
    }
    fn base(&self) -> terrane_int_support::Int {
        || -> Result<terrane_int_support::Int, crate::TerraneForeignError> {
            let __terrane_default = <DiamondValues as terrane_supertrait_witness::Base>::base(
                &*self,
            );
            Ok(terrane_int_support::Int::from(i128::from(__terrane_default)))
        }()
            .unwrap_or_else(|error| std::panic::resume_unwind(
                std::boxed::Box::new(error.render()),
            ))
    }
}
impl From<DiamondValues> for Base {
    fn from(value: DiamondValues) -> Self {
        Self(Box::new(value))
    }
}
impl terrane_supertrait_witness::Base for DiamondValues {}
impl RightProtocol for DiamondValues {
    fn clone_box(&self) -> Box<dyn RightProtocol> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn RightProtocol> {
        Box::new(self.clone())
    }
    fn base(&self) -> terrane_int_support::Int {
        || -> Result<terrane_int_support::Int, crate::TerraneForeignError> {
            let __terrane_default = <DiamondValues as terrane_supertrait_witness::Base>::base(
                &*self,
            );
            Ok(terrane_int_support::Int::from(i128::from(__terrane_default)))
        }()
            .unwrap_or_else(|error| std::panic::resume_unwind(
                std::boxed::Box::new(error.render()),
            ))
    }
    fn right(&self) -> terrane_int_support::Int {
        DiamondValues::right(&*self)
    }
}
impl From<DiamondValues> for Right {
    fn from(value: DiamondValues) -> Self {
        Self(Box::new(value))
    }
}
impl terrane_supertrait_witness::Right for DiamondValues {
    fn right(&self) -> i64 {
        {
            let callback_value = <DiamondValues>::right(&*self);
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
fn main() {
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0 =
        Values::terrane_construct(); __terrane_raised(| | -> Result < _, crate
        ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > {
        Ok(terrane_supertrait_witness::child_total(__terrane_conversion_input_0)) })) {
        Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-supertrait-witness",
        "terrane_supertrait_witness::child_total")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) } }
        (), 0 /* terrane-site: src/main.trn:23:13-23:44 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0 =
        Values::terrane_construct();
        __terrane_raised(erased_child_total(__terrane_conversion_input_0),
        1 /* terrane-site: src/main.trn:24:13-24:51 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0 =
        DiamondValues::terrane_construct(); __terrane_raised(| | -> Result < _, crate
        ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > {
        Ok(terrane_supertrait_witness::diamond_total(__terrane_conversion_input_0)) })) {
        Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-supertrait-witness",
        "terrane_supertrait_witness::diamond_total")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) } }
        (), 2 /* terrane-site: src/main.trn:25:13-25:54 */) })
    );
}
