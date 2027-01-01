use proc_macro2::{TokenStream, TokenTree};
use quote::ToTokens as _;
use std::fmt::Write as _;
use syn::fold::Fold as _;
use syn::parse::Parser as _;

use crate::Span;

mod free_values;
pub(crate) use free_values::{
    rust_free_value_identifiers, rust_mutably_borrowed_value_identifiers,
};

pub(crate) fn is_rust_keyword(name: &str) -> bool {
    matches!(
        name,
        "abstract"
            | "as"
            | "async"
            | "await"
            | "become"
            | "box"
            | "break"
            | "const"
            | "continue"
            | "crate"
            | "do"
            | "dyn"
            | "else"
            | "enum"
            | "extern"
            | "false"
            | "final"
            | "fn"
            | "for"
            | "gen"
            | "if"
            | "impl"
            | "in"
            | "let"
            | "loop"
            | "macro"
            | "match"
            | "mod"
            | "move"
            | "mut"
            | "override"
            | "priv"
            | "pub"
            | "ref"
            | "return"
            | "self"
            | "Self"
            | "static"
            | "struct"
            | "super"
            | "trait"
            | "true"
            | "try"
            | "type"
            | "typeof"
            | "unsafe"
            | "unsized"
            | "use"
            | "virtual"
            | "where"
            | "while"
            | "yield"
    )
}

/// Native member names retain Rust spelling, unlike mangled Terrane names.
/// Tuple indexes and existing raw identifiers need no additional transformation.
pub(crate) fn native_member_name(name: &str) -> std::borrow::Cow<'_, str> {
    if is_rust_keyword(name) {
        std::borrow::Cow::Owned(format!("r#{name}"))
    } else {
        std::borrow::Cow::Borrowed(name)
    }
}

pub(crate) fn rust_associated_type_bound(
    trait_path: &str,
    arguments: impl IntoIterator<Item = String>,
    member: &str,
    result: &str,
) -> Option<String> {
    let mut path = syn::parse_str::<syn::Path>(trait_path).ok()?;
    let segment = path.segments.last_mut()?;
    if !matches!(segment.arguments, syn::PathArguments::None) {
        return None;
    }
    let mut args = syn::punctuated::Punctuated::new();
    for argument in arguments {
        args.push(syn::GenericArgument::Type(syn::parse_str(&argument).ok()?));
    }
    args.push(syn::GenericArgument::AssocType(syn::AssocType {
        ident: syn::parse_str(member).ok()?,
        generics: None,
        eq_token: syn::token::Eq::default(),
        ty: syn::parse_str(result).ok()?,
    }));
    segment.arguments = syn::PathArguments::AngleBracketed(syn::AngleBracketedGenericArguments {
        colon2_token: None,
        lt_token: syn::token::Lt::default(),
        args,
        gt_token: syn::token::Gt::default(),
    });
    Some(path.to_token_stream().to_string())
}

/// Derives an operation label from a Rust path, including UFCS receiver paths.
pub(crate) fn rust_callable_origin(rust: &str) -> Option<(String, String)> {
    let (receiver, mut path) = syn::parse_str::<syn::ExprPath>(rust)
        .map(|expression| (expression.qself, expression.path))
        .or_else(|_| syn::parse_str::<syn::TypePath>(rust).map(|path| (path.qself, path.path)))
        .ok()?;
    let method = path.segments.pop()?.into_value().ident;
    path.segments.pop_punct();
    let owner = receiver.map_or_else(
        || rust_type_constructor(&path.to_token_stream().to_string()),
        |receiver| rust_type_constructor(&receiver.ty.to_token_stream().to_string()),
    )?;
    let dependency = owner.split("::").next()?.trim().to_owned();
    Some((dependency, format!("{owner}::{method}")))
}

/// Collects every identifier token from a Rust fragment without performing Rust name resolution.
///
/// This is deliberately a conservative syntactic inventory: path segments, field names, macro
/// names and arguments, type names, and declarations are indistinguishable from free value
/// references here. Callers may use a match to preserve or reject access conservatively, but must
/// not treat it as proof that the fragment resolves to a particular Terrane binding.
pub(crate) fn rust_syntactic_identifiers(rust: &str) -> std::collections::BTreeSet<String> {
    fn collect(tokens: TokenStream, identifiers: &mut std::collections::BTreeSet<String>) {
        for token in tokens {
            match token {
                TokenTree::Ident(identifier) => {
                    identifiers.insert(identifier.to_string());
                }
                TokenTree::Group(group) => collect(group.stream(), identifiers),
                _ => {}
            }
        }
    }

    let mut identifiers = std::collections::BTreeSet::new();
    if let Ok(tokens) = rust.parse::<TokenStream>() {
        collect(tokens, &mut identifiers);
    }
    identifiers
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Runtime modules and Cargo features are independent capabilities"
)]
pub struct Program {
    pub version: &'static str,
    pub requires_platform_support: bool,
    pub requires_child_process: bool,
    pub requires_process_signals: bool,
    pub requires_async_runtime: bool,
    pub requires_blocking_runtime: bool,
    pub requires_runtime_sync: bool,
    pub runtime: Vec<GeneratedModule>,
    pub globals: Vec<Item>,
    pub modules: Vec<Module>,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RenderedFile {
    pub path: String,
    pub contents: String,
    pub associations: Vec<SourceAssociation>,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct RenderedProgram {
    version: std::borrow::Cow<'static, str>,
    runtime_source_files: Vec<std::borrow::Cow<'static, str>>,
    support: RenderedFragment,
    standalone: RenderedFragment,
    application: RenderedFragment,
    vendored_support: u16,
    review: RenderedFragment,
}
pub(crate) fn rust_type_constructor(rust: &str) -> Option<String> {
    let syn::Type::Path(path) = syn::parse_str::<syn::Type>(rust).ok()? else {
        return None;
    };
    path.qself.is_none().then(|| {
        path.path
            .segments
            .iter()
            .map(|segment| segment.ident.to_string())
            .collect::<Vec<_>>()
            .join("::")
    })
}

pub(crate) fn rust_type_constructors_match(left: &str, right: &str) -> bool {
    match (rust_type_constructor(left), rust_type_constructor(right)) {
        (Some(left), Some(right)) => left == right,
        _ => left == right,
    }
}

#[derive(Default)]
struct TypeNames(std::collections::BTreeSet<String>);

impl syn::fold::Fold for TypeNames {
    fn fold_type_path(&mut self, path: syn::TypePath) -> syn::TypePath {
        if path.qself.is_none()
            && path.path.leading_colon.is_none()
            && let Some(segment) = path.path.segments.first()
            && matches!(segment.arguments, syn::PathArguments::None)
        {
            self.0.insert(segment.ident.to_string());
        }
        syn::fold::fold_type_path(self, path)
    }
}

pub(crate) fn parsed_type_parameter_names(ty: syn::Type) -> std::collections::BTreeSet<String> {
    let mut names = TypeNames::default();
    names.fold_type(ty);
    names.0
}

pub(crate) fn rust_type_parameter_names(rust: &str) -> std::collections::BTreeSet<String> {
    if let Ok(ty) = syn::parse_str::<syn::Type>(rust) {
        return parsed_type_parameter_names(ty);
    }
    let mut names = TypeNames::default();
    if let Ok(expression) = syn::parse_str::<syn::Expr>(rust) {
        names.fold_expr(expression);
    }
    names.0
}

pub(crate) fn rewrite_type_paths<'a>(
    rust: &'a str,
    aliases: &'a std::collections::BTreeMap<String, String>,
) -> std::borrow::Cow<'a, str> {
    if let Some(canonical) = aliases.get(rust) {
        return std::borrow::Cow::Borrowed(canonical);
    }
    // A plain path has no nested paths to rewrite, and its exact spelling
    // was checked above. Leave generic, raw and qualified syntax to syn.
    if aliases.is_empty()
        || rust.split("::").all(|segment| {
            !segment.is_empty()
                && segment
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        })
    {
        return std::borrow::Cow::Borrowed(rust);
    }
    let Ok(ty) = syn::parse_str::<syn::Type>(rust) else {
        return std::borrow::Cow::Borrowed(rust);
    };
    let mut rewrite = NativeOwnerPaths {
        aliases,
        changed: false,
    };
    let ty = rewrite.fold_type(ty);
    if !rewrite.changed {
        return std::borrow::Cow::Borrowed(rust);
    }
    std::borrow::Cow::Owned(render_native_type_ast(&ty))
}

