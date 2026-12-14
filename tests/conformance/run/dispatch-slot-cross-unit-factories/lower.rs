// Generated deterministically by Terrane <version>.
// Source: base-classes/grand.trn
// Namespace: base-classes
fn base_label() -> String {
    return String::from("grand");
}
#[derive(Clone)]
pub struct GrandStorage {}
impl GrandStorage {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn identify(&self) -> String {
        return base_label();
    }
}
#[derive(Clone)]
pub enum Grand {
    Own(GrandStorage),
    Parent(Parent),
    Leaf(Leaf),
}
impl Grand {
    pub fn terrane_construct() -> Self {
        Self::Own(GrandStorage::terrane_construct())
    }
    pub fn terrane_static_make_base() -> Grand {
        return Grand::terrane_construct();
    }
    pub fn terrane_static_make_self(other: bool) -> Grand {
        if other {
            return Grand::terrane_construct();
        }
        return Grand::terrane_construct();
    }
    pub fn terrane_static_make_choice(derive: bool) -> Grand {
        if derive {
            return Grand::terrane_construct();
        }
        return Grand::terrane_construct();
    }
    pub fn identify(&self) -> String {
        match self {
            Self::Own(value) => value.identify(),
            Self::Parent(value) => value.identify(),
            Self::Leaf(value) => value.identify(),
        }
    }
}
#[derive(Clone)]
pub struct DelegatingStorage {}
impl DelegatingStorage {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn identify(&self) -> String {
        return String::from("delegating");
    }
}
#[derive(Clone)]
pub enum Delegating {
    Own(DelegatingStorage),
    DelegationMiddle(DelegationMiddle),
    DelegationSibling(DelegationSibling),
    DelegatedLeaf(DelegatedLeaf),
    ExplicitLeaf(ExplicitLeaf),
}
impl Delegating {
    pub fn terrane_construct() -> Self {
        Self::Own(DelegatingStorage::terrane_construct())
    }
    pub fn terrane_static_fresh() -> Delegating {
        return Delegating::terrane_construct();
    }
    pub fn terrane_static_forward() -> Delegating {
        return Delegating::terrane_static_fresh();
    }
    pub fn terrane_static_make(derived: bool) -> Delegating {
        if derived {
            return Delegating::terrane_static_forward();
        }
        return Delegating::terrane_construct();
    }
    pub fn terrane_static_via_value() -> Delegating {
        let maker: std::sync::Arc<dyn Fn() -> Delegating + Send + Sync>;
        maker = std::sync::Arc::new(Delegating::terrane_static_fresh);
        return maker();
    }
    pub fn terrane_static_mixed_sibling(derived: bool) -> Delegating {
        if derived {
            return Delegating::terrane_static_fresh();
        }
        return Delegating::DelegationSibling(DelegationSibling::terrane_construct());
    }
    pub fn identify(&self) -> String {
        match self {
            Self::Own(value) => value.identify(),
            Self::DelegationMiddle(value) => value.identify(),
            Self::DelegationSibling(value) => value.identify(),
            Self::DelegatedLeaf(value) => value.identify(),
            Self::ExplicitLeaf(value) => value.identify(),
        }
    }
}
#[derive(Clone)]
pub struct DelegationSibling {}
impl DelegationSibling {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn identify(&self) -> String {
        return String::from("sibling");
    }
    pub fn terrane_static_fresh() -> DelegationSibling {
        return DelegationSibling::terrane_construct();
    }
    pub fn terrane_static_forward() -> Delegating {
        return (|| Delegating::DelegationSibling(
            DelegationSibling::terrane_static_fresh(),
        ))();
    }
    pub fn terrane_static_make(derived: bool) -> Delegating {
        if derived {
            return DelegationSibling::terrane_static_forward();
        }
        return Delegating::terrane_construct();
    }
    pub fn terrane_static_via_value() -> Delegating {
        let maker: std::sync::Arc<dyn Fn() -> Delegating + Send + Sync>;
        maker = std::sync::Arc::new(|| Delegating::DelegationSibling(
            DelegationSibling::terrane_static_fresh(),
        ));
        return maker();
    }
    pub fn terrane_static_mixed_sibling(derived: bool) -> Delegating {
        if derived {
            return (|| Delegating::DelegationSibling(
                DelegationSibling::terrane_static_fresh(),
            ))();
        }
        return Delegating::DelegationSibling(DelegationSibling::terrane_construct());
    }
}
#[derive(Clone)]
pub struct LocalOriginStorage {}
impl LocalOriginStorage {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn identify(&self) -> String {
        return String::from("local-origin");
    }
}
#[derive(Clone)]
pub enum LocalOrigin {
    Own(LocalOriginStorage),
    LocalLeaf(LocalLeaf),
}
impl LocalOrigin {
    pub fn terrane_construct() -> Self {
        Self::Own(LocalOriginStorage::terrane_construct())
    }
    pub fn terrane_static_inferred() -> LocalOrigin {
        let made: LocalOrigin;
        let saved: LocalOrigin;
        made = LocalOrigin::terrane_construct();
        saved = made;
        return saved;
    }
    pub fn terrane_static_declared(derived: bool) -> LocalOrigin {
        let made: LocalOrigin;
        made = LocalOrigin::terrane_construct();
        if derived {
            return made;
        }
        return LocalOrigin::terrane_construct();
    }
    pub fn identify(&self) -> String {
        match self {
            Self::Own(value) => value.identify(),
            Self::LocalLeaf(value) => value.identify(),
        }
    }
}
#[derive(Clone)]
pub struct StructuredOriginStorage {
    pub score: terrane_int_support::Int,
}
impl StructuredOriginStorage {
    pub fn terrane_construct() -> Self {
        Self {
            score: terrane_int_support::Int::from(0_i128),
        }
    }
    pub fn identify(&self) -> String {
        return String::from("structured-origin");
    }
}
#[derive(Clone)]
pub enum StructuredOrigin {
    Own(StructuredOriginStorage),
    StructuredChild(StructuredChild),
    StructuredLeaf(StructuredLeaf),
}
impl StructuredOrigin {
    pub fn terrane_construct() -> Self {
        Self::Own(StructuredOriginStorage::terrane_construct())
    }
    pub fn terrane_static_decorated() -> StructuredOrigin {
        return {
            let mut instance = StructuredOrigin::terrane_construct();
            {
                let __terrane_value: terrane_int_support::Int = terrane_int_support::Int::from(
                    4_i128,
                );
                *instance.terrane_field_score_mut() = __terrane_value;
            }
            instance
        };
    }
    pub fn terrane_static_via_local() -> StructuredOrigin {
        let made: StructuredOrigin;
        made = {
            let mut instance = StructuredOrigin::terrane_construct();
            {
                let __terrane_value: terrane_int_support::Int = terrane_int_support::Int::from(
                    9_i128,
                );
                *instance.terrane_field_score_mut() = __terrane_value;
            }
            instance
        };
        return made;
    }
    pub fn identify(&self) -> String {
        match self {
            Self::Own(value) => value.identify(),
            Self::StructuredChild(value) => value.identify(),
            Self::StructuredLeaf(value) => value.identify(),
        }
    }
    pub fn terrane_field_score(&self) -> &terrane_int_support::Int {
        match self {
            Self::Own(value) => &value.score,
            Self::StructuredChild(value) => &value.score,
            Self::StructuredLeaf(value) => value.terrane_field_score(),
        }
    }
    pub fn terrane_field_score_mut(&mut self) -> &mut terrane_int_support::Int {
        match self {
            Self::Own(value) => &mut value.score,
            Self::StructuredChild(value) => &mut value.score,
            Self::StructuredLeaf(value) => value.terrane_field_score_mut(),
        }
    }
}
// Source: base-classes/parent.trn
// Namespace: base-classes
#[derive(Clone)]
pub struct Parent {}
impl Parent {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn identify(&self) -> String {
        return String::from("parent");
    }
    pub fn terrane_static_make_base() -> Grand {
        return Grand::terrane_construct();
    }
    pub fn terrane_static_make_self(other: bool) -> Parent {
        if other {
            return Parent::terrane_construct();
        }
        return Parent::terrane_construct();
    }
    pub fn terrane_static_make_choice(derive: bool) -> Grand {
        if derive {
            return Grand::Parent(Parent::terrane_construct());
        }
        return Grand::terrane_construct();
    }
}
#[derive(Clone)]
pub struct DelegationMiddle {}
impl DelegationMiddle {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn identify(&self) -> String {
        return String::from("delegation-middle");
    }
    pub fn terrane_static_fresh() -> DelegationMiddle {
        return DelegationMiddle::terrane_construct();
    }
    pub fn terrane_static_forward() -> Delegating {
        return (|| Delegating::DelegationMiddle(
            DelegationMiddle::terrane_static_fresh(),
        ))();
    }
    pub fn terrane_static_make(derived: bool) -> Delegating {
        if derived {
            return DelegationMiddle::terrane_static_forward();
        }
        return Delegating::terrane_construct();
    }
    pub fn terrane_static_via_value() -> Delegating {
        let maker: std::sync::Arc<dyn Fn() -> Delegating + Send + Sync>;
        maker = std::sync::Arc::new(|| Delegating::DelegationMiddle(
            DelegationMiddle::terrane_static_fresh(),
        ));
        return maker();
    }
    pub fn terrane_static_mixed_sibling(derived: bool) -> Delegating {
        if derived {
            return (|| Delegating::DelegationMiddle(
                DelegationMiddle::terrane_static_fresh(),
            ))();
        }
        return Delegating::DelegationSibling(DelegationSibling::terrane_construct());
    }
}
// Source: derived-classes/leaf.trn
// Namespace: derived-classes
#[derive(Clone)]
pub struct Leaf {}
impl Leaf {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn identify(&self) -> String {
        return String::from("leaf");
    }
    pub fn leaf_only(&self) -> String {
        return String::from("leaf-only");
    }
    pub fn terrane_static_make_base() -> Grand {
        return Grand::terrane_construct();
    }
    pub fn terrane_static_make_self(other: bool) -> Leaf {
        if other {
            return Leaf::terrane_construct();
        }
        return Leaf::terrane_construct();
    }
    pub fn terrane_static_make_choice(derive: bool) -> Grand {
        if derive {
            return Grand::Leaf(Leaf::terrane_construct());
        }
        return Grand::terrane_construct();
    }
}
#[derive(Clone)]
pub struct DelegatedLeaf {}
impl DelegatedLeaf {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn identify(&self) -> String {
        return String::from("delegated-leaf");
    }
    pub fn terrane_static_fresh() -> DelegatedLeaf {
        return DelegatedLeaf::terrane_construct();
    }
    pub fn terrane_static_forward() -> Delegating {
        return (|| Delegating::DelegatedLeaf(DelegatedLeaf::terrane_static_fresh()))();
    }
    pub fn terrane_static_make(derived: bool) -> Delegating {
        if derived {
            return DelegatedLeaf::terrane_static_forward();
        }
        return Delegating::terrane_construct();
    }
    pub fn terrane_static_via_value() -> Delegating {
        let maker: std::sync::Arc<dyn Fn() -> Delegating + Send + Sync>;
        maker = std::sync::Arc::new(|| Delegating::DelegatedLeaf(
            DelegatedLeaf::terrane_static_fresh(),
        ));
        return maker();
    }
    pub fn terrane_static_mixed_sibling(derived: bool) -> Delegating {
        if derived {
            return (|| Delegating::DelegatedLeaf(
                DelegatedLeaf::terrane_static_fresh(),
            ))();
        }
        return Delegating::DelegationSibling(DelegationSibling::terrane_construct());
    }
}
#[derive(Clone)]
pub struct ExplicitLeaf {}
impl ExplicitLeaf {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn identify(&self) -> String {
        return String::from("delegation-middle");
    }
    pub fn terrane_static_fresh() -> Delegating {
        return Delegating::terrane_construct();
    }
    pub fn terrane_static_forward() -> Delegating {
        return ExplicitLeaf::terrane_static_fresh();
    }
    pub fn terrane_static_make(derived: bool) -> Delegating {
        if derived {
            return ExplicitLeaf::terrane_static_forward();
        }
        return Delegating::terrane_construct();
    }
    pub fn terrane_static_via_value() -> Delegating {
        let maker: std::sync::Arc<dyn Fn() -> Delegating + Send + Sync>;
        maker = std::sync::Arc::new(ExplicitLeaf::terrane_static_fresh);
        return maker();
    }
    pub fn terrane_static_mixed_sibling(derived: bool) -> Delegating {
        if derived {
            return ExplicitLeaf::terrane_static_fresh();
        }
        return Delegating::DelegationSibling(DelegationSibling::terrane_construct());
    }
}
#[derive(Clone)]
pub struct LocalLeaf {}
impl LocalLeaf {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn identify(&self) -> String {
        return String::from("local-leaf");
    }
    pub fn terrane_static_inferred() -> LocalOrigin {
        let made: LocalOrigin;
        let saved: LocalOrigin;
        made = LocalOrigin::LocalLeaf(LocalLeaf::terrane_construct());
        saved = made;
        return saved;
    }
    pub fn terrane_static_declared(derived: bool) -> LocalOrigin {
        let made: LocalOrigin;
        made = LocalOrigin::LocalLeaf(LocalLeaf::terrane_construct());
        if derived {
            return made;
        }
        return LocalOrigin::terrane_construct();
    }
}
#[derive(Clone)]
pub struct StructuredLeafStorage {
    pub score: terrane_int_support::Int,
}
impl StructuredLeafStorage {
    pub fn terrane_construct() -> Self {
        Self {
            score: terrane_int_support::Int::from(0_i128),
        }
    }
    pub fn identify(&self) -> String {
        return String::from("structured-leaf");
    }
    pub fn leaf_score(&self) -> terrane_int_support::Int {
        return self.score.clone();
    }
}
#[derive(Clone)]
pub enum StructuredLeaf {
    Own(StructuredLeafStorage),
    StructuredChild(StructuredChild),
}
impl StructuredLeaf {
    pub fn terrane_construct() -> Self {
        Self::Own(StructuredLeafStorage::terrane_construct())
    }
    pub fn terrane_static_decorated() -> StructuredLeaf {
        return {
            let mut instance = StructuredLeaf::terrane_construct();
            {
                let __terrane_value: terrane_int_support::Int = terrane_int_support::Int::from(
                    4_i128,
                );
                *instance.terrane_field_score_mut() = __terrane_value;
            }
            instance
        };
    }
    pub fn terrane_static_via_local() -> StructuredOrigin {
        let made: StructuredOrigin;
        made = StructuredOrigin::StructuredLeaf({
            let mut instance = StructuredLeaf::terrane_construct();
            {
                let __terrane_value: terrane_int_support::Int = terrane_int_support::Int::from(
                    9_i128,
                );
                *instance.terrane_field_score_mut() = __terrane_value;
            }
            instance
        });
        return made;
    }
    pub fn identify(&self) -> String {
        match self {
            Self::Own(value) => value.identify(),
            Self::StructuredChild(value) => value.identify(),
        }
    }
    pub fn leaf_score(&self) -> terrane_int_support::Int {
        match self {
            Self::Own(value) => value.leaf_score(),
            Self::StructuredChild(value) => value.leaf_score(),
        }
    }
    pub fn terrane_field_score(&self) -> &terrane_int_support::Int {
        match self {
            Self::Own(value) => &value.score,
            Self::StructuredChild(value) => &value.score,
        }
    }
    pub fn terrane_field_score_mut(&mut self) -> &mut terrane_int_support::Int {
        match self {
            Self::Own(value) => &mut value.score,
            Self::StructuredChild(value) => &mut value.score,
        }
    }
}
#[derive(Clone)]
pub struct StructuredChild {
    pub score: terrane_int_support::Int,
}
impl StructuredChild {
    pub fn terrane_construct() -> Self {
        Self {
            score: terrane_int_support::Int::from(0_i128),
        }
    }
    pub fn identify(&self) -> String {
        return String::from("structured-leaf");
    }
    pub fn leaf_score(&self) -> terrane_int_support::Int {
        return self.score.clone();
    }
    pub fn terrane_static_decorated() -> StructuredChild {
        return {
            let mut instance = StructuredChild::terrane_construct();
            {
                let __terrane_value: terrane_int_support::Int = terrane_int_support::Int::from(
                    4_i128,
                );
                instance.score = __terrane_value;
            }
            instance
        };
    }
    pub fn terrane_static_via_local() -> StructuredOrigin {
        let made: StructuredOrigin;
        made = StructuredOrigin::StructuredChild({
            let mut instance = StructuredChild::terrane_construct();
            {
                let __terrane_value: terrane_int_support::Int = terrane_int_support::Int::from(
                    9_i128,
                );
                instance.score = __terrane_value;
            }
            instance
        });
        return made;
    }
}
// Source: src/main.trn
// Namespace: app
fn main() {
    let base: Grand;
    let cross: Grand;
    let late: Leaf;
    let choice_base: Grand;
    let choice_leaf: Grand;
    let delegated: Delegating;
    let explicit: Delegating;
    let selected: Delegating;
    let sibling: Delegating;
    let self_result: Delegating;
    let overridden: Delegating;
    let captured_override: Delegating;
    let inferred: LocalOrigin;
    let declared: LocalOrigin;
    let nominal: LocalOrigin;
    let structured: StructuredLeaf;
    let through_local: StructuredOrigin;
    base = Parent::terrane_static_make_base();
    cross = Leaf::terrane_static_make_base();
    late = Leaf::terrane_static_make_self(true);
    choice_base = Leaf::terrane_static_make_choice(false);
    choice_leaf = Leaf::terrane_static_make_choice(true);
    println!(
        "{}{}{}{}{}", terrane_scalar_support::scalar_text(&base.identify()),
        terrane_scalar_support::scalar_text(&cross.identify()),
        terrane_scalar_support::scalar_text(&late.leaf_only()),
        terrane_scalar_support::scalar_text(&choice_base.identify()),
        terrane_scalar_support::scalar_text(&choice_leaf.identify())
    );
    delegated = DelegatedLeaf::terrane_static_make(true);
    explicit = DelegatedLeaf::terrane_static_make(false);
    selected = DelegatedLeaf::terrane_static_via_value();
    sibling = DelegatedLeaf::terrane_static_mixed_sibling(false);
    self_result = DelegatedLeaf::terrane_static_mixed_sibling(true);
    println!(
        "{}{}{}{}{}{}{}{}{}", terrane_scalar_support::scalar_text(&delegated.identify()),
        String::from("/"), terrane_scalar_support::scalar_text(&explicit.identify()),
        String::from("/"), terrane_scalar_support::scalar_text(&selected.identify()),
        String::from("/"), terrane_scalar_support::scalar_text(&sibling.identify()),
        String::from("/"), terrane_scalar_support::scalar_text(&self_result.identify())
    );
    overridden = ExplicitLeaf::terrane_static_make(true);
    captured_override = ExplicitLeaf::terrane_static_via_value();
    println!(
        "{}{}{}", terrane_scalar_support::scalar_text(&overridden.identify()),
        String::from("/"), terrane_scalar_support::scalar_text(&captured_override
        .identify())
    );
    inferred = LocalLeaf::terrane_static_inferred();
    declared = LocalLeaf::terrane_static_declared(true);
    nominal = LocalLeaf::terrane_static_declared(false);
    println!(
        "{}{}{}{}{}", terrane_scalar_support::scalar_text(&inferred.identify()),
        String::from("/"), terrane_scalar_support::scalar_text(&declared.identify()),
        String::from("/"), terrane_scalar_support::scalar_text(&nominal.identify())
    );
    structured = StructuredLeaf::terrane_static_decorated();
    through_local = StructuredLeaf::terrane_static_via_local();
    println!(
        "{}{}{}{}{}", terrane_scalar_support::scalar_text(&structured.leaf_score()),
        String::from("/"), terrane_scalar_support::scalar_text(&through_local
        .identify()), String::from("/"),
        terrane_scalar_support::scalar_text(&through_local.terrane_field_score().clone())
    );
}
