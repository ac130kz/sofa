//! `sofa verify` end to end, against a throwaway git repository and a binding
//! whose commands are shell one-liners. Each test plants one way a check can
//! go wrong and asserts the gate blocks it with the right reason.

#![cfg(unix)]
#![expect(clippy::expect_used, reason = "a test fails by panicking")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use sofa_cli::{Outcome, run};

/// A git repository in a temporary directory, removed on drop, holding a
/// manifest with one A1 Rust component at its root.
struct Project(PathBuf);

impl Project {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let unique = format!("sofa-verify-test-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
        let path = std::env::temp_dir().join(unique);
        fs::create_dir_all(&path).expect("the temporary directory can be created");
        let init = Command::new("git").arg("-C").arg(&path).args(["init", "--quiet"]).status();
        assert!(init.expect("git is installed").success());
        let project = Self(path);
        project.write(".gitignore", "out/\n");
        project.write(
            "sofa.toml",
            "[harness]\nversion = \"0.0.1\"\n[[component]]\nname = \"app\"\npath = \".\"\nstack = \"rust\"\n\
             topology = \"cli\"\nlevel = { current = \"A1\" }\n",
        );
        project
    }

    fn write(&self, name: &str, text: &str) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, text).expect("the fixture can be written");
        path
    }

    /// Writes a binding in which every A1 capability runs `true`, except the
    /// ones given, and runs `sofa verify --json` with it.
    fn verify(&self, overrides: &[(&str, &str)]) -> (Outcome, serde_json::Value) {
        self.verify_with("", overrides)
    }

    /// As [`verify`](Self::verify), with `tools` declared at the top of the binding.
    fn verify_with(&self, tools: &str, overrides: &[(&str, &str)]) -> (Outcome, serde_json::Value) {
        let mut binding = format!("stack = \"rust\"\n{tools}");
        for capability in ["format", "secret-scan", "lint", "typecheck", "test"] {
            let body = overrides
                .iter()
                .find(|(name, _)| *name == capability)
                .map_or("commands = [[\"true\"]]", |(_, body)| body);
            binding.push_str(&format!("[capability.{capability}]\n{body}\n"));
        }
        let binding = self.write("binding.toml", &binding);
        let manifest = self.0.join("sofa.toml");
        let args = ["sofa", "verify", "--json", "--manifest", text(&manifest), "--binding", text(&binding)];
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let outcome = run(args, &mut out, &mut err).expect("writing to a buffer cannot fail");
        let results = serde_json::from_slice(&out).expect("verify --json prints JSON");
        (outcome, results)
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        // Best effort: a leftover directory under the system temp dir is harmless.
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn text(path: &Path) -> &str {
    path.to_str().expect("temporary paths are UTF-8")
}

/// The `(decision, reason)` of the gate for `capability`.
fn gate<'a>(results: &'a serde_json::Value, capability: &str) -> (&'a str, &'a str) {
    let result = results
        .as_array()
        .and_then(|results| {
            results.iter().find(|result| result.get("capability").and_then(|c| c.as_str()) == Some(capability))
        })
        .expect("the capability has a result");
    let field = |name: &str| result.get(name).and_then(serde_json::Value::as_str).unwrap_or_default();
    (field("decision"), field("reason"))
}

const SHELL_TEST: &str = "commands = [[\"sh\", \"-c\", \"mkdir -p out && printf '<testsuites tests=\\\"COUNT\\\">' > out/junit.xml\"]]\njunit = \"out/junit.xml\"";

#[test]
fn every_gate_passes_when_every_command_succeeds_and_tests_ran() {
    let project = Project::new();

    let (outcome, results) = project.verify(&[("test", &SHELL_TEST.replace("COUNT", "7"))]);

    assert_eq!(outcome, Outcome::Passed);
    assert_eq!(results.as_array().map(Vec::len), Some(5));
    assert_eq!(gate(&results, "test"), ("pass", "clean"));
    assert_eq!(results.pointer("/4/tests_executed"), Some(&serde_json::json!(7)));
    assert_eq!(results.pointer("/0/schema_version"), Some(&serde_json::json!("sofa.gate-result/v1")));
    let tree = results.pointer("/0/tree_before").and_then(serde_json::Value::as_str).unwrap_or_default();
    assert!(tree.starts_with("git:") && tree.len() > 40, "{tree}");
    assert_eq!(results.pointer("/0/tree_before"), results.pointer("/4/tree_after"));
}

