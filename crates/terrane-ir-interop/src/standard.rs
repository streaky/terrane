//! Native identities and payload boundaries for owned `String`, `Option` and `Result`.

use rustdoc_types::{GenericArg, GenericArgs, Type};

/// Canonical standard owners, classified after native name resolution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StandardOwner {
    String,
    Option,
    Result,
}

impl StandardOwner {
    /// Pass the resolved owner path, not the local spelling of an import.
    #[must_use]
    pub fn from_path<'a>(path: impl IntoIterator<Item = &'a str>) -> Option<Self> {
        match classify(path) {
            Some(OwnerPath::Standard(owner)) => Some(owner),
            _ => None,
        }
    }
}

/// Containers recognized by compiler return projection after alias expansion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReturnContainer {
    Option,
    Result,
}

impl ReturnContainer {
    /// In addition to actual `Result`, resolve standard I/O aliases for which
    /// the compiler may not have a Rustdoc alias definition. This exception
    /// does not make those aliases canonical `Result` owners for standalone IR.
    #[must_use]
    pub fn from_path<'a>(path: impl IntoIterator<Item = &'a str>) -> Option<Self> {
        match classify(path) {
            Some(OwnerPath::Standard(StandardOwner::Option)) => Some(Self::Option),
            Some(OwnerPath::Standard(StandardOwner::Result) | OwnerPath::IoResultAlias) => {
                Some(Self::Result)
            }
            _ => None,
        }
    }
}

/// Public Rust spelling of the standard network types declared in `core`.
/// Match complete owners so a foreign type with the same leaf never joins them.
#[must_use]
pub fn network_owner(path: &str) -> Option<&'static str> {
    match path {
        "core::net::socket_addr::SocketAddr" | "core::net::SocketAddr" | "std::net::SocketAddr" => {
            Some("std::net::SocketAddr")
        }
        "core::net::ip_addr::IpAddr" | "core::net::IpAddr" | "std::net::IpAddr" => {
            Some("std::net::IpAddr")
        }
        "core::net::ip_addr::Ipv4Addr" | "core::net::Ipv4Addr" | "std::net::Ipv4Addr" => {
            Some("std::net::Ipv4Addr")
        }
        "core::net::ip_addr::Ipv6Addr" | "core::net::Ipv6Addr" | "std::net::Ipv6Addr" => {
            Some("std::net::Ipv6Addr")
        }
        _ => None,
    }
}

/// The compiler's conversion-impl probe also recognizes the expanded
/// `std::string::string::String` facade spelling; ordinary value projection does not.
#[must_use]
pub fn is_string_conversion_argument<'a>(path: impl IntoIterator<Item = &'a str>) -> bool {
    matches!(
        classify(path),
        Some(OwnerPath::Standard(StandardOwner::String) | OwnerPath::StringConversionFacade)
    )
}

enum OwnerPath {
    Standard(StandardOwner),
    IoResultAlias,
    StringConversionFacade,
}

fn classify<'a>(path: impl IntoIterator<Item = &'a str>) -> Option<OwnerPath> {
    let mut path = path.into_iter();
    let owner = match (path.next()?, path.next()?, path.next()?, path.next()) {
        ("alloc" | "std", "string", "String", None) => StandardOwner::String,
        ("core" | "std", "option", "Option", None) => StandardOwner::Option,
        ("core" | "std", "result", "Result", None) => StandardOwner::Result,
        ("core" | "std", "io", "Result", None) => return Some(OwnerPath::IoResultAlias),
        ("core" | "std", "io", "error", Some("Result")) if path.next().is_none() => {
            return Some(OwnerPath::IoResultAlias);
        }
        ("std", "string", "string", Some("String")) if path.next().is_none() => {
            return Some(OwnerPath::StringConversionFacade);
        }
        _ => return None,
    };
    Some(OwnerPath::Standard(owner))
}

/// How the producer consumes arguments of an already identified standard container.
#[derive(Clone, Copy)]
pub enum TypeArguments<'a> {
    /// Standalone IR needs the exact positional arguments, validated by the
    /// caller to have no additional notation or associated constraints.
    Exact(&'a [GenericArg]),
    /// Legacy compiler projection selects only type entries and can receive an
    /// I/O `Result` alias with an implicit error type.
    TypeEntries(Option<&'a GenericArgs>),
}

impl<'a> TypeArguments<'a> {
    /// Select the value carried by `Some`, leaving absence distinct.
    #[must_use]
    pub fn optional_value(self) -> Option<&'a Type> {
        match self {
            Self::Exact(_) => self.single_optional_value(),
            Self::TypeEntries(args) => type_entries(args).next(),
        }
    }

    /// Borrowed carriers and exact interfaces require one payload type.
    /// Legacy owned projection may instead use the first type entry.
    #[must_use]
    pub fn single_optional_value(self) -> Option<&'a Type> {
        match self {
            Self::Exact([GenericArg::Type(inner)]) => Some(inner),
            Self::TypeEntries(args) => {
                let mut types = type_entries(args);
                let value = types.next()?;
                types.next().is_none().then_some(value)
            }
            Self::Exact(_) => None,
        }
    }
}