/// Canonical native type spelling for identities assembled through distinct
/// alias/direct-signature paths. Formatting is not part of Rust type identity.
pub(crate) fn format_native_type(rust: &str) -> Option<String> {
    Some(render_native_type_ast(
        &syn::parse_str::<syn::Type>(rust).ok()?,
    ))
}

fn render_native_type_ast(ty: &syn::Type) -> String {
    let file: syn::File = syn::parse_quote!(type __TerraneNative = #ty;);
    let rendered = prettyplease::unparse(&file);
    rendered
        .strip_prefix("type __TerraneNative = ")
        .and_then(|rendered| rendered.strip_suffix(";\n"))
        .expect("a type alias has a fixed pretty-printed declaration wrapper")
        .to_owned()
}

struct NativeOwnerPaths<'a> {
    aliases: &'a std::collections::BTreeMap<String, String>,
    changed: bool,
}

impl syn::fold::Fold for NativeOwnerPaths<'_> {
    fn fold_path(&mut self, path: syn::Path) -> syn::Path {
        let mut path = syn::fold::fold_path(self, path);
        let name = path
            .segments
            .iter()
            .map(|segment| segment.ident.to_string())
            .collect::<Vec<_>>()
            .join("::");
        if let Some(canonical) = self.aliases.get(&name)
            && canonical != &name
            && let Ok(mut replacement) = syn::parse_str::<syn::Path>(canonical)
        {
            if let (Some(original), Some(last)) =
                (path.segments.last_mut(), replacement.segments.last_mut())
            {
                last.arguments = std::mem::take(&mut original.arguments);
            }
            self.changed = true;
            return replacement;
        }
        path
    }
}

pub(crate) fn format_rust_bound(rust: &str) -> String {
    let source = format!("fn __terrane<T>() where T: {rust} {{}}");
    let Ok(file) = syn::parse_file(&source) else {
        return rust.to_owned();
    };
    let rendered = prettyplease::unparse(&file);
    rendered
        .split_once("    T: ")
        .and_then(|(_, bound)| bound.split_once(",\n").map(|(bound, _)| bound.to_owned()))
        .unwrap_or_else(|| rust.to_owned())
}

/// Callable-owned lifetimes are invocation variables, not higher-ranked
/// obligations. Keep genuine bound-local lifetimes quantified.
pub(crate) fn scope_callable_bound_lifetimes(
    rust: String,
    callable_lifetimes: &std::collections::BTreeSet<String>,
) -> (String, Vec<String>) {
    if callable_lifetimes.is_empty() || !rust.trim_start().starts_with("for") {
        return (rust, Vec::new());
    }
    let Ok(syn::TypeParamBound::Trait(mut bound)) = syn::parse_str(&rust) else {
        return (rust, Vec::new());
    };
    let Some(mut binders) = bound.lifetimes.take() else {
        return (rust, Vec::new());
    };
    let mut inferred = Vec::new();
    binders.lifetimes = binders
        .lifetimes
        .into_iter()
        .filter(|parameter| {
            let syn::GenericParam::Lifetime(parameter) = parameter else {
                return true;
            };
            let name = parameter.lifetime.to_token_stream().to_string();
            if callable_lifetimes.contains(&name) {
                inferred.push(name);
                false
            } else {
                true
            }
        })
        .collect();
    if inferred.is_empty() {
        return (rust, inferred);
    }
    if !binders.lifetimes.is_empty() {
        bound.lifetimes = Some(binders);
    }
    (bound.to_token_stream().to_string(), inferred)
}

/// Name anonymous loans before a native type is substituted into a where-bound.
pub(crate) fn name_anonymous_reference_lifetimes(rust: String, lifetime: &str) -> (String, bool) {
    struct NameLoans {
        lifetime: syn::Lifetime,
        changed: bool,
    }
    impl syn::fold::Fold for NameLoans {
        fn fold_type_reference(&mut self, mut reference: syn::TypeReference) -> syn::TypeReference {
            if reference.lifetime.is_none() {
                reference.lifetime = Some(self.lifetime.clone());
                self.changed = true;
            }
            syn::fold::fold_type_reference(self, reference)
        }
    }
    if !rust.contains('&') {
        return (rust, false);
    }
    let Ok(ty) = syn::parse_str::<syn::Type>(&rust) else {
        return (rust, false);
    };
    let mut visitor = NameLoans {
        lifetime: syn::Lifetime::new(lifetime, proc_macro2::Span::call_site()),
        changed: false,
    };
    let ty = syn::fold::Fold::fold_type(&mut visitor, ty);
    if visitor.changed {
        (ty.to_token_stream().to_string(), true)
    } else {
        (rust, false)
    }
}

pub(crate) fn rust_type_arguments(rust: &str) -> Vec<String> {
    let Ok(syn::Type::Path(path)) = syn::parse_str::<syn::Type>(rust) else {
        return Vec::new();
    };
    let Some(segment) = path.path.segments.last() else {
        return Vec::new();
    };
    let syn::PathArguments::AngleBracketed(arguments) = &segment.arguments else {
        return Vec::new();
    };
    arguments
        .args
        .iter()
        .map(|argument| argument.to_token_stream().to_string())
        .collect()
}