#[test]
fn a_command_that_exits_non_zero_fails_its_gate_and_keeps_its_output() {
    let project = Project::new();

    let (outcome, results) = project.verify(&[("lint", "commands = [[\"sh\", \"-c\", \"echo bad style; exit 3\"]]")]);

    assert_eq!(outcome, Outcome::Violations);
    assert_eq!(gate(&results, "lint"), ("fail", "a command exited with code 3"));
    assert_eq!(results.pointer("/2/output_tail"), Some(&serde_json::json!("bad style")));
    assert_eq!(gate(&results, "typecheck").0, "pass");
}

#[test]
fn later_commands_do_not_run_after_one_fails() {
    let project = Project::new();

    let (_, results) = project.verify(&[("lint", "commands = [[\"false\"], [\"sh\", \"-c\", \"touch ran.txt\"]]")]);

    assert_eq!(gate(&results, "lint"), ("fail", "a command exited with code 1"));
    assert!(!project.0.join("ran.txt").exists());
}

#[test]
fn a_tool_that_is_not_installed_is_an_error_not_a_pass() {
    let project = Project::new();

    let (outcome, results) = project.verify(&[("secret-scan", "commands = [[\"sofa-no-such-tool\"]]")]);

    assert_eq!(outcome, Outcome::Violations);
    assert_eq!(gate(&results, "secret-scan"), ("error", "a command could not be started; is its tool installed?"));
}

#[test]
fn a_check_that_changes_the_tree_fails_even_though_it_exits_zero() {
    let project = Project::new();

    let (outcome, results) = project.verify(&[("format", "commands = [[\"sh\", \"-c\", \"echo fixed > stray.txt\"]]")]);

    assert_eq!(outcome, Outcome::Violations);
    assert_eq!(
        gate(&results, "format"),
        ("fail", "the check changed files; a check must leave the tree as it found it")
    );
    assert_ne!(results.pointer("/0/tree_before"), results.pointer("/0/tree_after"));
    assert_eq!(gate(&results, "secret-scan").0, "pass", "the next gate starts from the changed tree");
}

#[test]
fn a_green_test_command_that_ran_no_tests_fails() {
    let project = Project::new();

    let (outcome, results) = project.verify(&[("test", &SHELL_TEST.replace("COUNT", "0"))]);

    assert_eq!(outcome, Outcome::Violations);
    assert_eq!(gate(&results, "test"), ("fail", "the test run executed no tests"));
}

#[test]
fn a_test_run_without_a_report_is_an_error_and_a_stale_report_is_not_reused() {
    let project = Project::new();
    fs::create_dir_all(project.0.join("out")).expect("the report directory can be created");
    project.write("out/junit.xml", "<testsuites tests=\"99\">");

    let (outcome, results) = project.verify(&[("test", "commands = [[\"true\"]]\njunit = \"out/junit.xml\"")]);

    assert_eq!(outcome, Outcome::Violations);
    assert_eq!(gate(&results, "test"), ("error", "the test report is missing, so no executed test was observed"));
}

#[test]
fn a_required_capability_with_no_binding_is_an_error() {
    let project = Project::new();
    let binding = project.write("empty.toml", "stack = \"rust\"\n");
    let manifest = project.0.join("sofa.toml");
    let (mut out, mut err) = (Vec::new(), Vec::new());

    let outcome =
        run(["sofa", "verify", "--manifest", text(&manifest), "--binding", text(&binding)], &mut out, &mut err);

    let out = String::from_utf8_lossy(&out);
    assert_eq!(outcome.expect("writing to a buffer cannot fail"), Outcome::Violations);
    assert!(
        out.starts_with(
            "error app format (0.0s)\n      no command is bound to this capability for the component's stack\n"
        ),
        "{out}"
    );
    assert!(out.ends_with("verify: 0 of 5 gate(s) passed\n"), "{out}");
}

