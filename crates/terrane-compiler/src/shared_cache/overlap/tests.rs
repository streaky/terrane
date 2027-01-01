use super::{LANES, MAX_GRAPHS, MAX_PACKAGES, Packages, select};
use crate::shared_cache::{Maintenance, maintain};
use std::fs;

#[test]
fn lease_isolation_and_recovery() {
    if crate::private_cache::run() {
        return;
    }
    let small = Packages::from([("common".into(), "std".into())]);
    let mut large = small.clone();
    large.insert("extra".into(), "first".into());
    let lease = |packages: &Packages| select("test", packages).unwrap().unwrap();
    let first = lease(&small);
    let directory = first.build_directory().unwrap();
    let original = first.path().to_owned();
    drop(first);
    // Admission of a superset must not make an incompatible third graph
    // eligible just because it agrees on one of the two packages.
    assert_eq!(lease(&large).path(), original);
    let mut changed = large.clone();
    changed.insert("extra".into(), "second".into());
    assert_ne!(lease(&changed).path(), original);
    let unrelated = Packages::from([("different".into(), "std".into())]);
    assert_ne!(lease(&unrelated).path(), original);
    let warm = lease(&small);
    assert_eq!(warm.path(), original);
    let busy = lease(&large);
    assert_ne!(warm.path(), busy.path());
    drop(busy);
    let report = maintain(Maintenance::Clean).unwrap();
    assert_eq!(report.busy, 1);
    assert!(directory.exists());
    drop(warm);
    let inputs = original.join("inputs.json");
    fs::write(&inputs, b"{truncated").unwrap();
    let replacement = lease(&small);
    assert_ne!(replacement.path(), original);
    fs::remove_file(inputs).unwrap();
    assert_ne!(lease(&large).path(), original);
    drop(replacement);
    maintain(Maintenance::Clean).unwrap();
    assert!(!directory.exists());
    assert_eq!(lease(&large).path(), original);
}

#[test]
fn bounded_working_set() {
    if crate::private_cache::run() {
        return;
    }
    let common = Packages::from([("common".into(), "std".into())]);
    let mut full = common.clone();
    full.extend((1..MAX_PACKAGES).map(|i| (format!("dep-{i}"), "a".into())));
    let path = |scope: &str, packages: &Packages| {
        select(scope, packages).unwrap().unwrap().path().to_owned()
    };
    let large = path("packages", &full);
    assert_eq!(large, path("packages", &common));
    let variant = |id| {
        let mut other = common.clone();
        other.insert(format!("new-{id}"), "a".into());
        other
    };
    assert_ne!(large, path("packages", &variant(0)));
    let original = path("variants", &common);
    for id in 1..MAX_GRAPHS {
        assert_eq!(path("variants", &variant(id)), original);
    }
    assert_ne!(path("variants", &variant(0)), original);
    assert_eq!(path("variants", &common), original);
    let held = (0..LANES)
        .map(|_| select("busy", &common).unwrap().unwrap())
        .collect::<Vec<_>>();
    assert!(select("busy", &variant(0)).unwrap().is_none());
    let first = held[0].path().to_owned();
    drop(held);
    assert_eq!(path("busy", &variant(0)), first);
}
