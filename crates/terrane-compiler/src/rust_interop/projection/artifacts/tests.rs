use std::collections::BTreeMap;
use std::fs;

use super::super::{
    Containment, Projection, ProjectionResolution, ProjectionSource, projection_content_hash,
};
use super::*;

#[test]
fn atomic_cache_cleanup() {
    let directory =
        std::env::temp_dir().join(format!("terrane-projection-atomic-{}", std::process::id()));
    let cleanup = std::mem::DropGuard::new(directory, |directory| {
        let _ = fs::remove_dir_all(directory);
    });
    let cache = cleanup.join("projection.json");
    write_cache_atomically(&cache, &[b"old"]).unwrap();
    write_cache_atomically(&cache, &[b"new", b" contents"]).unwrap();
    assert_eq!(fs::read(&cache).unwrap(), b"new contents");

    let blocked = cleanup.join("blocked");
    fs::create_dir(&blocked).unwrap();
    fs::write(blocked.join("sentinel"), b"preserved").unwrap();
    let error = write_cache_atomically(&blocked, &[b"replacement"]).unwrap_err();
    assert!(error.message.contains("replace dependency cache"));
    assert_eq!(fs::read(blocked.join("sentinel")).unwrap(), b"preserved");
    let remaining = fs::read_dir(&*cleanup)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        remaining,
        std::collections::BTreeSet::from([cache, blocked])
    );
}

fn remote_fixture() -> (ProjectionArtifact, RustDependency) {
    let dependency = RustDependency {
        name: "witness".to_owned(),
        package: "witness-package".to_owned(),
        version: "=1.2.3".to_owned(),
        features: vec!["derive".to_owned()],
        default_features: false,
        target: Some("cfg(unix)".to_owned()),
        effects: vec!["filesystem".to_owned()],
    };
    let mut payload = Projection {
        native_owner_aliases: BTreeMap::default(),
        cache_identity: "exact".to_owned(),
        dependency_snapshot: None,
        native_build_identity: super::super::binding_build_identity("native", &[]),
        checked_calls: super::super::checked_calls::Handoff::default(),
        interface_inventory: super::super::NativeInterfaceInventory::default(),
        content_hash: String::new(),
        dependencies: Vec::new(),
        bound_dependencies: Vec::new(),
        containment: Containment::Enforced,
        source: ProjectionSource::Local,
        probes: Vec::new(),
        probe_wall_time_ms: 0,
        resolution: ProjectionResolution::default(),
        removed: Vec::new(),
    };
    payload.content_hash = projection_content_hash(&payload).unwrap();
    let artifact = ProjectionArtifact {
        format: 1,
        cache_identity: "exact".to_owned(),
        content_hash: payload.content_hash.clone(),
        target: "x86_64-unknown-linux-gnu".to_owned(),
        build_toolchain: crate::BUILD_TOOLCHAIN.to_owned(),
        rustdoc_toolchain: crate::RUSTDOC_TOOLCHAIN.to_owned(),
        rustdoc_format: rustdoc_types::FORMAT_VERSION,
        projection_schema: super::PROJECTION_SCHEMA.to_owned(),
        dependencies: vec![ArtifactDependency::from(&dependency)],
        projection: payload,
    };
    (artifact, dependency)
}

#[test]
fn remote_requires_exact_inputs() {
    let (artifact, dependency) = remote_fixture();

    let projection = validate_projection_artifact(
        artifact.clone(),
        "exact",
        "native",
        "x86_64-unknown-linux-gnu",
        std::slice::from_ref(&dependency),
        Containment::Unavailable,
    )
    .expect("exact artifact metadata must be admitted");
    assert_eq!(projection.source, ProjectionSource::Remote);
    assert_eq!(projection.containment, Containment::Unavailable);

    let reject = |candidate| {
        validate_projection_artifact(
            candidate,
            "exact",
            "native",
            "x86_64-unknown-linux-gnu",
            std::slice::from_ref(&dependency),
            Containment::Unavailable,
        )
        .unwrap_err()
    };

    let mut mismatched = artifact.clone();
    mismatched.projection.native_build_identity =
        terrane_interface_ir::native::ResolvedBuildId::new("other-build");
    mismatched.content_hash = projection_content_hash(&mismatched.projection).unwrap();
    mismatched
        .projection
        .content_hash
        .clone_from(&mismatched.content_hash);
    assert_eq!(
        reject(mismatched),
        "projection payload native build mismatch"
    );

    let mut mismatched = artifact.clone();
    mismatched.dependencies[0].version = "=9.9.9".to_owned();
    assert_eq!(
        reject(mismatched),
        "dependency metadata mismatch for `witness`"
    );

    let mut mismatched = artifact.clone();
    mismatched.dependencies[0].effects = vec!["network".to_owned()];
    assert_eq!(
        reject(mismatched),
        "dependency metadata mismatch for `witness`"
    );

    let mut mismatched = artifact.clone();
    mismatched.dependencies[0].features = vec!["different".to_owned()];
    assert_eq!(
        reject(mismatched),
        "feature metadata mismatch for `witness`"
    );

    let mut mismatched = artifact.clone();
    mismatched.dependencies[0].default_features = true;
    assert_eq!(
        reject(mismatched),
        "feature metadata mismatch for `witness`"
    );

    let mut mismatched = artifact.clone();
    mismatched.dependencies[0].target = Some("cfg(windows)".to_owned());
    assert_eq!(
        reject(mismatched),
        "dependency target mismatch for `witness`: expected `cfg(unix)`, found `cfg(windows)`"
    );

    let mut corrupt = artifact;
    corrupt.content_hash = "not-the-payload-hash".to_owned();
    let reason = validate_projection_artifact(
        corrupt,
        "exact",
        "native",
        "x86_64-unknown-linux-gnu",
        &[dependency],
        Containment::Unavailable,
    )
    .unwrap_err();
    assert!(reason.contains("content hash mismatch"));
}