#[test]
fn outside_a_git_repository_nothing_can_pass() {
    let project = Project::new();
    fs::remove_dir_all(project.0.join(".git")).expect("the repository can be removed");

    let (outcome, results) = project.verify(&[]);

    assert_eq!(outcome, Outcome::Violations);
    assert_eq!(gate(&results, "format"), ("error", "the tree could not be hashed; run inside a git repository"));
}

#[test]
fn an_unknown_component_or_a_malformed_binding_stops_the_run() {
    let project = Project::new();
    let manifest = project.0.join("sofa.toml");
    let binding = project.write("broken.toml", "stack = \"rust\"\n[capability.lint]\ncommands = []\n");
    let (mut out, mut err) = (Vec::new(), Vec::new());

    let unknown = run(["sofa", "verify", "--manifest", text(&manifest), "--component", "ghost"], &mut out, &mut err);
    let malformed =
        run(["sofa", "verify", "--manifest", text(&manifest), "--binding", text(&binding)], &mut out, &mut err);

    let err = String::from_utf8_lossy(&err);
    assert_eq!(unknown.expect("writing to a buffer cannot fail"), Outcome::Failed);
    assert_eq!(malformed.expect("writing to a buffer cannot fail"), Outcome::Failed);
    assert!(err.contains("no component is called \"ghost\"\n"), "{err}");
    assert!(err.contains("broken.toml: capability lint has no command, or a command with no program\n"), "{err}");
    assert!(out.is_empty());
}

const PINNED_TOOL: &str = "[tool.git]\nversion-command = [\"git\", \"--version\"]\nversion = \"PIN\"\n";

#[test]
fn a_tool_at_the_pinned_version_is_recorded_in_the_result() {
    let project = Project::new();
    let found = git_version();

    let (outcome, results) = project
        .verify_with(&PINNED_TOOL.replace("PIN", &found), &[("lint", "commands = [[\"true\"]]\ntools = [\"git\"]")]);

    assert_eq!(outcome, Outcome::Passed);
    assert_eq!(gate(&results, "lint"), ("pass", "clean"));
    assert_eq!(results.pointer("/2/tools/git"), Some(&serde_json::json!(found)));
}

#[test]
fn a_tool_at_another_version_stops_its_check_before_any_command_runs() {
    let project = Project::new();
    let lint = "commands = [[\"sh\", \"-c\", \"touch ran.txt\"]]\ntools = [\"git\"]";

    let (outcome, results) = project.verify_with(&PINNED_TOOL.replace("PIN", "0.1"), &[("lint", lint)]);

    assert_eq!(outcome, Outcome::Violations);
    assert_eq!(
        gate(&results, "lint"),
        ("error", "a tool is installed at a version other than the one the binding pins")
    );
    assert_eq!(
        results.pointer("/2/output_tail"),
        Some(&serde_json::json!(format!("git: found {}, the binding pins 0.1", git_version())))
    );
    assert!(!project.0.join("ran.txt").exists());
}

#[test]
fn a_missing_tool_stops_its_check_and_says_what_to_install() {
    let project = Project::new();
    let tool = "[tool.ghost]\nversion-command = [\"sofa-no-such-tool\", \"--version\"]\nversion = \"1.2\"\n";

    let (outcome, results) = project.verify_with(tool, &[("lint", "commands = [[\"true\"]]\ntools = [\"ghost\"]")]);

    assert_eq!(outcome, Outcome::Violations);
    assert_eq!(gate(&results, "lint"), ("error", "a pinned tool is not installed or does not report a version"));
    assert_eq!(
        results.pointer("/2/output_tail"),
        Some(&serde_json::json!(
            "ghost: `sofa-no-such-tool --version` did not run or printed no version; install ghost 1.2"
        ))
    );
}

