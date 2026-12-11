//! Primitive identity and the Terrane spellings that preserve a native scalar boundary.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Primitive {
    Bool,
    Str,
    Float32,
    Float64,
    Char,
    // The compiler has a distinct adaptive-int path for native i64.
    Signed64,
    FixedInteger(&'static str),
    PointerInteger,
    Unit,
}

impl Primitive {
    /// Classify Rustdoc's native primitive name, not a nominal path.
    #[must_use]
    pub fn classify(name: &str) -> Option<Self> {
        Some(match name {
            "bool" => Self::Bool,
            "str" => Self::Str,
            "f32" => Self::Float32,
            "f64" => Self::Float64,
            "char" => Self::Char,
            "i64" => Self::Signed64,
            "i8" => Self::FixedInteger("int8"),
            "i16" => Self::FixedInteger("int16"),
            "i32" => Self::FixedInteger("int32"),
            "i128" => Self::FixedInteger("int128"),
            "u8" => Self::FixedInteger("uint8"),
            "u16" => Self::FixedInteger("uint16"),
            "u32" => Self::FixedInteger("uint32"),
            "u64" => Self::FixedInteger("uint64"),
            "u128" => Self::FixedInteger("uint128"),
            "isize" | "usize" => Self::PointerInteger,
            "unit" => Self::Unit,
            _ => return None,
        })
    }

    #[must_use]
    pub fn fixed_integer_spelling(self) -> Option<&'static str> {
        match self {
            Self::Signed64 => Some("int64"),
            Self::FixedInteger(spelling) => Some(spelling),
            _ => None,
        }
    }

    /// A faithful standalone scalar type, also valid in an invariant slot.
    #[must_use]
    pub fn exact_spelling(self) -> Option<&'static str> {
        match self {
            Self::Bool => Some("bool"),
            Self::Float32 => Some("float32"),
            Self::Float64 => Some("float64"),
            _ => self.fixed_integer_spelling(),
        }
    }

    /// A converted owned success value, not an exact native type argument or
    /// pointee. Every Rust char yields a string; not every string is a char,
    /// and standalone function signatures cannot record the checked input edge.
    #[must_use]
    pub fn result_only_spelling(self) -> Option<&'static str> {
        match self {
            Self::Char => Some("string"),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Primitive;

    #[test]
    fn portable_primitives_have_exact_width_and_signedness() {
        for (rust, terrane) in [
            ("bool", "bool"),
            ("f32", "float32"),
            ("f64", "float64"),
            ("i8", "int8"),
            ("i16", "int16"),
            ("i32", "int32"),
            ("i64", "int64"),
            ("i128", "int128"),
            ("u8", "uint8"),
            ("u16", "uint16"),
            ("u32", "uint32"),
            ("u64", "uint64"),
            ("u128", "uint128"),
        ] {
            let primitive = Primitive::classify(rust).unwrap();
            assert_eq!(primitive.exact_spelling(), Some(terrane));
            assert_eq!(primitive.result_only_spelling(), None);
        }
        assert_eq!(Primitive::classify("i64"), Some(Primitive::Signed64));
        assert_ne!(Primitive::classify("u64"), Some(Primitive::Signed64));
    }

    #[test]
    fn contextual_and_target_sized_types_do_not_gain_exact_spellings() {
        for rust in ["isize", "usize", "str", "char", "unit"] {
            let primitive = Primitive::classify(rust).unwrap();
            assert_eq!(primitive.exact_spelling(), None);
            assert_eq!(
                primitive.result_only_spelling(),
                (rust == "char").then_some("string")
            );
        }
        assert_eq!(Primitive::classify("char"), Some(Primitive::Char));
        assert_eq!(Primitive::classify("String"), None);
        assert_eq!(Primitive::classify("f16"), None);
    }
}
