#!/usr/bin/env bash
set -euo pipefail

if (( $# > 1 )) || [[ $# == 1 && $1 != --check ]]; then
    printf 'usage: %s [--check]\n' "$0" >&2
    exit 2
fi

here=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)
repo=$(cd -- "$here/../../.." && pwd -P)
triple=x86_64-unknown-linux-gnu
nightly=nightly-2026-10-02
namespace=projection/actual/axum
target="$repo/target/projection-reference-interfaces/axum"
rustdoc_json="$target/native/$triple/doc/axum.json"

mkdir -p -- "$target"
run=$(mktemp -d "$target/export.XXXXXX")
printf 'Export artifacts: %s\n' "$run"
staged=
trap 'if [[ -n $staged ]]; then rm -f -- "$staged"; fi' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

# Only the native subject participates in Cargo feature unification here.
cd -- "$here"
cargo "+$nightly" tree --locked --target "$triple" --edges features \
    > "$run/cargo-features.txt"
cargo "+$nightly" rustdoc --locked --target "$triple" --target-dir "$target/native" \
    --package axum@0.8.9 --lib -- -Z unstable-options --output-format json \
    2> "$run/rustdoc.log" || {
    cat -- "$run/rustdoc.log" >&2
    exit 1
}

# Use the repository's toolchain for the Terrane converter, not the Rustdoc nightly.
cd -- "$repo"
cargo build --locked --target "$triple" --target-dir "$repo/target" \
    --package terrane-interface-ir --bin terrane-interface-ir
ir="$repo/target/$triple/debug/terrane-interface-ir"
"$ir" from-rustdoc "$rustdoc_json" "$namespace" --allow-gaps --requirements "$run/requirements.yaml" \
    > "$run/actual.ir.yaml" 2> "$run/gaps.yaml" || {
    cat -- "$run/gaps.yaml" >&2
    exit 1
}

# Publish only after the complete render and provenance succeed. Stage beside the
# destination so the last rename is atomic, even if target/ is on another mount.
staged=$(mktemp "$here/.actual.trn.XXXXXX")
"$ir" to-terrane "$run/actual.ir.yaml" > "$staged" 2> "$run/render.log" || {
    cat -- "$run/render.log" >&2
    exit 1
}
{
    printf '%s\n' 'subject: crates.io axum@0.8.9 (default features + ws; standalone)' \
        "target: $triple" "projection namespace: $namespace"
    cargo "+$nightly" --version
    rustdoc "+$nightly" --version
    cargo --version
    rustc --version
    (
        cd -- "$here"
        sha256sum Cargo.toml Cargo.lock subject.rs regenerate.sh
    )
    sha256sum "$rustdoc_json" "$repo/Cargo.lock" "$ir" \
        "$run/cargo-features.txt" "$run/actual.ir.yaml" "$run/requirements.yaml" "$run/gaps.yaml"
    printf '%s  actual.trn\n' "$(sha256sum < "$staged" | cut -d' ' -f1)"
} > "$run/provenance.txt"
if [[ ${1-} == --check ]]; then
    if ! cmp -- "$here/actual.trn" "$staged"; then
        printf 'Axum snapshot differs; inspect %s and regenerate after review.\n' "$run" >&2
        exit 1
    fi
    printf 'Current: %s\n' "$here/actual.trn"
    exit 0
fi
chmod 644 -- "$staged"
mv -fT -- "$staged" "$here/actual.trn"
staged=
printf 'Updated %s\n' "$here/actual.trn"
