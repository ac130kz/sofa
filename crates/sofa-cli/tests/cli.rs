//! The command line driven end to end through `sofa_cli::run`, against
//! manifests written to a temporary directory.

#![expect(clippy::expect_used, reason = "a test fails by panicking")]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use sofa_cli::{Outcome, run};

/// A directory that is removed when the value is dropped.
struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let unique = format!("sofa-cli-test-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
        let path = std::env::temp_dir().join(unique);
        fs::create_dir_all(&path).expect("the temporary directory can be created");
        Self(path)
    }

    fn write(&self, name: &str, text: &str) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, text).expect("the fixture can be written");
        path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        // Best effort: a leftover directory under the system temp dir is harmless.
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn manifest(current: &str, target: &str) -> String {
    format!(
        "[harness]\nversion = \"0.0.1\"\n\n[[component]]\nname = \"ledger\"\npath = \"crates/ledger\"\n\
         stack = \"rust\"\ntopology = \"library\"\nlevel = {{ current = \"{current}\", target = \"{target}\" }}\n"
    )
}

/// Runs `sofa` with `args` and returns the outcome, standard output and standard error.
fn sofa(args: &[&str]) -> (Outcome, String, String) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let outcome = run(std::iter::once("sofa").chain(args.iter().copied()), &mut out, &mut err)
        .expect("writing to a buffer cannot fail");
    (outcome, String::from_utf8_lossy(&out).into_owned(), String::from_utf8_lossy(&err).into_owned())
}

fn text(path: &Path) -> &str {
    path.to_str().expect("temporary paths are UTF-8")
}

#[test]
fn check_accepts_a_valid_manifest_and_counts_its_components() {
    let dir = TempDir::new();
    let path = dir.write("sofa.toml", &manifest("A1", "A2"));

    let (outcome, out, err) = sofa(&["check", "--manifest", text(&path)]);

    assert_eq!(outcome, Outcome::Passed);
    assert_eq!(out, format!("{}: ok, 1 component(s)\n", path.display()));
    assert_eq!(err, "");
}

#[test]
fn check_fails_and_lists_every_broken_rule_with_its_identifier() {
    let dir = TempDir::new();
    let path = dir.write("sofa.toml", &manifest("A3", "A1").replace("crates/ledger", "/abs"));

    let (outcome, out, err) = sofa(&["check", "--manifest", text(&path)]);

    assert_eq!(outcome, Outcome::Failed);
    assert_eq!(out, "");
    assert!(err.starts_with(&format!("{}: the manifest breaks 2 rule(s)\n", path.display())), "{err}");
    assert!(err.contains("  MANIFEST-PATH-RELATIVE [ledger] path \"/abs\""), "{err}");
    assert!(err.contains("  MANIFEST-TARGET-BELOW-CURRENT [ledger] target A1 is below current A3"), "{err}");
}

#[test]
fn check_reports_a_syntax_error_with_the_parser_message() {
    let dir = TempDir::new();
    let path = dir.write("sofa.toml", "[harness]\nversion = \"1\"\nlevle = 3\n");

    let (outcome, _, err) = sofa(&["check", "--manifest", text(&path)]);

    assert_eq!(outcome, Outcome::Failed);
    assert!(err.starts_with(&format!("{}: not a valid manifest: ", path.display())), "{err}");
    assert!(err.contains("unknown field `levle`"), "{err}");
}

#[test]
fn a_missing_manifest_fails_with_the_path_and_the_system_reason() {
    let dir = TempDir::new();
    let missing = dir.0.join("absent.toml");

    let (outcome, out, err) = sofa(&["check", "--manifest", text(&missing)]);

    assert_eq!(outcome, Outcome::Failed);
    assert_eq!(out, "");
    assert!(err.starts_with(&format!("cannot read {}: ", missing.display())), "{err}");
}

#[test]
fn plan_prints_required_and_owed_checks_per_component() {
    let dir = TempDir::new();
    let path = dir.write("sofa.toml", &manifest("A1", "A2"));

    let (outcome, out, _) = sofa(&["plan", "--manifest", text(&path)]);

    assert_eq!(outcome, Outcome::Passed);
    assert_eq!(
        out,
        "ledger (crates/ledger) A1 -> A2\n    required: format, secret-scan, lint, typecheck, test\n    \
         owed:     arch, coverage, contract, docs, supply\n"
    );
}

