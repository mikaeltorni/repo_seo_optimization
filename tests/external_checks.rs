//! Comparisons with checkouts, MT Stack manifests and GitHub snapshots.

#[allow(dead_code)] // Each test file uses only some of the shared helpers.
mod fixture;

use fixture::{git, Fixture};
use serde_json::{json, Value};
use std::fs;
use std::os::unix::fs::symlink;

/// Return a copy of an object with one field replaced.
///
/// Parameters: object - source object; field - field name; value - new value.
/// Returns: the changed copy.
fn with(object: &Value, field: &str, value: Value) -> Value {
    eprintln!("object={object}, field={field}, value={value}");
    let mut changed = object.clone();
    changed[field] = value;
    eprintln!("{changed}");
    changed
}

/// Return the MT Stack manifest entry that matches the fixture registry.
///
/// Parameters: none.
/// Returns: the entry.
fn component() -> Value {
    eprintln!("parameters=none");
    let entry = json!({
        "github_id": "R_alpha", "name": "alpha", "branch": "main",
        "source": "https://github.com/mikaeltorni/alpha.git", "visibility": "public", "kind": "linked",
    });
    eprintln!("{entry}");
    entry
}

/// Verify public checkout paths and effective fetch and push destinations.
///
/// Parameters: none.
/// Returns: None.
#[test]
fn checkouts_must_be_physical_and_point_at_the_registry() {
    eprintln!("parameters=none");
    let fixture = Fixture::new();
    let projects = fixture.path("projects");
    let alpha = projects.join("alpha");
    let options = ["--checkouts-root", projects.to_str().expect("UTF-8 path")];
    fs::create_dir_all(&alpha).expect("checkout");
    git(&alpha, &["init", "-q"]);
    git(&alpha, &["remote", "add", "origin", "https://github.com/mikaeltorni/alpha"]);
    let old = "https://github.com/mikaeltorni/old-alpha";
    for origin in [
        "https://github.com/mikaeltorni/alpha.git",
        "git@github.com:mikaeltorni/alpha.git",
        "ssh://git@github.com/mikaeltorni/alpha.git",
    ] {
        git(&alpha, &["remote", "set-url", "origin", origin]);
        fixture.expect(&options, 0, "OK: active public checkout paths");
    }
    git(&alpha, &["config", "--add", "remote.origin.pushurl", "https://github.com/mikaeltorni/alpha"]);
    fixture.expect(&options, 0, "OK: active public checkout paths");
    git(&alpha, &["config", "--add", "remote.origin.pushurl", old]);
    fixture.expect(&options, 1, "alpha origin push URL does not match");
    git(&alpha, &["config", "--unset-all", "remote.origin.pushurl"]);
    git(&alpha, &["config", "--add", "remote.origin.url", old]);
    fixture.expect(&options, 1, "alpha origin does not match");
    git(&alpha, &["remote", "remove", "origin"]);
    fixture.expect(&options, 1, "alpha origin does not match");

    let former = projects.join("old-alpha");
    fs::rename(&alpha, &former).expect("rename");
    symlink(&former, &alpha).expect("symlink");
    fixture.expect(&options, 1, "alpha is a symlink");
    fs::remove_file(&alpha).expect("remove symlink");
    fixture.expect(&options, 1, "alpha checkout is missing");
    git(&projects, &["init", "-q"]);
    fs::create_dir(&alpha).expect("plain folder");
    fixture.expect(&options, 1, "alpha is not a Git checkout root");
    eprintln!("None");
}

/// Verify MT Stack identity fields by immutable GitHub ID.
///
/// Parameters: none.
/// Returns: None.
#[test]
fn stack_manifest_is_matched_by_github_id() {
    eprintln!("parameters=none");
    let fixture = Fixture::new();
    let current = component();
    let path = fixture.path("repositories.json");
    let options = ["--stack-manifest", path.to_str().expect("UTF-8 path")];
    for (data, status, needle) in [
        (json!([current]), 0, "OK: MT Stack manifest"),
        (json!([with(&current, "name", json!("old-alpha"))]), 1, "name does not match the registry (expected 'alpha')"),
        (json!([with(&current, "source", json!("https://github.com/mikaeltorni/old-alpha"))]), 1, "source does not match"),
        (json!([with(&current, "branch", json!("master"))]), 1, "branch does not match"),
        (json!([with(&current, "visibility", json!("private"))]), 1, "visibility does not match"),
        (json!([with(&current, "github_id", json!("R_unknown"))]), 1, "unknown GitHub ID R_unknown at entry 1"),
        (json!([with(&current, "github_id", json!("R_beta"))]), 1, "GitHub ID R_beta is not active and public"),
        (json!([current, current]), 1, "duplicate GitHub ID R_alpha at entry 2"),
        (json!([with(&current, "github_id", Value::Null)]), 1, "invalid github_id"),
        (json!({}), 1, "expected a JSON list"),
    ] {
        fixture.write("repositories.json", &data.to_string());
        fixture.expect(&options, status, needle);
    }
    fixture.write("repositories.json", "[");
    fixture.expect(&options, 1, "cannot read manifest");
    eprintln!("None");
}

