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
// Source: src/main.trn
// Namespace: app
fn main() {
    let base: Grand;
    let cross: Grand;
    let late: Leaf;
    let choice_base: Grand;
    let choice_leaf: Grand;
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
}
