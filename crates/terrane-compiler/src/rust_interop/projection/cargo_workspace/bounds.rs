//! A second-level cache for closed, non-expanding Rust assertions. The
//! workspace oracle still owns its answers, spellings and diagnostics.
use quote::ToTokens as _;
use terrane_rust_analysis::{BoundQuestion, BoundSnapshot, BoundStore};

use crate::cache_io::HashWriter;
use crate::compiler::cache;
use crate::shared_cache::{self, Entry, Kind};

struct Slot {
    entry: Entry,
    context: String,
}

pub(super) fn lease(graph: &str, role: &str) -> Option<Box<dyn BoundStore>> {
    let mut hash = HashWriter::new();
    hash.part(b"terrane-closed-bounds-v1");
    hash.part(graph.as_bytes());
    hash.part(role.as_bytes());
    let slot = hash.clone().finish_hex();
    // Keep just one environment per graph and role, not a new directory
    // for every shell. The projection Cargo command removes the pool.
    let mut environment = std::env::vars_os()
        .filter(|(key, _)| key != terrane_rust_analysis::TestBuild::POOL)
        .collect::<Vec<_>>();
    environment.sort_unstable();
    for (name, value) in environment {
        hash.part(name.as_encoded_bytes());
        hash.part(value.as_encoded_bytes());
    }
    hash.part(
        terrane_rust_analysis::cargo_target_override()
            .as_deref()
            .unwrap_or_default()
            .as_bytes(),
    );
    Some(Box::new(Slot {
        entry: shared_cache::lock(Kind::Proof, slot.as_bytes()).ok()?,
        context: hash.finish_hex(),
    }))
}

impl BoundStore for Slot {
    fn key(&self, question: &BoundQuestion) -> Option<String> {
        // Restrict the input alphabet *before* parsing: no macros, attributes,
        // comments, blocks or embedded code can observe the generated target.
        // Do not normalize an invalid spelling into a valid assertion.
        if !question.inferred_parameters.is_empty()
            || !question
                .rust_type
                .bytes()
                .chain(question.rust_bound.bytes())
                .all(|b| b.is_ascii_alphanumeric() || b"_ :,<>=&'()".contains(&b))
        {
            return None;
        }
        let ty = syn::parse_str::<syn::Type>(&question.rust_type).ok()?;
        let bound = syn::parse_str::<syn::TraitBound>(&question.rust_bound).ok()?;
        let mut hash = HashWriter::new();
        hash.part(ty.into_token_stream().to_string().as_bytes());
        hash.part(bound.into_token_stream().to_string().as_bytes());
        Some(hash.finish_hex())
    }

    fn load(&self) -> Option<BoundSnapshot> {
        cache::read_entry(&self.entry.path().join("bounds.json"), &self.context)
    }

    fn publish(&self, snapshot: &BoundSnapshot) {
        cache::write_entry(
            &self.entry.path().join("bounds.json"),
            &self.context,
            snapshot,
        );
    }
}
