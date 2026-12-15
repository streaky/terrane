// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: src/main.trn
// Namespace: app
#[derive(Clone)]
pub struct IntsStorage {
    pub value: terrane_int_support::Int,
}
impl IntsStorage {
    pub fn terrane_construct() -> Self {
        Self {
            value: terrane_int_support::Int::from(40_i128),
        }
    }
    pub fn first(&self) -> Option<terrane_int_support::Int> {
        return Some(self.value.clone());
    }
    pub fn length(&self) -> terrane_int_support::Int {
        return terrane_int_support::Int::from(2_i128);
    }
}
#[derive(Clone)]
pub enum Ints {
    Own(IntsStorage),
    MoreInts(MoreInts),
}
impl Ints {
    pub fn terrane_construct() -> Self {
        Self::Own(IntsStorage::terrane_construct())
    }
    pub fn first(&self) -> Option<terrane_int_support::Int> {
        match self {
            Self::Own(value) => value.first(),
            Self::MoreInts(value) => value.first(),
        }
    }
    pub fn length(&self) -> terrane_int_support::Int {
        match self {
            Self::Own(value) => value.length(),
            Self::MoreInts(value) => value.length(),
        }
    }
    pub fn terrane_field_value(&self) -> &terrane_int_support::Int {
        match self {
            Self::Own(value) => &value.value,
            Self::MoreInts(value) => &value.value,
        }
    }
    pub fn terrane_field_value_mut(&mut self) -> &mut terrane_int_support::Int {
        match self {
            Self::Own(value) => &mut value.value,
            Self::MoreInts(value) => &mut value.value,
        }
    }
}
impl SequenceProtocol<terrane_int_support::Int> for Ints {
    fn clone_box(&self) -> Box<dyn SequenceProtocol<terrane_int_support::Int>> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn SequenceProtocol<terrane_int_support::Int>> {
        Box::new(self.clone())
    }
    fn first(&self) -> Option<terrane_int_support::Int> {
        Ints::first(&*self)
    }
    fn length(&self) -> terrane_int_support::Int {
        Ints::length(&*self)
    }
}
impl From<Ints> for Sequence<terrane_int_support::Int> {
    fn from(value: Ints) -> Self {
        Self(Box::new(value))
    }
}
impl terrane_associated_witness::Sequence for Ints {
    type Item = i64;
    fn first(&self) -> Option<i64> {
        {
            let callback_value = <Ints>::first(&*self);
            (|| Ok::<
                _,
                crate::TerraneForeignError,
            >(
                callback_value
                    .map(|value| -> Result<i64, crate::TerraneForeignError> {
                        Ok(
                            terrane_int_support::coerce::<i64>(&value)
                                .map_err(|error| crate::TerraneForeignError(
                                    crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
                                ))?,
                        )
                    })
                    .transpose()?,
            ))()
                .unwrap_or_else(|error| std::panic::resume_unwind(
                    std::boxed::Box::new(error.render()),
                ))
        }
    }
    fn length(&self) -> i64 {
        {
            let callback_value = <Ints>::length(&*self);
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
pub struct MoreInts {
    pub value: terrane_int_support::Int,
}
impl MoreInts {
    pub fn terrane_construct() -> Self {
        Self {
            value: terrane_int_support::Int::from(40_i128),
        }
    }
    pub fn first(&self) -> Option<terrane_int_support::Int> {
        return Some(self.value.clone());
    }
    pub fn length(&self) -> terrane_int_support::Int {
        return terrane_int_support::Int::from(2_i128);
    }
}
impl SequenceProtocol<terrane_int_support::Int> for MoreInts {
    fn clone_box(&self) -> Box<dyn SequenceProtocol<terrane_int_support::Int>> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn SequenceProtocol<terrane_int_support::Int>> {
        Box::new(self.clone())
    }
    fn first(&self) -> Option<terrane_int_support::Int> {
        MoreInts::first(&*self)
    }
    fn length(&self) -> terrane_int_support::Int {
        MoreInts::length(&*self)
    }
}
impl From<MoreInts> for Sequence<terrane_int_support::Int> {
    fn from(value: MoreInts) -> Self {
        Self(Box::new(value))
    }
}
impl terrane_associated_witness::Sequence for MoreInts {
    type Item = i64;
    fn first(&self) -> Option<i64> {
        {
            let callback_value = <MoreInts>::first(&*self);
            (|| Ok::<
                _,
                crate::TerraneForeignError,
            >(
                callback_value
                    .map(|value| -> Result<i64, crate::TerraneForeignError> {
                        Ok(
                            terrane_int_support::coerce::<i64>(&value)
                                .map_err(|error| crate::TerraneForeignError(
                                    crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
                                ))?,
                        )
                    })
                    .transpose()?,
            ))()
                .unwrap_or_else(|error| std::panic::resume_unwind(
                    std::boxed::Box::new(error.render()),
                ))
        }
    }
    fn length(&self) -> i64 {
        {
            let callback_value = <MoreInts>::length(&*self);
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
pub struct NestedValues {}
impl NestedValues {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn first(&self) -> Option<Nested> {
        return None;
    }
    pub fn length(&self) -> terrane_int_support::Int {
        return terrane_int_support::Int::from(1_i128);
    }
}
impl SequenceProtocol<Nested> for NestedValues {
    fn clone_box(&self) -> Box<dyn SequenceProtocol<Nested>> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn SequenceProtocol<Nested>> {
        Box::new(self.clone())
    }
    fn first(&self) -> Option<Nested> {
        NestedValues::first(&*self)
    }
    fn length(&self) -> terrane_int_support::Int {
        NestedValues::length(&*self)
    }
}
impl From<NestedValues> for Sequence<Nested> {
    fn from(value: NestedValues) -> Self {
        Self(Box::new(value))
    }
}
impl terrane_associated_witness::Sequence for NestedValues {
    type Item = terrane_associated_witness::Nested;
    fn first(&self) -> Option<terrane_associated_witness::Nested> {
        <NestedValues>::first(&*self)
    }
    fn length(&self) -> i64 {
        {
            let callback_value = <NestedValues>::length(&*self);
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
pub struct NamedInts {
    pub value: terrane_int_support::Int,
}
impl NamedInts {
    pub fn terrane_construct() -> Self {
        Self {
            value: terrane_int_support::Int::from(30_i128),
        }
    }
    pub fn first(&self) -> Option<terrane_int_support::Int> {
        return Some(self.value.clone());
    }
    pub fn length(&self) -> terrane_int_support::Int {
        return terrane_int_support::Int::from(4_i128);
    }
    pub fn label(&self) -> String {
        return String::from("name");
    }
}
impl NamedSequenceProtocol<terrane_int_support::Int> for NamedInts {
    fn clone_box(&self) -> Box<dyn NamedSequenceProtocol<terrane_int_support::Int>> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn NamedSequenceProtocol<terrane_int_support::Int>> {
        Box::new(self.clone())
    }
    fn first(&self) -> Option<terrane_int_support::Int> {
        NamedInts::first(&*self)
    }
    fn label(&self) -> String {
        NamedInts::label(&*self)
    }
    fn length(&self) -> terrane_int_support::Int {
        NamedInts::length(&*self)
    }
}
impl From<NamedInts> for NamedSequence<terrane_int_support::Int> {
    fn from(value: NamedInts) -> Self {
        Self(Box::new(value))
    }
}
impl terrane_associated_witness::NamedSequence for NamedInts {
    fn label(&self) -> String {
        <NamedInts>::label(&*self)
    }
}
impl SequenceProtocol<terrane_int_support::Int> for NamedInts {
    fn clone_box(&self) -> Box<dyn SequenceProtocol<terrane_int_support::Int>> {
        Box::new(self.clone())
    }
    fn separate_box(&self) -> Box<dyn SequenceProtocol<terrane_int_support::Int>> {
        Box::new(self.clone())
    }
    fn first(&self) -> Option<terrane_int_support::Int> {
        NamedInts::first(&*self)
    }
    fn length(&self) -> terrane_int_support::Int {
        NamedInts::length(&*self)
    }
}
impl From<NamedInts> for Sequence<terrane_int_support::Int> {
    fn from(value: NamedInts) -> Self {
        Self(Box::new(value))
    }
}
impl terrane_associated_witness::Sequence for NamedInts {
    type Item = i64;
    fn first(&self) -> Option<i64> {
        {
            let callback_value = <NamedInts>::first(&*self);
            (|| Ok::<
                _,
                crate::TerraneForeignError,
            >(
                callback_value
                    .map(|value| -> Result<i64, crate::TerraneForeignError> {
                        Ok(
                            terrane_int_support::coerce::<i64>(&value)
                                .map_err(|error| crate::TerraneForeignError(
                                    crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
                                ))?,
                        )
                    })
                    .transpose()?,
            ))()
                .unwrap_or_else(|error| std::panic::resume_unwind(
                    std::boxed::Box::new(error.render()),
                ))
        }
    }
    fn length(&self) -> i64 {
        {
            let callback_value = <NamedInts>::length(&*self);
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
pub struct Lists {}
impl Lists {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn first(
        &self,
    ) -> Option<terrane_collection_support::List<terrane_int_support::Int>> {
        return Some(
            terrane_collection_support::List::<
                terrane_int_support::Int,
            >::new(
                vec![
                    terrane_int_support::Int::from(7_i128),
                    terrane_int_support::Int::from(8_i128)
                ],
            ),
        );
    }
    pub fn length(&self) -> terrane_int_support::Int {
        return terrane_int_support::Int::from(1_i128);
    }
}
impl SequenceProtocol<terrane_collection_support::List<terrane_int_support::Int>>
for Lists {
    fn clone_box(
        &self,
    ) -> Box<
        dyn SequenceProtocol<terrane_collection_support::List<terrane_int_support::Int>>,
    > {
        Box::new(self.clone())
    }
    fn separate_box(
        &self,
    ) -> Box<
        dyn SequenceProtocol<terrane_collection_support::List<terrane_int_support::Int>>,
    > {
        Box::new(self.clone())
    }
    fn first(
        &self,
    ) -> Option<terrane_collection_support::List<terrane_int_support::Int>> {
        Lists::first(&*self)
    }
    fn length(&self) -> terrane_int_support::Int {
        Lists::length(&*self)
    }
}
impl From<Lists>
for Sequence<terrane_collection_support::List<terrane_int_support::Int>> {
    fn from(value: Lists) -> Self {
        Self(Box::new(value))
    }
}
impl terrane_associated_witness::Sequence for Lists {
    type Item = std::vec::Vec<i64>;
    fn first(&self) -> Option<std::vec::Vec<i64>> {
        {
            let callback_value = <Lists>::first(&*self);
            (|| Ok::<
                _,
                crate::TerraneForeignError,
            >(
                callback_value
                    .map(|
                        value,
                    | -> Result<std::vec::Vec<i64>, crate::TerraneForeignError> {
                        Ok(
                            value
                                .into_vec()
                                .into_iter()
                                .map(|item| -> Result<_, crate::TerraneForeignError> {
                                    Ok(
                                        terrane_int_support::coerce::<i64>(&item)
                                            .map_err(|error| crate::TerraneForeignError(
                                                crate::TerraneRaised::raised(error, crate::TERRANE_NO_SITE),
                                            ))?,
                                    )
                                })
                                .collect::<Result<std::vec::Vec<i64>, _>>()?,
                        )
                    })
                    .transpose()?,
            ))()
                .unwrap_or_else(|error| std::panic::resume_unwind(
                    std::boxed::Box::new(error.render()),
                ))
        }
    }
    fn length(&self) -> i64 {
        {
            let callback_value = <Lists>::length(&*self);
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
fn interface_length(
    value: Sequence<terrane_int_support::Int>,
) -> terrane_int_support::Int {
    return (&value).length();
}
fn main() {
    let applied: Sequence<terrane_int_support::Int>;
    let applied_named: NamedSequence<terrane_int_support::Int>;
    let applied_items: terrane_collection_support::List<
        Sequence<terrane_int_support::Int>,
    >;
    let maybe_applied: Option<Sequence<terrane_int_support::Int>>;
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0 =
        Ints::terrane_construct(); __terrane_raised(| | -> Result < _, crate
        ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > {
        Ok(terrane_associated_witness::sequence_total(__terrane_conversion_input_0)) }))
        { Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-associated-witness",
        "terrane_associated_witness::sequence_total")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) } }
        (), 0 /* terrane-site: src/main.trn:47:13-47:45 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0 =
        NestedValues::terrane_construct(); __terrane_raised(| | -> Result < _, crate
        ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > {
        Ok(terrane_associated_witness::nested_total(__terrane_conversion_input_0)) })) {
        Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-associated-witness",
        "terrane_associated_witness::nested_total")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) } }
        (), 1 /* terrane-site: src/main.trn:48:13-48:52 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0 =
        NamedInts::terrane_construct(); __terrane_raised(| | -> Result < _, crate
        ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > {
        Ok(terrane_associated_witness::named_total(__terrane_conversion_input_0)) })) {
        Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-associated-witness",
        "terrane_associated_witness::named_total")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) } }
        (), 2 /* terrane-site: src/main.trn:49:13-49:48 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0 =
        Ints::terrane_construct();
        __terrane_raised(erased_total(__terrane_conversion_input_0),
        3 /* terrane-site: src/main.trn:50:13-50:43 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0 =
        NamedInts::terrane_construct();
        __terrane_raised(erased_total(__terrane_conversion_input_0),
        4 /* terrane-site: src/main.trn:51:13-51:49 */) })
    );
    applied = <Sequence<terrane_int_support::Int>>::from(Ints::terrane_construct());
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0 =
        applied; __terrane_raised(erased_total(__terrane_conversion_input_0),
        5 /* terrane-site: src/main.trn:53:13-53:34 */) })
    );
    applied_named = <NamedSequence<
        terrane_int_support::Int,
    >>::from(NamedInts::terrane_construct());
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0 =
        applied_named; __terrane_raised(erased_total(__terrane_conversion_input_0),
        6 /* terrane-site: src/main.trn:55:13-55:40 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&interface_length(< Sequence <
        terrane_int_support::Int > > ::from(Ints::terrane_construct())))
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&interface_length(< Sequence <
        terrane_int_support::Int > > ::from(NamedInts::terrane_construct())))
    );
    applied_items = terrane_collection_support::List::<
        Sequence<terrane_int_support::Int>,
    >::new(
        vec![< Sequence < terrane_int_support::Int >>::from(Ints::terrane_construct())],
    );
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(applied_items
        .length()))
    );
    maybe_applied = Some(
        <Sequence<terrane_int_support::Int>>::from(Ints::terrane_construct()),
    );
    println!("{}", terrane_scalar_support::scalar_text(&(&maybe_applied).is_some()));
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0 =
        MoreInts::terrane_construct(); __terrane_raised(| | -> Result < _, crate
        ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > {
        Ok(terrane_associated_witness::sequence_total(__terrane_conversion_input_0)) }))
        { Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-associated-witness",
        "terrane_associated_witness::sequence_total")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) } }
        (), 7 /* terrane-site: src/main.trn:62:13-62:50 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_conversion_input_0 =
        Lists::terrane_construct(); __terrane_raised(| | -> Result < _, crate
        ::TerraneForeignError > { { let value = match
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(| | -> Result < _, crate
        ::TerraneForeignError > {
        Ok(terrane_associated_witness::list_total(__terrane_conversion_input_0)) })) {
        Ok(result) => result ?, Err(payload) => return Err(crate
        ::__terrane_dependency_panic(payload, "terrane-associated-witness",
        "terrane_associated_witness::list_total")) }; Ok:: < _, crate
        ::TerraneForeignError > (terrane_int_support::Int::from(i128::from(value))) } }
        (), 8 /* terrane-site: src/main.trn:63:13-63:42 */) })
    );
}
