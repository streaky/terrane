// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
#[derive(Clone)]
pub struct BaseStorage<'loan_fields> {
    pub items: terrane_collection_support::List<&'loan_fields String>,
}
impl<'loan_fields> BaseStorage<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self {
            items: terrane_collection_support::List::<&String>::new(Vec::new()),
        }
    }
    pub fn retain<'loan_arg0: 'loan_fields>(
        &mut self,
        left: &'loan_arg0 String,
        right: &String,
        ignored: &String,
    ) {
        let _ = (&right, &ignored);
        {
            let __terrane_collection_argument_0 = left;
            self.items.append(__terrane_collection_argument_0);
        };
    }
    pub fn write<'loan_arg0, 'loan_arg1: 'loan_arg0>(
        &self,
        target: &mut terrane_collection_support::List<&'loan_arg0 String>,
        left: &'loan_arg1 String,
        right: &String,
        ignored: &String,
    ) {
        let _ = (&right, &ignored);
        {
            let __terrane_collection_argument_0 = left;
            target.append(__terrane_collection_argument_0);
        };
    }
    pub fn select<'loan_arg0: 'loan_result, 'loan_result>(
        &self,
        left: &'loan_arg0 String,
        right: &String,
        ignored: &String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        let _ = (&right, &ignored);
        return terrane_collection_support::List::<&String>::new(vec![left]);
    }
}
#[derive(Clone)]
pub enum Base<'loan_fields> {
    Own(BaseStorage<'loan_fields>),
    Branch(Branch<'loan_fields>),
    OverrideLeaf(OverrideLeaf<'loan_fields>),
    Stable(Stable<'loan_fields>),
    StableLeaf(StableLeaf<'loan_fields>),
}
impl<'loan_fields> Base<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self::Own(BaseStorage::terrane_construct())
    }
    pub fn retain<'loan_arg0: 'loan_fields, 'loan_arg1: 'loan_fields>(
        &mut self,
        left: &'loan_arg0 String,
        right: &'loan_arg1 String,
        ignored: &String,
    ) {
        match self {
            Self::Own(value) => value.retain(left, right, ignored),
            Self::Branch(value) => value.retain(left, right, ignored),
            Self::OverrideLeaf(value) => value.retain(left, right, ignored),
            Self::Stable(value) => value.retain(left, right, ignored),
            Self::StableLeaf(value) => value.retain(left, right, ignored),
        }
    }
    pub fn write<'loan_arg0, 'loan_arg1: 'loan_arg0, 'loan_arg2: 'loan_arg0>(
        &self,
        target: &mut terrane_collection_support::List<&'loan_arg0 String>,
        left: &'loan_arg1 String,
        right: &'loan_arg2 String,
        ignored: &String,
    ) {
        match self {
            Self::Own(value) => value.write(target, left, right, ignored),
            Self::Branch(value) => value.write(target, left, right, ignored),
            Self::OverrideLeaf(value) => value.write(target, left, right, ignored),
            Self::Stable(value) => value.write(target, left, right, ignored),
            Self::StableLeaf(value) => value.write(target, left, right, ignored),
        }
    }
    pub fn select<'loan_arg0: 'loan_result, 'loan_arg1: 'loan_result, 'loan_result>(
        &self,
        left: &'loan_arg0 String,
        right: &'loan_arg1 String,
        ignored: &String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        match self {
            Self::Own(value) => value.select(left, right, ignored),
            Self::Branch(value) => value.select(left, right, ignored),
            Self::OverrideLeaf(value) => value.select(left, right, ignored),
            Self::Stable(value) => value.select(left, right, ignored),
            Self::StableLeaf(value) => value.select(left, right, ignored),
        }
    }
    pub fn terrane_field_items(
        &self,
    ) -> &terrane_collection_support::List<&'loan_fields String> {
        match self {
            Self::Own(value) => &value.items,
            Self::Branch(value) => value.terrane_field_items(),
            Self::OverrideLeaf(value) => &value.items,
            Self::Stable(value) => value.terrane_field_items(),
            Self::StableLeaf(value) => &value.items,
        }
    }
    pub fn terrane_field_items_mut(
        &mut self,
    ) -> &mut terrane_collection_support::List<&'loan_fields String> {
        match self {
            Self::Own(value) => &mut value.items,
            Self::Branch(value) => value.terrane_field_items_mut(),
            Self::OverrideLeaf(value) => &mut value.items,
            Self::Stable(value) => value.terrane_field_items_mut(),
            Self::StableLeaf(value) => &mut value.items,
        }
    }
}
#[derive(Clone)]
pub struct BranchStorage<'loan_fields> {
    pub items: terrane_collection_support::List<&'loan_fields String>,
}
impl<'loan_fields> BranchStorage<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self {
            items: terrane_collection_support::List::<&String>::new(Vec::new()),
        }
    }
    pub fn retain<'loan_arg0: 'loan_fields>(
        &mut self,
        left: &'loan_arg0 String,
        right: &String,
        ignored: &String,
    ) {
        let _ = (&right, &ignored);
        {
            let __terrane_collection_argument_0 = left;
            self.items.append(__terrane_collection_argument_0);
        };
    }
    pub fn write<'loan_arg0, 'loan_arg1: 'loan_arg0>(
        &self,
        target: &mut terrane_collection_support::List<&'loan_arg0 String>,
        left: &'loan_arg1 String,
        right: &String,
        ignored: &String,
    ) {
        let _ = (&right, &ignored);
        {
            let __terrane_collection_argument_0 = left;
            target.append(__terrane_collection_argument_0);
        };
    }
    pub fn select<'loan_arg0: 'loan_result, 'loan_result>(
        &self,
        left: &'loan_arg0 String,
        right: &String,
        ignored: &String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        let _ = (&right, &ignored);
        return terrane_collection_support::List::<&String>::new(vec![left]);
    }
}
#[derive(Clone)]
pub enum Branch<'loan_fields> {
    Own(BranchStorage<'loan_fields>),
    OverrideLeaf(OverrideLeaf<'loan_fields>),
}
impl<'loan_fields> Branch<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self::Own(BranchStorage::terrane_construct())
    }
    pub fn retain<'loan_arg0: 'loan_fields, 'loan_arg1: 'loan_fields>(
        &mut self,
        left: &'loan_arg0 String,
        right: &'loan_arg1 String,
        ignored: &String,
    ) {
        match self {
            Self::Own(value) => value.retain(left, right, ignored),
            Self::OverrideLeaf(value) => value.retain(left, right, ignored),
        }
    }
    pub fn write<'loan_arg0, 'loan_arg1: 'loan_arg0, 'loan_arg2: 'loan_arg0>(
        &self,
        target: &mut terrane_collection_support::List<&'loan_arg0 String>,
        left: &'loan_arg1 String,
        right: &'loan_arg2 String,
        ignored: &String,
    ) {
        match self {
            Self::Own(value) => value.write(target, left, right, ignored),
            Self::OverrideLeaf(value) => value.write(target, left, right, ignored),
        }
    }
    pub fn select<'loan_arg0: 'loan_result, 'loan_arg1: 'loan_result, 'loan_result>(
        &self,
        left: &'loan_arg0 String,
        right: &'loan_arg1 String,
        ignored: &String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        match self {
            Self::Own(value) => value.select(left, right, ignored),
            Self::OverrideLeaf(value) => value.select(left, right, ignored),
        }
    }
    pub fn terrane_field_items(
        &self,
    ) -> &terrane_collection_support::List<&'loan_fields String> {
        match self {
            Self::Own(value) => &value.items,
            Self::OverrideLeaf(value) => &value.items,
        }
    }
    pub fn terrane_field_items_mut(
        &mut self,
    ) -> &mut terrane_collection_support::List<&'loan_fields String> {
        match self {
            Self::Own(value) => &mut value.items,
            Self::OverrideLeaf(value) => &mut value.items,
        }
    }
}
#[derive(Clone)]
pub struct OverrideLeaf<'loan_fields> {
    pub items: terrane_collection_support::List<&'loan_fields String>,
}
impl<'loan_fields> OverrideLeaf<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self {
            items: terrane_collection_support::List::<&String>::new(Vec::new()),
        }
    }
    pub fn retain<'loan_arg1: 'loan_fields>(
        &mut self,
        left: &String,
        right: &'loan_arg1 String,
        ignored: &String,
    ) {
        let _ = (&left, &ignored);
        {
            let __terrane_collection_argument_0 = right;
            self.items.append(__terrane_collection_argument_0);
        };
    }
    pub fn write<'loan_arg0, 'loan_arg2: 'loan_arg0>(
        &self,
        target: &mut terrane_collection_support::List<&'loan_arg0 String>,
        left: &String,
        right: &'loan_arg2 String,
        ignored: &String,
    ) {
        let _ = (&left, &ignored);
        {
            let __terrane_collection_argument_0 = right;
            target.append(__terrane_collection_argument_0);
        };
    }
    pub fn select<'loan_arg1: 'loan_result, 'loan_result>(
        &self,
        left: &String,
        right: &'loan_arg1 String,
        ignored: &String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        let _ = (&left, &ignored);
        return terrane_collection_support::List::<&String>::new(vec![right]);
    }
}
#[derive(Clone)]
pub struct StableStorage<'loan_fields> {
    pub items: terrane_collection_support::List<&'loan_fields String>,
}
impl<'loan_fields> StableStorage<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self {
            items: terrane_collection_support::List::<&String>::new(Vec::new()),
        }
    }
    pub fn retain<'loan_arg0: 'loan_fields>(
        &mut self,
        left: &'loan_arg0 String,
        right: &String,
        ignored: &String,
    ) {
        let _ = (&right, &ignored);
        {
            let __terrane_collection_argument_0 = left;
            self.items.append(__terrane_collection_argument_0);
        };
    }
    pub fn write<'loan_arg0, 'loan_arg1: 'loan_arg0>(
        &self,
        target: &mut terrane_collection_support::List<&'loan_arg0 String>,
        left: &'loan_arg1 String,
        right: &String,
        ignored: &String,
    ) {
        let _ = (&right, &ignored);
        {
            let __terrane_collection_argument_0 = left;
            target.append(__terrane_collection_argument_0);
        };
    }
    pub fn select<'loan_arg0: 'loan_result, 'loan_result>(
        &self,
        left: &'loan_arg0 String,
        right: &String,
        ignored: &String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        let _ = (&right, &ignored);
        return terrane_collection_support::List::<&String>::new(vec![left]);
    }
}
#[derive(Clone)]
pub enum Stable<'loan_fields> {
    Own(StableStorage<'loan_fields>),
    StableLeaf(StableLeaf<'loan_fields>),
}
impl<'loan_fields> Stable<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self::Own(StableStorage::terrane_construct())
    }
    pub fn retain<'loan_arg0: 'loan_fields>(
        &mut self,
        left: &'loan_arg0 String,
        right: &String,
        ignored: &String,
    ) {
        match self {
            Self::Own(value) => value.retain(left, right, ignored),
            Self::StableLeaf(value) => value.retain(left, right, ignored),
        }
    }
    pub fn write<'loan_arg0, 'loan_arg1: 'loan_arg0>(
        &self,
        target: &mut terrane_collection_support::List<&'loan_arg0 String>,
        left: &'loan_arg1 String,
        right: &String,
        ignored: &String,
    ) {
        match self {
            Self::Own(value) => value.write(target, left, right, ignored),
            Self::StableLeaf(value) => value.write(target, left, right, ignored),
        }
    }
    pub fn select<'loan_arg0: 'loan_result, 'loan_result>(
        &self,
        left: &'loan_arg0 String,
        right: &String,
        ignored: &String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        match self {
            Self::Own(value) => value.select(left, right, ignored),
            Self::StableLeaf(value) => value.select(left, right, ignored),
        }
    }
    pub fn terrane_field_items(
        &self,
    ) -> &terrane_collection_support::List<&'loan_fields String> {
        match self {
            Self::Own(value) => &value.items,
            Self::StableLeaf(value) => &value.items,
        }
    }
    pub fn terrane_field_items_mut(
        &mut self,
    ) -> &mut terrane_collection_support::List<&'loan_fields String> {
        match self {
            Self::Own(value) => &mut value.items,
            Self::StableLeaf(value) => &mut value.items,
        }
    }
}
#[derive(Clone)]
pub struct StableLeaf<'loan_fields> {
    pub items: terrane_collection_support::List<&'loan_fields String>,
}
impl<'loan_fields> StableLeaf<'loan_fields> {
    pub fn terrane_construct() -> Self {
        Self {
            items: terrane_collection_support::List::<&String>::new(Vec::new()),
        }
    }
    pub fn retain<'loan_arg0: 'loan_fields>(
        &mut self,
        left: &'loan_arg0 String,
        right: &String,
        ignored: &String,
    ) {
        let _ = (&right, &ignored);
        {
            let __terrane_collection_argument_0 = left;
            self.items.append(__terrane_collection_argument_0);
        };
    }
    pub fn write<'loan_arg0, 'loan_arg1: 'loan_arg0>(
        &self,
        target: &mut terrane_collection_support::List<&'loan_arg0 String>,
        left: &'loan_arg1 String,
        right: &String,
        ignored: &String,
    ) {
        let _ = (&right, &ignored);
        {
            let __terrane_collection_argument_0 = left;
            target.append(__terrane_collection_argument_0);
        };
    }
    pub fn select<'loan_arg0: 'loan_result, 'loan_result>(
        &self,
        left: &'loan_arg0 String,
        right: &String,
        ignored: &String,
    ) -> terrane_collection_support::List<&'loan_result String> {
        let _ = (&right, &ignored);
        return terrane_collection_support::List::<&String>::new(vec![left]);
    }
}
fn trial(receiver: Base<'_>) {
    let mut receiver: Base<'_> = receiver;
    let left: String;
    let right: String;
    let ignored: String;
    let first: &String;
    let second: &String;
    let skip: &String;
    let mut target: terrane_collection_support::List<&String>;
    let selected: terrane_collection_support::List<&String>;
    let moved: String;
    left = String::from("left");
    right = String::from("right");
    ignored = String::from("ignored");
    first = &left;
    second = &right;
    skip = &ignored;
    {
        let __terrane_shared_argument_0 = first;
        let __terrane_shared_argument_1 = second;
        let __terrane_shared_argument_2 = skip;
        receiver
            .retain(
                __terrane_shared_argument_0,
                __terrane_shared_argument_1,
                __terrane_shared_argument_2,
            )
    };
    target = terrane_collection_support::List::<&String>::new(Vec::new());
    {
        let __terrane_shared_argument_0 = &mut target;
        let __terrane_shared_argument_1 = first;
        let __terrane_shared_argument_2 = second;
        let __terrane_shared_argument_3 = skip;
        receiver
            .write(
                __terrane_shared_argument_0,
                __terrane_shared_argument_1,
                __terrane_shared_argument_2,
                __terrane_shared_argument_3,
            )
    };
    selected = {
        let __terrane_shared_argument_0 = skip;
        let __terrane_shared_argument_1 = second;
        let __terrane_shared_argument_2 = first;
        receiver
            .select(
                __terrane_shared_argument_2,
                __terrane_shared_argument_1,
                __terrane_shared_argument_0,
            )
    };
    moved = ignored;
    println!("{}", terrane_scalar_support::scalar_text(&moved));
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        0 /* terrane-site: case.trn:46:27-46:28 */); __terrane_raised(receiver
        .terrane_field_items().get_or_error(__terrane_index), 1 /* terrane-site: case.trn:46:12-46:29 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        2 /* terrane-site: case.trn:47:19-47:20 */); __terrane_raised(target
        .get_or_error(__terrane_index), 3 /* terrane-site: case.trn:47:12-47:21 */) })
    );
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        4 /* terrane-site: case.trn:48:21-48:22 */); __terrane_raised(selected
        .get_or_error(__terrane_index), 5 /* terrane-site: case.trn:48:12-48:23 */) })
    );
}
fn main() {
    let left: String;
    let right: String;
    let first: &String;
    let second: &String;
    let receiver: Stable<'_>;
    let selected: terrane_collection_support::List<&String>;
    let moved: String;
    trial(Base::terrane_construct());
    trial(Base::OverrideLeaf(OverrideLeaf::terrane_construct()));
    left = String::from("left");
    right = String::from("right");
    first = &left;
    second = &right;
    receiver = Stable::StableLeaf(StableLeaf::terrane_construct());
    selected = {
        let __terrane_shared_argument_0 = first;
        let __terrane_shared_argument_1 = second;
        let __terrane_shared_argument_2 = first;
        receiver
            .select(
                __terrane_shared_argument_0,
                __terrane_shared_argument_1,
                __terrane_shared_argument_2,
            )
    };
    moved = right;
    println!("{}", terrane_scalar_support::scalar_text(&moved));
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        6 /* terrane-site: case.trn:61:21-61:22 */); __terrane_raised(selected
        .get_or_error(__terrane_index), 7 /* terrane-site: case.trn:61:12-61:23 */) })
    );
}