pub(crate) fn rust_lifetimes(rust: &str) -> std::collections::BTreeSet<String> {
    let bytes = rust.as_bytes();
    let mut lifetimes = std::collections::BTreeSet::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != b'\'' {
            index += 1;
            continue;
        }
        let start = index;
        index += 1;
        while index < bytes.len() && (bytes[index].is_ascii_alphanumeric() || bytes[index] == b'_')
        {
            index += 1;
        }
        if index > start + 1 {
            let lifetime = &rust[start..index];
            if lifetime != "'static" {
                lifetimes.insert(lifetime.to_owned());
            }
        }
    }
    lifetimes
}

pub(crate) fn instantiate_rust_generics(
    rust: &str,
    replacements: &std::collections::BTreeMap<String, String>,
) -> String {
    struct Substitutions<'a>(&'a std::collections::BTreeMap<String, String>);

    impl syn::fold::Fold for Substitutions<'_> {
        fn fold_lifetime(&mut self, lifetime: syn::Lifetime) -> syn::Lifetime {
            self.0
                .get(&lifetime.to_string())
                .and_then(|replacement| syn::parse_str(replacement).ok())
                .unwrap_or(lifetime)
        }

        fn fold_type(&mut self, ty: syn::Type) -> syn::Type {
            if let syn::Type::Path(path) = &ty
                && path.qself.is_none()
                && path.path.leading_colon.is_none()
                && path.path.segments.len() == 1
                && let Some(segment) = path.path.segments.first()
                && matches!(segment.arguments, syn::PathArguments::None)
                && let Some(replacement) = self.0.get(&segment.ident.to_string())
                && let Ok(replacement) = syn::parse_str::<syn::Type>(replacement)
            {
                return replacement;
            }
            syn::fold::fold_type(self, ty)
        }
    }

    let mut substitutions = Substitutions(replacements);
    if let Ok(ty) = syn::parse_str::<syn::Type>(rust) {
        substitutions.fold_type(ty).to_token_stream().to_string()
    } else if let Ok(expression) = syn::parse_str::<syn::Expr>(rust) {
        substitutions
            .fold_expr(expression)
            .to_token_stream()
            .to_string()
    } else if let Ok(bound) = syn::parse_str::<syn::TypeParamBound>(rust) {
        substitutions
            .fold_type_param_bound(bound)
            .to_token_stream()
            .to_string()
    } else {
        rust.to_owned()
    }
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
struct RenderedFragment {
    contents: String,
    associations: Vec<SourceAssociation>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GeneratedModule {
    pub name: &'static str,
    pub source_files: Vec<&'static str>,
    pub items: Vec<Item>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SourceAssociation {
    pub generated_start: usize,
    pub generated_end: usize,
    pub source: Span,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ModuleDestination {
    Support,
    Application,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Module {
    pub source_path: String,
    pub namespace: String,
    pub destination: ModuleDestination,
    pub items: Vec<Item>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Item {
    pub source: Option<Span>,
    pub body: Block,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum BlockBody {
    Parsed(syn::File),
    Raw(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Block {
    body: BlockBody,
}

struct CanonicalizeExpressions;

fn compact_borrow_tokens(tokens: proc_macro2::TokenStream) -> proc_macro2::TokenStream {
    let mut tokens = tokens.into_iter().peekable();
    std::iter::from_fn(|| {
        let token = tokens.next()?;
        Some(match token {
            proc_macro2::TokenTree::Group(group) => {
                let mut compact = proc_macro2::Group::new(
                    group.delimiter(),
                    compact_borrow_tokens(group.stream()),
                );
                compact.set_span(group.span());
                proc_macro2::TokenTree::Group(compact)
            }
            // Tighten spacing only when it cannot form a different Rust operator.
            // In particular, binary `&` followed by a borrow must not become `&&`.
            proc_macro2::TokenTree::Punct(punctuation)
                if punctuation.as_char() == '&'
                    && punctuation.spacing() == proc_macro2::Spacing::Alone
                    && !matches!(tokens.peek(), Some(proc_macro2::TokenTree::Punct(next))
                        if matches!(next.as_char(), '&' | '=')) =>
            {
                let mut compact = proc_macro2::Punct::new('&', proc_macro2::Spacing::Joint);
                compact.set_span(punctuation.span());
                proc_macro2::TokenTree::Punct(compact)
            }
            token => token,
        })
    })
    .collect()
}

impl syn::fold::Fold for CanonicalizeExpressions {
    fn fold_expr(&mut self, expression: syn::Expr) -> syn::Expr {
        match syn::fold::fold_expr(self, expression) {
            syn::Expr::Paren(parenthesized) if parenthesized.attrs.is_empty() => {
                *parenthesized.expr
            }
            // A labeled break followed by a block or loop also parses like
            // an unlabeled break whose value has a label. Keep it unambiguous
            // after stripping redundant parentheses from the children.
            syn::Expr::Break(mut exit)
                if exit.label.is_some()
                    && matches!(
                        exit.expr.as_deref(),
                        Some(
                            syn::Expr::Block(_)
                                | syn::Expr::Loop(_)
                                | syn::Expr::While(_)
                                | syn::Expr::ForLoop(_)
                        )
                    ) =>
            {
                exit.expr = exit.expr.map(|expr| {
                    Box::new(syn::Expr::Paren(syn::ExprParen {
                        attrs: Vec::new(),
                        paren_token: syn::token::Paren::default(),
                        expr,
                    }))
                });
                syn::Expr::Break(exit)
            }
            expression => expression,
        }
    }

    fn fold_macro(&mut self, expression_macro: syn::Macro) -> syn::Macro {
        let mut expression_macro = syn::fold::fold_macro(self, expression_macro);
        let parser = syn::punctuated::Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated;
        if let Ok(arguments) = parser.parse2(expression_macro.tokens.clone()) {
            let mut normalized = arguments.clone();
            for argument in &mut normalized {
                *argument = self.fold_expr(argument.clone());
            }
            expression_macro.tokens = if normalized == arguments {
                compact_borrow_tokens(expression_macro.tokens)
            } else {
                compact_borrow_tokens(quote::quote!(#normalized))
            };
        }
        expression_macro
    }
}

fn canonicalize_file(parsed: syn::File) -> syn::File {
    CanonicalizeExpressions.fold_file(parsed)
}

pub(crate) fn canonicalize_rust(rust: &str) -> Result<String, syn::Error> {
    let module_comment_marker = module_comment_marker(rust);
    let encoded = encode_terrane_module_comments(
        &encode_terrane_site_rows(&encode_terrane_comments(rust)),
        &module_comment_marker,
    );
    let parsed = syn::parse_file(&encoded)?;
    Ok(restore_terrane_metadata(
        &prettyplease::unparse(&canonicalize_file(parsed)),
        Some(&module_comment_marker),
    ))
}

fn encode_terrane_comments(rendered: &str) -> String {
    const MARKER: &str = " /* terrane-site: ";
    let mut encoded = String::with_capacity(rendered.len());
    let mut remaining = rendered;
    while let Some(comment_start) = remaining.find(MARKER) {
        let Some(comment_end) = remaining[comment_start + MARKER.len()..].find(" */") else {
            break;
        };
        let comment_end = comment_start + MARKER.len() + comment_end;
        let expression_end = remaining[..comment_start].trim_end().len();
        let expression_start = remaining[..expression_end]
            .char_indices()
            .rev()
            .find(|(_, character)| !character.is_ascii_digit())
            .map_or(0, |(index, character)| index + character.len_utf8());
        if expression_start == expression_end {
            encoded.push_str(&remaining[..comment_end + 3]);
            remaining = &remaining[comment_end + 3..];
            continue;
        }
        encoded.push_str(&remaining[..expression_start]);
        let expression = &remaining[expression_start..expression_end];
        let comment = &remaining[comment_start + MARKER.len()..comment_end];
        write!(encoded, "__terrane_comment!({expression}, {comment:?})")
            .expect("writing to a String cannot fail");
        remaining = &remaining[comment_end + 3..];
    }
    encoded.push_str(remaining);
    encoded
}

fn encode_terrane_site_rows(rendered: &str) -> String {
    const MARKER: &str = "/* terrane-site-row: ";
    let mut encoded = String::with_capacity(rendered.len());
    let mut remaining = rendered;
    while let Some(comment_start) = remaining.find(MARKER) {
        let Some(comment_end) = remaining[comment_start + MARKER.len()..].find(" */") else {
            break;
        };
        let comment_end = comment_start + MARKER.len() + comment_end;
        let after_comment = &remaining[comment_end + 3..];
        let expression_start = after_comment
            .char_indices()
            .find_map(|(index, character)| (!character.is_whitespace()).then_some(index))
            .unwrap_or(after_comment.len());
        if after_comment.as_bytes().get(expression_start) != Some(&b'{') {
            encoded.push_str(&remaining[..comment_end + 3]);
            remaining = after_comment;
            continue;
        }
        let mut depth = 0_usize;
        let mut expression_end = None;
        for (offset, byte) in after_comment.as_bytes()[expression_start..]
            .iter()
            .copied()
            .enumerate()
        {
            match byte {
                b'{' => depth += 1,
                b'}' if depth == 1 => {
                    expression_end = Some(expression_start + offset);
                    break;
                }
                b'}' => depth -= 1,
                _ => {}
            }
        }
        let Some(expression_end) = expression_end else {
            encoded.push_str(&remaining[..comment_end + 3]);
            remaining = after_comment;
            continue;
        };
        let expression = after_comment[expression_start + 1..expression_end].trim();
        if !expression.starts_with("Site {") {
            encoded.push_str(&remaining[..comment_end + 3]);
            remaining = after_comment;
            continue;
        }
        encoded.push_str(&remaining[..comment_start]);
        let comment = &remaining[comment_start + MARKER.len()..comment_end];
        write!(
            encoded,
            "__terrane_site_row!({:?}; {expression:?})",
            comment.replace("*/", "* /")
        )
        .expect("writing to a String cannot fail");
        remaining = &after_comment[expression_end + 1..];
    }
    encoded.push_str(remaining);
    encoded
}

fn module_comment_marker(rendered: &str) -> String {
    let mut marker = "__terrane_generated_module_comment".to_owned();
    while rendered.contains(&marker) {
        marker.push('_');
    }
    marker
}

fn encode_terrane_module_comments(rendered: &str, marker: &str) -> String {
    let mut encoded = String::with_capacity(rendered.len());
    for line in rendered.split_inclusive('\n') {
        let content = line.strip_suffix('\n').unwrap_or(line);
        if content.starts_with("// Source: ") || content.starts_with("// Namespace: ") {
            writeln!(encoded, "{marker}!({content:?});").expect("writing to a String cannot fail");
        } else {
            encoded.push_str(line);
        }
    }
    encoded
}

fn restore_terrane_comments(rendered: &str) -> String {
    const MARKER: &str = "__terrane_comment!(";
    let mut restored = String::with_capacity(rendered.len());
    let mut remaining = rendered;
    while let Some(start) = remaining.find(MARKER) {
        restored.push_str(&remaining[..start]);
        let arguments_start = start + MARKER.len();
        let bytes = remaining.as_bytes();
        let mut depth = 1_usize;
        let mut in_string = false;
        let mut escaped = false;
        let mut separator = None;
        let mut end = None;
        for (offset, byte) in bytes[arguments_start..].iter().copied().enumerate() {
            if in_string {
                if escaped {
                    escaped = false;
                } else if byte == b'\\' {
                    escaped = true;
                } else if byte == b'"' {
                    in_string = false;
                }
                continue;
            }
            match byte {
                b'"' => in_string = true,
                b'(' | b'[' | b'{' => depth += 1,
                b')' if depth == 1 => {
                    end = Some(arguments_start + offset);
                    break;
                }
                b')' | b']' | b'}' => depth -= 1,
                b',' if depth == 1 && separator.is_none() => {
                    separator = Some(arguments_start + offset);
                }
                _ => {}
            }
        }
        let (Some(separator), Some(end)) = (separator, end) else {
            restored.push_str(&remaining[start..]);
            return restored;
        };
        let expression = remaining[arguments_start..separator].trim_end();
        let encoded_comment = remaining[separator + 1..end]
            .trim()
            .strip_suffix(',')
            .unwrap_or_else(|| remaining[separator + 1..end].trim())
            .trim_end();
        let Ok(comment) = syn::parse_str::<syn::LitStr>(encoded_comment) else {
            restored.push_str(&remaining[start..=end]);
            remaining = &remaining[end + 1..];
            continue;
        };
        let comment = comment.value().replace("*/", "* /");
        write!(restored, "{expression} /* terrane-site: {comment} */")
            .expect("writing to a String cannot fail");
        remaining = &remaining[end + 1..];
    }
    restored.push_str(remaining);
    restored
}

fn encoded_literal_macro(
    rendered: &str,
    start: usize,
    marker: &str,
) -> Option<(usize, syn::LitStr)> {
    let argument_start = start + marker.len();
    let bytes = rendered.as_bytes();
    let mut depth = 1_usize;
    let mut in_string = false;
    let mut escaped = false;
    for (offset, byte) in bytes[argument_start..].iter().copied().enumerate() {
        if in_string {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            }
            continue;
        }
        match byte {
            b'"' => in_string = true,
            b'(' | b'[' | b'{' => depth += 1,
            b')' if depth == 1 => {
                let end = argument_start + offset;
                let literal = syn::parse_str(rendered[argument_start..end].trim()).ok()?;
                let consumed = end + 1 + usize::from(bytes.get(end + 1) == Some(&b';'));
                return Some((consumed, literal));
            }
            b']' | b'}' if depth == 1 => return None,
            b')' | b']' | b'}' => depth -= 1,
            _ => {}
        }
    }
    None
}

fn restore_terrane_site_rows(rendered: &str) -> String {
    const MARKER: &str = "__terrane_site_row!(";
    let mut restored = String::with_capacity(rendered.len());
    let mut remaining = rendered;
    while let Some(start) = remaining.find(MARKER) {
        restored.push_str(&remaining[..start]);
        let arguments_start = start + MARKER.len();
        let bytes = remaining.as_bytes();
        let mut depth = 1_usize;
        let mut in_string = false;
        let mut escaped = false;
        let mut separator = None;
        let mut end = None;
        for (offset, byte) in bytes[arguments_start..].iter().copied().enumerate() {
            if in_string {
                if escaped {
                    escaped = false;
                } else if byte == b'\\' {
                    escaped = true;
                } else if byte == b'"' {
                    in_string = false;
                }
                continue;
            }
            match byte {
                b'"' => in_string = true,
                b'(' | b'[' | b'{' => depth += 1,
                b')' if depth == 1 => {
                    end = Some(arguments_start + offset);
                    break;
                }
                b')' | b']' | b'}' if depth > 1 => depth -= 1,
                b';' if depth == 1 && separator.is_none() => {
                    separator = Some(arguments_start + offset);
                }
                _ => {}
            }
        }
        let (Some(separator), Some(end)) = (separator, end) else {
            restored.push_str(&remaining[start..]);
            return restored;
        };
        let Ok(comment) =
            syn::parse_str::<syn::LitStr>(remaining[arguments_start..separator].trim())
        else {
            restored.push_str(&remaining[start..=end]);
            remaining = &remaining[end + 1..];
            continue;
        };
        let Ok(expression) = syn::parse_str::<syn::LitStr>(remaining[separator + 1..end].trim())
        else {
            restored.push_str(&remaining[start..=end]);
            remaining = &remaining[end + 1..];
            continue;
        };
        let expression = expression.value();
        if !expression.starts_with("Site {") {
            restored.push_str(&remaining[start..=end]);
            remaining = &remaining[end + 1..];
            continue;
        }
        let indentation = remaining[..start]
            .rsplit_once('\n')
            .map_or("", |(_, indentation)| indentation);
        write!(
            restored,
            "/* terrane-site-row: {} */\n{indentation}{{ {expression} }}",
            comment.value()
        )
        .expect("writing to a String cannot fail");
        remaining = &remaining[end + 1..];
    }
    restored.push_str(remaining);
    restored
}

fn restore_terrane_module_comments(rendered: &str, marker: &str) -> String {
    let marker = format!("{marker}!(");
    let mut restored = String::with_capacity(rendered.len());
    let mut remaining = rendered;
    while let Some(start) = remaining.find(&marker) {
        restored.push_str(&remaining[..start]);
        let Some((end, comment)) = encoded_literal_macro(remaining, start, &marker) else {
            restored.push_str(&remaining[start..]);
            return restored;
        };
        restored.push_str(&comment.value());
        remaining = &remaining[end..];
    }
    restored.push_str(remaining);
    restored
}

fn restore_terrane_metadata(rendered: &str, module_comment_marker: Option<&str>) -> String {
    let restored = restore_terrane_site_rows(&restore_terrane_comments(rendered));
    let restored = restore_terrane_module_comments(&restored, "__terrane_debug_point");
    let restored = match module_comment_marker {
        Some(marker) => restore_terrane_module_comments(&restored, marker),
        None => restored,
    };
    let mut normalized = String::with_capacity(restored.len());
    for line in restored.split_inclusive('\n') {
        let content = line.strip_suffix('\n').unwrap_or(line);
        if content.trim().is_empty() {
            if line.ends_with('\n') {
                normalized.push('\n');
            }
        } else {
            normalized.push_str(line);
        }
    }
    normalized
}

impl Block {
    fn from_rendered(rust: &str) -> Self {
        let body = syn::parse_file(rust).map_or_else(
            |_| BlockBody::Raw(rust.to_owned()),
            |parsed| BlockBody::Parsed(canonicalize_file(parsed)),
        );
        Self { body }
    }

    fn render(&self, output: &mut String) {
        match &self.body {
            BlockBody::Parsed(parsed) => output.push_str(&restore_terrane_metadata(
                &prettyplease::unparse(parsed),
                None,
            )),
            BlockBody::Raw(raw) => output.push_str(raw),
        }
    }
}

impl Item {
    #[must_use]
    pub fn generated(rust: &str) -> Self {
        Self {
            source: None,
            body: Block::from_rendered(rust),
        }
    }

    #[must_use]
    pub fn sourced(source: Span, rust: &str) -> Self {
        Self {
            source: Some(source),
            body: Block::from_rendered(rust),
        }
    }

    fn render(&self, output: &mut String) {
        self.body.render(output);
    }

    pub(crate) fn demand_tokens(&self) -> Option<TokenStream> {
        match &self.body.body {
            BlockBody::Parsed(file) => Some(file.to_token_stream()),
            BlockBody::Raw(_) => None,
        }
    }

    pub(crate) fn is_opaque(&self) -> bool {
        matches!(self.body.body, BlockBody::Raw(_))
    }

    /// Only ordinary named definitions can be discarded. Attributes that may
    /// expose a symbol or change how its declaration expands make it a root.
    pub(crate) fn discardable_function(&self) -> Option<String> {
        let BlockBody::Parsed(file) = &self.body.body else {
            return None;
        };
        let [syn::Item::Fn(function)] = file.items.as_slice() else {
            return None;
        };
        (file.attrs.is_empty()
            && function.sig.ident != "main"
            && function.sig.abi.is_none()
            && function.attrs.iter().all(|attribute| {
                let path = attribute.path();
                path.is_ident("allow") || path.is_ident("doc") || path.is_ident("inline")
            }))
        .then(|| function.sig.ident.to_string())
    }

    pub(crate) fn split_runtime_functions(&mut self) -> Option<Vec<Self>> {
        let BlockBody::Parsed(file) = &mut self.body.body else {
            return None;
        };
        if !file.attrs.is_empty()
            || file.items.len() < 2
            || !file
                .items
                .iter()
                .all(|item| matches!(item, syn::Item::Fn(_)))
        {
            return None;
        }
        Some(
            std::mem::take(&mut file.items)
                .into_iter()
                .map(|item| Self {
                    source: self.source,
                    body: Block {
                        body: BlockBody::Parsed(syn::File {
                            shebang: None,
                            attrs: Vec::new(),
                            items: vec![item],
                        }),
                    },
                })
                .collect(),
        )
    }

    fn render_associated(&self, output: &mut String, associations: &mut Vec<SourceAssociation>) {
        let generated_start = output.len();
        self.render(output);
        if let Some(source) = self.source {
            associations.push(SourceAssociation {
                generated_start,
                generated_end: output.len(),
                source,
            });
        }
    }
}

const VENDORED_SUPPORT_CRATES: [(&str, &str); 8] = [
    ("terrane_int_support", "terrane-int-support"),
    ("terrane_collection_support", "terrane-collection-support"),
    ("terrane_scalar_support", "terrane-scalar-support"),
    ("terrane_string_support", "terrane-string-support"),
    ("terrane_document_support", "terrane-document-support"),
    ("terrane_stream_abi", "terrane-stream-abi"),
    ("terrane_platform_support", "terrane-platform-support"),
    ("terrane_regex_support", "terrane-regex-support"),
];

const SIGNAL_SUPPORT_BIT: u16 = 1 << VENDORED_SUPPORT_CRATES.len();
const REGEX_SUPPORT_BIT: u16 = 1 << 7;
const _: () = assert!(matches!(
    VENDORED_SUPPORT_CRATES[REGEX_SUPPORT_BIT.trailing_zeros() as usize]
        .0
        .as_bytes(),
    b"terrane_regex_support"
));

fn vendored_support_mask(tokens: TokenStream, mask: &mut u16) {
    const ALL: u16 = SIGNAL_SUPPORT_BIT - 1;
    for token in tokens {
        match token {
            TokenTree::Group(group) => vendored_support_mask(group.stream(), mask),
            TokenTree::Ident(ident) => {
                for (index, (name, _)) in VENDORED_SUPPORT_CRATES.iter().enumerate() {
                    let bit = 1 << index;
                    if *mask & bit == 0 && ident == *name {
                        *mask |= bit;
                        break;
                    }
                }
            }
            TokenTree::Punct(_) | TokenTree::Literal(_) => {}
        }
        if *mask == ALL {
            break;
        }
    }
}

fn push_manifest_line<'a>(output: &mut String, label: &str, values: impl Iterator<Item = &'a str>) {
    write!(output, "// {label}:").expect("writing to a String cannot fail");
    for (index, value) in values.enumerate() {
        if index != 0 {
            output.push(',');
        }
        output.push(' ');
        output.push_str(value);
    }
    output.push('\n');
}

impl RenderedProgram {
    pub(crate) fn requires_regex_support(&self) -> bool {
        self.vendored_support & REGEX_SUPPORT_BIT != 0
    }

    pub(crate) fn standalone_file(&self, path: &str) -> RenderedFile {
        let mut contents = format!(
            "// Generated deterministically by Terrane {}.\n",
            self.version
        );
        let offset = contents.len();
        contents.push_str(&self.standalone.contents);
        RenderedFile {
            path: path.to_owned(),
            contents,
            associations: self
                .standalone
                .associations
                .iter()
                .map(|association| SourceAssociation {
                    generated_start: association.generated_start + offset,
                    generated_end: association.generated_end + offset,
                    source: association.source,
                })
                .collect(),
        }
    }
    pub(crate) fn review_file(&self) -> String {
        let mut output = format!(
            "// Generated deterministically by Terrane {}.\n",
            self.version
        );
        push_manifest_line(&mut output, "Runtime support", self.runtime_source_files());
        self.push_vendored_support(&mut output);
        output.push_str(&self.review.contents);
        output
    }

    fn runtime_source_files(&self) -> impl Iterator<Item = &str> + '_ {
        self.runtime_source_files.iter().map(AsRef::as_ref)
    }

    fn push_vendored_support(&self, output: &mut String) {
        let crates = VENDORED_SUPPORT_CRATES
            .iter()
            .enumerate()
            .filter_map(|(index, (_, name))| {
                (self.vendored_support & (1 << index) != 0).then_some(*name)
            });
        let signal =
            (self.vendored_support & SIGNAL_SUPPORT_BIT != 0).then_some("terrane-signal-support");
        push_manifest_line(output, "Vendored support crates", crates.chain(signal));
    }

    pub(crate) fn files(&self, entrypoint: &std::path::Path) -> Result<Vec<RenderedFile>, String> {
        let Some(file_stem) = entrypoint.file_stem() else {
            return Err("generated Rust output path has no file name".to_owned());
        };
        let Some(stem) = file_stem.to_str() else {
            return Err("generated Rust output file name must be valid UTF-8".to_owned());
        };
        let support_name = format!("{stem}.support.rs");
        let support_path = entrypoint.with_file_name(&support_name);
        let Some(support_path) = support_path.to_str() else {
            return Err("generated Rust output path must be valid UTF-8".to_owned());
        };
        let Some(entrypoint) = entrypoint.to_str() else {
            return Err("generated Rust output path must be valid UTF-8".to_owned());
        };
        Ok(self.files_with_paths(entrypoint, support_path, &support_name))
    }

    fn files_with_paths(
        &self,
        entrypoint: &str,
        support_path: &str,
        support_name: &str,
    ) -> Vec<RenderedFile> {
        let support_is_empty = self.support.contents.is_empty();
        let mut application = format!(
            "// Generated deterministically by Terrane {}.\n",
            self.version
        );
        if !support_is_empty {
            writeln!(application, "include!(\"{support_name}\");")
                .expect("writing to a String cannot fail");
        }
        let application_offset = application.len();
        application.push_str(&self.application.contents);
        let application_associations = self
            .application
            .associations
            .iter()
            .map(|association| SourceAssociation {
                generated_start: association.generated_start + application_offset,
                generated_end: association.generated_end + application_offset,
                source: association.source,
            })
            .collect();
        let mut files = Vec::with_capacity(if support_is_empty { 1 } else { 2 });
        if !support_is_empty {
            let mut support_contents = String::new();
            self.push_vendored_support(&mut support_contents);
            let support_offset = support_contents.len();
            support_contents.push_str(&self.support.contents);
            files.push(RenderedFile {
                path: support_path.to_owned(),
                contents: support_contents,
                associations: self
                    .support
                    .associations
                    .iter()
                    .map(|association| SourceAssociation {
                        generated_start: association.generated_start + support_offset,
                        generated_end: association.generated_end + support_offset,
                        source: association.source,
                    })
                    .collect(),
            });
        }
        files.push(RenderedFile {
            path: entrypoint.to_owned(),
            contents: application,
            associations: application_associations,
        });
        files
    }
}

fn render_modules<'a>(
    modules: impl IntoIterator<Item = &'a Module>,
    output: &mut String,
    associations: &mut Vec<SourceAssociation>,
) {
    for module in modules {
        if module.items.is_empty() {
            continue;
        }
        write!(
            output,
            "// Source: {}\n// Namespace: {}\n",
            module.source_path,
            module.namespace.trim_start_matches('/')
        )
        .expect("writing to a String cannot fail");
        for item in &module.items {
            item.render_associated(output, associations);
        }
    }
}

fn render_generated_modules<'a>(
    modules: impl IntoIterator<Item = &'a GeneratedModule>,
    output: &mut String,
    associations: &mut Vec<SourceAssociation>,
) {
    for module in modules {
        for item in &module.items {
            item.render_associated(output, associations);
        }
    }
}

impl Program {
    #[must_use]
    pub(crate) fn rendered(&self) -> RenderedProgram {
        let mut runtime = String::new();
        let mut runtime_associations = Vec::new();
        render_generated_modules(&self.runtime, &mut runtime, &mut runtime_associations);
        let mut program = String::new();
        let mut program_associations = Vec::new();
        for item in &self.globals {
            item.render_associated(&mut program, &mut program_associations);
        }
        render_modules(&self.modules, &mut program, &mut program_associations);
        let mut review = String::new();
        let mut review_associations = Vec::new();
        render_generated_modules(
            self.runtime
                .iter()
                .filter(|module| module.source_files.is_empty()),
            &mut review,
            &mut review_associations,
        );
        let review_prefix_len = review.len();
        review.push_str(&program);
        review_associations.extend(program_associations.iter().map(|association| {
            SourceAssociation {
                generated_start: association.generated_start + review_prefix_len,
                generated_end: association.generated_end + review_prefix_len,
                source: association.source,
            }
        }));
        let standalone_runtime_len = runtime.len();
        let mut standalone = runtime.clone();
        standalone.push_str(&program);
        let mut standalone_associations = runtime_associations.clone();
        standalone_associations.extend(program_associations.iter().map(|association| {
            SourceAssociation {
                generated_start: association.generated_start + standalone_runtime_len,
                generated_end: association.generated_end + standalone_runtime_len,
                source: association.source,
            }
        }));

        let mut support = runtime;
        let mut support_associations = runtime_associations;
        for item in &self.globals {
            item.render_associated(&mut support, &mut support_associations);
        }
        let mut application = String::new();
        let mut application_associations = Vec::new();
        render_modules(
            self.modules
                .iter()
                .filter(|module| module.destination == ModuleDestination::Support),
            &mut support,
            &mut support_associations,
        );
        render_modules(
            self.modules
                .iter()
                .filter(|module| module.destination == ModuleDestination::Application),
            &mut application,
            &mut application_associations,
        );
        let tokens = standalone
            .parse::<TokenStream>()
            .expect("compiler must produce syntactically valid Rust tokens");
        let mut vendored_support = 0;
        vendored_support_mask(tokens, &mut vendored_support);
        if self.requires_process_signals {
            vendored_support |= SIGNAL_SUPPORT_BIT;
        }
        RenderedProgram {
            runtime_source_files: self
                .runtime
                .iter()
                .flat_map(|module| module.source_files.iter().copied())
                .map(std::borrow::Cow::Borrowed)
                .collect(),
            vendored_support,
            version: self.version.into(),
            standalone: RenderedFragment {
                contents: standalone,
                associations: standalone_associations,
            },
            support: RenderedFragment {
                contents: support,
                associations: support_associations,
            },
            application: RenderedFragment {
                contents: application,
                associations: application_associations,
            },
            review: RenderedFragment {
                contents: review,
                associations: review_associations,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Block, GeneratedModule, Item, Module, ModuleDestination, Program, canonicalize_rust,
        encode_terrane_comments, restore_terrane_comments, restore_terrane_metadata,
        restore_terrane_module_comments, restore_terrane_site_rows, rust_type_constructors_match,
    };

    #[test]
    fn canonicalizes_expression_list_macro_arguments() {
        let block = Block::from_rendered(
            r#"fn main() {
                println!(
                    "{}{}",
                    scalar_text(&((outcome).completed)),
                    scalar_text(&((outcome).cancelled)),
                );
            }"#,
        );
        let mut rendered = String::new();
        block.render(&mut rendered);

        assert!(
            rendered.contains("scalar_text(&outcome.completed),"),
            "{rendered}"
        );
        assert!(
            rendered.contains("scalar_text(&outcome.cancelled),"),
            "{rendered}"
        );
        assert!(!rendered.contains("&(("), "{rendered}");
    }

    #[test]
    fn preserves_unparsable_generated_text_for_validation() {
        let rust = "fn broken( {";
        let block = Block::from_rendered(rust);
        let mut rendered = String::new();
        block.render(&mut rendered);

        assert_eq!(rendered, rust);
        assert!(canonicalize_rust(&rendered).is_err());
    }

    #[test]
    fn restores_generated_site_comments_after_canonicalization() {
        let block = Block::from_rendered(
            r#"fn main() {
                let value = raised(call(), __terrane_comment!(7, "src/main.trn:4:9-4:15"));
                let sites = [__terrane_site_row!("site 7 /demo::main"; "Site { function: 0, file: 0, line: 4, column: 9, end_line: 4, end_column: 15 }")];
            }"#,
        );
        let mut rendered = String::new();
        block.render(&mut rendered);

        assert!(
            rendered.contains("7 /* terrane-site: src/main.trn:4:9-4:15 */"),
            "{rendered}"
        );
        assert!(
            rendered.contains(
                "/* terrane-site-row: site 7 /demo::main */\n        { Site { function: 0, file: 0, line: 4, column: 9, end_line: 4, end_column: 15 } }"
            ),
            "{rendered}"
        );
        assert!(!rendered.contains("__terrane_comment"), "{rendered}");
        assert_eq!(canonicalize_rust(&rendered).unwrap(), rendered);
    }

    #[test]
    fn clears_whitespace_from_otherwise_blank_restored_lines() {
        assert_eq!(
            restore_terrane_metadata("first\n    \n\t\nlast\n   ", None),
            "first\n\n\nlast\n"
        );
    }

    #[test]
    fn encodes_site_comments_after_unicode_safely() {
        assert_eq!(
            encode_terrane_comments("é7 /* terrane-site: source */"),
            "é__terrane_comment!(7, \"source\")"
        );
    }

    #[test]
    fn module_comment_codec_ignores_authored_macros() {
        let rendered = "__terrane_generated_module_comment!(\"authored\");\n\
                        // Source: case.trn\n\
                        // Namespace: hello\n\
                        fn main() {}\n";
        let canonical = canonicalize_rust(rendered).unwrap();

        assert!(canonical.contains("__terrane_generated_module_comment!(\"authored\");"));
        assert!(canonical.contains("// Source: case.trn"));
        assert!(canonical.contains("// Namespace: hello"));
    }

    #[test]
    fn leaves_unclosed_comment_marker_unchanged() {
        assert_eq!(
            restore_terrane_comments("__terrane_comment!(7, \"site\""),
            "__terrane_comment!(7, \"site\""
        );
    }

    #[test]
    fn metadata_codecs_accept_delimiter_text_inside_encoded_literals() {
        assert_eq!(
            restore_terrane_module_comments(
                "__terrane_generated_module_comment!(\"// Source: odd);name.trn\");\n",
                "__terrane_generated_module_comment",
            ),
            "// Source: odd);name.trn\n"
        );
        assert_eq!(
            restore_terrane_site_rows(
                "__terrane_site_row!(\"odd);site\"; \"Site { function: 0 }\")\n"
            ),
            "/* terrane-site-row: odd);site */\n{ Site { function: 0 } }\n"
        );
    }

    #[test]
    fn malformed_metadata_macro_delimiters_are_left_unchanged() {
        let rendered = "__terrane_site_row!(]);\n";
        assert_eq!(restore_terrane_site_rows(rendered), rendered);
    }

    #[test]
    fn review_rendering_replaces_runtime_contents_with_a_manifest() {
        let program = |runtime_body, sites_body| Program {
            version: "test",
            requires_platform_support: false,
            requires_child_process: false,
            requires_process_signals: false,
            requires_async_runtime: true,
            requires_blocking_runtime: false,
            requires_runtime_sync: false,
            runtime: vec![
                GeneratedModule {
                    name: "async",
                    source_files: vec!["async.rs"],
                    items: vec![Item::generated(runtime_body)],
                },
                GeneratedModule {
                    name: "sites",
                    source_files: Vec::new(),
                    items: vec![Item::generated(sites_body)],
                },
            ],
            globals: vec![Item::generated(
                "static VALUE: terrane_int_support::Int = terrane_int_support::Int::ZERO;",
            )],
            modules: vec![Module {
                source_path: "case.trn".to_owned(),
                namespace: "/case".to_owned(),
                destination: ModuleDestination::Application,
                items: vec![Item::generated("fn main() {}")],
            }],
        };

        let sites = "static SITES: &[u32] = &[7];\n\
                     static LABEL: &str = \"terrane_string_support\";";
        let first = program("fn runtime_first() {}", sites).rendered();
        let second = program("fn runtime_second() {}", sites).rendered();
        let changed_sites = program(
            "fn runtime_first() {}",
            "static SITES: &[u32] = &[8];\n\
             static LABEL: &str = \"terrane_string_support\";",
        )
        .rendered();
        assert_ne!(
            first.standalone_file("<stdout>").contents,
            second.standalone_file("<stdout>").contents
        );
        assert_eq!(first.review_file(), second.review_file());
        assert_ne!(first.review_file(), changed_sites.review_file());
        assert_eq!(
            first.review_file(),
            "// Generated deterministically by Terrane test.\n\
             // Runtime support: async.rs\n\
             // Vendored support crates: terrane-int-support\n\
             static SITES: &[u32] = &[7];\n\
             static LABEL: &str = \"terrane_string_support\";\n\
             static VALUE: terrane_int_support::Int = terrane_int_support::Int::ZERO;\n\
             // Source: case.trn\n\
             // Namespace: case\n\
             fn main() {}\n"
        );
    }

    #[test]
    fn empty_review_manifests_have_no_trailing_spaces() {
        let rendered = Program {
            version: "test",
            requires_platform_support: false,
            requires_child_process: false,
            requires_process_signals: false,
            requires_async_runtime: false,
            requires_blocking_runtime: false,
            requires_runtime_sync: false,
            runtime: Vec::new(),
            globals: Vec::new(),
            modules: Vec::new(),
        }
        .rendered()
        .review_file();

        assert_eq!(
            rendered,
            "// Generated deterministically by Terrane test.\n\
             // Runtime support:\n\
             // Vendored support crates:\n"
        );
    }

    #[test]
    fn constructor_comparison_never_equates_distinct_unparsed_types() {
        assert!(rust_type_constructors_match(
            "witness::Scoped<'left, Message>",
            "witness :: Scoped < 'right, Theme >"
        ));
        assert!(rust_type_constructors_match("[Message]", "[Message]"));
        assert!(!rust_type_constructors_match("[Message]", "[Theme]"));
    }

    #[test]
    fn generic_selection_distinguishes_binders_from_paths() {
        let names = super::rust_type_parameter_names(
            "<Holder<Outer<T>> as Trait<U, std::marker::T>>::operation",
        );
        assert!(names.contains("T"));
        assert!(names.contains("U"));
        let qualified =
            super::rust_type_parameter_names("<std::marker::T as Trait<usize>>::operation");
        assert!(!qualified.contains("T"));
    }

    #[test]
    fn native_substitution_selects_nested_binders() {
        let replacements = std::collections::BTreeMap::from([
            ("T".to_owned(), "&mut String".to_owned()),
            ("U".to_owned(), "bool".to_owned()),
        ]);
        for (template, expected, is_bound) in [
            (
                "<Holder<Outer<T>> as Trait<U, std::marker::T>>::operation",
                "<Holder<Outer<&mut String>> as Trait<bool, std::marker::T>>::operation",
                false,
            ),
            (
                "FnOnce(T, std::marker::T) -> U",
                "FnOnce(&mut String, std::marker::T) -> bool",
                true,
            ),
            ("&'T T", "&'T &mut String", false),
            (
                "<Holder<T> as Trait>::T",
                "<Holder<&mut String> as Trait>::T",
                false,
            ),
        ] {
            let selected = super::instantiate_rust_generics(template, &replacements);
            if is_bound {
                assert_eq!(
                    syn::parse_str::<syn::TypeParamBound>(&selected).unwrap(),
                    syn::parse_str::<syn::TypeParamBound>(expected).unwrap(),
                );
            } else {
                assert_eq!(
                    syn::parse_str::<syn::Type>(&selected).unwrap(),
                    syn::parse_str::<syn::Type>(expected).unwrap(),
                );
            }
        }
    }

    #[test]
    fn entrypoint_import_canonicalizes_preserving_comments() {
        let rendered = "include!(\"main.support.rs\");\n\
                        // Source: case.trn\n\
                        // Namespace: hello\n\
                        fn main() {}\n";
        assert_eq!(canonicalize_rust(rendered).unwrap(), rendered);
    }
}