/// Compare exact MT Stack membership with a reference manifest.
///
/// Parameters: none.
/// Returns: None.
#[test]
fn stack_membership_is_matched_against_a_reference() {
    eprintln!("parameters=none");
    let fixture = Fixture::new();
    let current = component();
    let (manifest, reference) = (fixture.path("repositories.json"), fixture.path("reference.json"));
    let options = [
        "--stack-manifest",
        manifest.to_str().expect("UTF-8 path"),
        "--stack-reference",
        reference.to_str().expect("UTF-8 path"),
    ];
    for (data, expected, status, needle) in [
        (json!([current]), json!([with(&current, "name", json!("former-alpha"))]), 0, "matches the reference"),
        (json!([]), json!([current]), 1, "missing GitHub ID R_alpha"),
        (json!([current]), json!([]), 1, "unexpected GitHub ID R_alpha"),
        (json!([current]), json!([current, current]), 1, "duplicate GitHub ID R_alpha"),
        (json!([current]), json!([{}]), 1, "invalid github_id"),
        (json!([current]), json!({}), 1, "MT Stack reference: expected a JSON list"),
    ] {
        fixture.write("repositories.json", &data.to_string());
        fixture.write("reference.json", &expected.to_string());
        fixture.expect(&options, status, needle);
    }
    eprintln!("None");
}

/// Reconcile a GitHub snapshot by immutable ID.
///
/// Parameters: none.
/// Returns: None.
#[test]
fn github_inventory_is_matched_by_github_id() {
    eprintln!("parameters=none");
    let fixture = Fixture::new();
    let alpha = json!({
        "id": "R_alpha", "name": "alpha", "nameWithOwner": "mikaeltorni/alpha",
        "url": "https://github.com/mikaeltorni/alpha", "defaultBranchRef": {"name": "main"},
        "isPrivate": false, "isArchived": false, "isFork": false,
    });
    let path = fixture.path("github.json");
    let options = ["--github-inventory", path.to_str().expect("UTF-8 path")];
    let archived_stranger = with(&with(&alpha, "id", json!("R_old")), "isArchived", json!(true));
    for (data, status, needle) in [
        (json!([alpha]), 0, "OK: GitHub public inventory"),
        (json!([alpha, archived_stranger]), 0, "OK: GitHub public inventory"),
        (json!([with(&alpha, "name", json!("new-alpha"))]), 1, "R_alpha name differs (GitHub 'new-alpha', registry 'alpha')"),
        (json!([with(&alpha, "name", Value::Null)]), 1, "R_alpha name differs (GitHub None, registry 'alpha')"),
        (json!([with(&alpha, "nameWithOwner", json!("other/alpha"))]), 1, "R_alpha full_name differs"),
        (json!([with(&alpha, "url", json!("https://github.com/mikaeltorni/old-alpha"))]), 1, "R_alpha canonical_url differs"),
        (json!([with(&alpha, "defaultBranchRef", json!({"name": "master"}))]), 1, "R_alpha default_branch differs"),
        (json!([with(&alpha, "isFork", json!(true))]), 1, "R_alpha is_fork differs"),
        (json!([with(&alpha, "isFork", Value::Null)]), 1, "R_alpha has invalid archive or fork state"),
        (json!([with(&alpha, "isArchived", json!(true))]), 1, "R_alpha archived differs"),
        (json!([with(&alpha, "isPrivate", json!(true))]), 1, "snapshot contains a private repository"),
        (json!([with(&alpha, "id", json!("R_new"))]), 1, "unregistered public GitHub ID R_new"),
        (json!([alpha, alpha]), 1, "duplicate GitHub ID R_alpha"),
        (json!([with(&alpha, "defaultBranchRef", Value::Null)]), 1, "R_alpha has invalid defaultBranchRef"),
        (json!([]), 1, "active public GitHub ID R_alpha is missing"),
        (json!({}), 1, "expected a JSON list"),
    ] {
        fixture.write("github.json", &data.to_string());
        fixture.expect(&options, status, needle);
    }
    eprintln!("None");
}