#[test]
fn levels_lists_the_five_levels_with_what_each_adds() {
    let (outcome, out, _) = sofa(&["levels"]);

    assert_eq!(outcome, Outcome::Passed);
    assert_eq!(out.lines().filter(|line| line.starts_with('A')).count(), 5);
    assert!(out.contains("A4  proven: a small kernel where a defect is unacceptable\n    adds: proof\n"), "{out}");
}

#[test]
fn ratchet_reports_a_lowered_level_as_a_violation_and_a_raised_one_as_passing() {
    let dir = TempDir::new();
    let high = dir.write("high.toml", &manifest("A2", "A3"));
    let low = dir.write("low.toml", &manifest("A1", "A3"));

    let (lowered, lowered_out, _) = sofa(&["ratchet", "--base", text(&high), "--manifest", text(&low)]);
    let (raised, raised_out, _) = sofa(&["ratchet", "--base", text(&low), "--manifest", text(&high)]);

    assert_eq!(lowered, Outcome::Violations);
    assert_eq!(
        lowered_out,
        "RATCHET-CURRENT-LOWERED [ledger] current level A2 -> A1\n\
         ratchet: 1 weakening(s); each needs an approved harness change\n"
    );
    assert_eq!(raised, Outcome::Passed);
    assert_eq!(raised_out, "ratchet: ok, no level lowered and no component removed\n");
}

#[test]
fn json_output_is_machine_readable_for_results_and_for_failures() {
    let dir = TempDir::new();
    let high = dir.write("high.toml", &manifest("A2", "A2"));
    let low = dir.write("low.toml", &manifest("A1", "A1"));
    let bad = dir.write("bad.toml", &manifest("A3", "A1"));

    let (_, weakened, _) = sofa(&["ratchet", "--json", "--base", text(&high), "--manifest", text(&low)]);
    let (failed, failure, err) = sofa(&["check", "--json", "--manifest", text(&bad)]);

    let weakened: serde_json::Value = serde_json::from_str(&weakened).expect("ratchet --json prints JSON");
    assert_eq!(
        weakened,
        serde_json::json!([{ "kind": "current-lowered", "component": "ledger", "from": "A2", "to": "A1" },
                           { "kind": "target-lowered", "component": "ledger", "from": "A2", "to": "A1" }])
    );
    let failure: serde_json::Value = serde_json::from_str(&failure).expect("a failure under --json prints JSON");
    assert_eq!(failed, Outcome::Failed);
    assert_eq!(
        failure.pointer("/problems/0/rule").and_then(serde_json::Value::as_str),
        Some("MANIFEST-TARGET-BELOW-CURRENT")
    );
    assert_eq!(err, "");
}

#[test]
fn exit_codes_are_zero_one_and_two() {
    assert_eq!([Outcome::Passed, Outcome::Violations, Outcome::Failed].map(Outcome::exit_code), [0, 1, 2]);
}

#[test]
fn unknown_arguments_fail_on_standard_error_and_help_passes_on_standard_output() {
    let (bad, bad_out, bad_err) = sofa(&["frobnicate"]);
    let (help, help_out, help_err) = sofa(&["--help"]);

    assert_eq!((bad, bad_out.as_str()), (Outcome::Failed, ""));
    assert!(bad_err.contains("unrecognized subcommand 'frobnicate'"), "{bad_err}");
    assert_eq!((help, help_err.as_str()), (Outcome::Passed, ""));
    assert!(help_out.contains("Usage: sofa"), "{help_out}");
}

#[test]
fn the_binary_exits_with_the_outcome_code() {
    let dir = TempDir::new();
    let missing = dir.0.join("absent.toml");

    let passed = std::process::Command::new(env!("CARGO_BIN_EXE_sofa")).arg("levels").output();
    let failed =
        std::process::Command::new(env!("CARGO_BIN_EXE_sofa")).args(["check", "--manifest", text(&missing)]).output();

    assert_eq!(passed.expect("the binary runs").status.code(), Some(0));
    assert_eq!(failed.expect("the binary runs").status.code(), Some(2));
}