pub(crate) fn type_entries(args: Option<&GenericArgs>) -> impl Iterator<Item = &Type> {
    let args = match args {
        Some(GenericArgs::AngleBracketed { args, .. }) => args.as_slice(),
        _ => &[],
    };
    args.iter().filter_map(|arg| match arg {
        GenericArg::Type(ty) => Some(ty),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustdoc_types::{Id, Path};

    #[test]
    fn canonical_and_public_paths_preserve_standard_owner_identity() {
        for (paths, owner) in [
            (
                ["alloc::string::String", "std::string::String"],
                StandardOwner::String,
            ),
            (
                ["core::option::Option", "std::option::Option"],
                StandardOwner::Option,
            ),
            (
                ["core::result::Result", "std::result::Result"],
                StandardOwner::Result,
            ),
        ] {
            for path in paths {
                assert_eq!(StandardOwner::from_path(path.split("::")), Some(owner));
            }
        }
        for path in [
            "app::result::Result",
            "Result",
            "app::String",
            "std::option::Option::Some",
        ] {
            assert_eq!(StandardOwner::from_path(path.split("::")), None);
            assert_eq!(ReturnContainer::from_path(path.split("::")), None);
            assert!(!is_string_conversion_argument(path.split("::")));
        }
    }

    #[test]
    fn legacy_alias_paths_are_not_broader_canonical_identities() {
        for path in [
            "std::io::Result",
            "std::io::error::Result",
            "core::io::Result",
            "core::io::error::Result",
        ] {
            assert_eq!(StandardOwner::from_path(path.split("::")), None);
            assert_eq!(
                ReturnContainer::from_path(path.split("::")),
                Some(ReturnContainer::Result)
            );
        }
        let facade = "std::string::string::String";
        assert_eq!(StandardOwner::from_path(facade.split("::")), None);
        assert!(is_string_conversion_argument(facade.split("::")));
        assert!(!is_string_conversion_argument(
            "std::string::string::String::other".split("::")
        ));
    }

    #[test]
    fn optional_and_fallible_payloads_are_not_flattened() {
        let value = Type::Primitive("bool".into());
        let error = Type::Primitive("i64".into());
        let nested = |id, args: Vec<Type>| {
            Type::ResolvedPath(Path {
                id: Id(id),
                path: "LocalAlias".to_owned(),
                args: Some(Box::new(GenericArgs::AngleBracketed {
                    args: args.into_iter().map(GenericArg::Type).collect(),
                    constraints: Vec::new(),
                })),
            })
        };
        let optional = nested(1, vec![value.clone()]);
        let fallible = nested(2, vec![value, error.clone()]);
        let optional_fallible = [GenericArg::Type(fallible.clone())];
        let fallible_optional = [
            GenericArg::Type(optional.clone()),
            GenericArg::Type(error.clone()),
        ];
        assert_eq!(
            TypeArguments::Exact(&optional_fallible).optional_value(),
            Some(&fallible)
        );
        assert_eq!(
            crate::errors::interface_parts(&fallible_optional).unwrap(),
            (&optional, &error),
        );
        let Type::ResolvedPath(path) = &fallible else {
            unreachable!()
        };
        let args = TypeArguments::TypeEntries(path.args.as_deref());
        assert_eq!(args.single_optional_value(), None);
        assert_eq!(args.optional_value(), Some(&Type::Primitive("bool".into())));
    }

    #[test]
    fn an_implicit_error_is_only_available_to_legacy_alias_projection() {
        let success = Type::Primitive("bool".into());
        let args = vec![GenericArg::Type(success.clone())];
        assert!(crate::errors::interface_parts(&args).is_err());
        let args = GenericArgs::AngleBracketed {
            args,
            constraints: Vec::new(),
        };
        assert_eq!(
            crate::errors::Placement::Direct
                .compiler_parts(TypeArguments::TypeEntries(Some(&args)))
                .unwrap(),
            crate::errors::ResultParts {
                success: &success,
                error: None,
            },
        );
    }
}