#[test]
fn tools_lists_each_pinned_tool_with_the_version_found_and_fails_on_a_mismatch() {
    let project = Project::new();
    let found = git_version();
    let declare = |pin: &str| format!("stack = \"rust\"\n{}", PINNED_TOOL.replace("PIN", pin));
    let (good, bad) = (project.write("good.toml", &declare(&found)), project.write("bad.toml", &declare("0.1")));
    let manifest = project.0.join("sofa.toml");
    let tools = |binding: &Path| {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let outcome =
            run(["sofa", "tools", "--manifest", text(&manifest), "--binding", text(binding)], &mut out, &mut err);
        (outcome.expect("writing to a buffer cannot fail"), String::from_utf8_lossy(&out).into_owned())
    };

    let ((passed, listed), (failed, mismatch)) = (tools(&good), tools(&bad));

    assert_eq!(passed, Outcome::Passed);
    assert_eq!(
        listed,
        format!("ok       rust git: pinned {found}, found {found}\ntools: 1 of 1 at the pinned version\n")
    );
    assert_eq!(failed, Outcome::Violations);
    assert_eq!(
        mismatch,
        format!("MISMATCH rust git: pinned 0.1, found {found}\ntools: 0 of 1 at the pinned version\n")
    );
}

/// The version of the installed git, as sofa extracts it.
fn git_version() -> String {
    let output = Command::new("git").arg("--version").output().expect("git is installed");
    sofa_core::first_version(&String::from_utf8_lossy(&output.stdout)).expect("git prints a version").to_owned()
}

const TWO_COMPONENTS: &str = "[harness]\nversion = \"0.0.1\"\n[[component]]\nname = \"app\"\npath = \".\"\nstack = \"rust\"\ntopology = \"cli\"\nlevel = { current = \"A0\" }\n[[component]]\nname = \"lib\"\npath = \"lib\"\nstack = \"rust\"\ntopology = \"library\"\nlevel = { current = \"A0\" }\n";

#[test]
fn component_limits_verification_to_the_one_named() {
    let project = Project::new();
    fs::create_dir_all(project.0.join("lib")).expect("the component directory can be created");
    project.write("lib/keep", "");
    project.write("sofa.toml", TWO_COMPONENTS);
    let binding = project.write(
        "b.toml",
        "stack = \"rust\"\n[capability.format]\ncommands = [[\"true\"]]\n[capability.secret-scan]\ncommands = [[\"true\"]]\n",
    );
    let manifest = project.0.join("sofa.toml");
    let names = |extra: &[&str]| {
        let args = ["sofa", "verify", "--json", "--manifest", text(&manifest), "--binding", text(&binding)];
        let (mut out, mut err) = (Vec::new(), Vec::new());
        run(args.iter().chain(extra).copied(), &mut out, &mut err).expect("writing to a buffer cannot fail");
        let results: serde_json::Value = serde_json::from_slice(&out).expect("verify --json prints JSON");
        let names: Vec<String> = results
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|result| result.get("component")?.as_str().map(str::to_owned))
            .collect();
        names
    };

    assert_eq!(names(&[]), ["app", "app", "lib", "lib"]);
    assert_eq!(names(&["--component", "lib"]), ["lib", "lib"]);
}

#[test]
fn tools_lists_a_stack_once_however_many_components_use_it() {
    let project = Project::new();
    project.write("sofa.toml", TWO_COMPONENTS);
    let declared = format!("stack = \"rust\"\n{}", PINNED_TOOL.replace("PIN", &git_version()));
    let binding = project.write("b.toml", &declared);
    let manifest = project.0.join("sofa.toml");
    let (mut out, mut err) = (Vec::new(), Vec::new());

    run(["sofa", "tools", "--manifest", text(&manifest), "--binding", text(&binding)], &mut out, &mut err)
        .expect("writing to a buffer cannot fail");

    assert_eq!(String::from_utf8_lossy(&out).lines().count(), 2, "one tool line and the summary");
}

#[test]
fn a_report_that_cannot_be_cleared_before_the_run_is_not_trusted() {
    use std::os::unix::fs::PermissionsExt;
    let project = Project::new();
    let out = project.0.join("out");
    fs::create_dir_all(&out).expect("the report directory can be created");
    project.write("out/junit.xml", "<testsuites tests=\"99\">");
    fs::set_permissions(&out, fs::Permissions::from_mode(0o555)).expect("the directory can be made read-only");

    let (outcome, results) = project.verify(&[("test", "commands = [[\"true\"]]\njunit = \"out/junit.xml\"")]);

    fs::set_permissions(&out, fs::Permissions::from_mode(0o755)).expect("the directory can be made writable again");
    assert_eq!(outcome, Outcome::Violations);
    assert_eq!(gate(&results, "test"), ("error", "the test report is missing, so no executed test was observed"));
}
