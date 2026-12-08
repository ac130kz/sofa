//! Running the checks a component's current level requires.
//!
//! Each required capability becomes one [`GateResult`]. The commands come
//! from the stack's binding; the decision comes from `sofa_core::judge`, fed
//! with what was observed: how the commands exited, whether the tree changed
//! while they ran, and how many tests a test run reports.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Instant;

use serde::Serialize;
use sofa_core::{
    Binding, BindingError, Capability, Check, Component, Decision, Exit, Manifest, Tests, Tool, Tree, first_version,
    judge,
};

/// How many trailing lines of a failing command's output a result keeps.
const OUTPUT_TAIL_LINES: usize = 30;

/// The outcome of one capability for one component.
#[derive(Debug, Serialize)]
pub(crate) struct GateResult {
    schema_version: &'static str,
    component: String,
    capability: Capability,
    pub(crate) decision: Decision,
    reason: String,
    commands: Vec<Vec<String>>,
    /// The version found for each tool the check uses.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    tools: BTreeMap<String, String>,
    duration_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    tests_executed: Option<u64>,
    tree_before: Option<String>,
    tree_after: Option<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    output_tail: String,
}

impl GateResult {
    /// The result as text: one line, followed on anything but a pass by the
    /// reason and the tail of the failing command's output.
    pub(crate) fn write(&self, out: &mut impl io::Write) -> io::Result<()> {
        let duration = seconds(self.duration_ms);
        writeln!(out, "{:<5} {} {} ({duration}s)", self.decision, self.component, self.capability)?;
        if self.decision.blocks() {
            writeln!(out, "      {}", self.reason)?;
            for line in self.output_tail.lines() {
                writeln!(out, "      | {line}")?;
            }
        }
        Ok(())
    }
}

/// Milliseconds as seconds with one decimal, truncated: `1250` is `1.2`.
fn seconds(milliseconds: u64) -> String {
    format!("{}.{}", milliseconds / 1000, (milliseconds % 1000) / 100)
}

/// Why verification could not run at all.
#[derive(Debug, thiserror::Error)]
pub(crate) enum VerifyError {
    #[error("no component is called {0:?}")]
    UnknownComponent(String),
    #[error("the built-in binding for {stack} is malformed")]
    Builtin {
        stack: sofa_core::Stack,
        #[source]
        source: BindingError,
    },
}

/// Runs every check required by the current level of each component, or of
/// the one named `only`. `overrides` replace the built-in binding of their
/// stack. Paths in the manifest and in bindings are resolved against `root`.
pub(crate) fn verify(
    manifest: &Manifest,
    root: &Path,
    overrides: &[Binding],
    only: Option<&str>,
) -> Result<Vec<GateResult>, VerifyError> {
    if let Some(name) = only
        && manifest.component(name).is_none()
    {
        return Err(VerifyError::UnknownComponent(name.to_owned()));
    }
    let hasher = TreeHasher::new(root);
    let mut probes = Probes::default();
    let mut tree = hasher.hash();
    let mut results = Vec::new();
    for component in manifest.components() {
        if only.is_some_and(|name| component.name().as_str() != name) {
            continue;
        }
        let binding = binding_for(component, overrides)?;
        for capability in component.assurance().current().required() {
            let gate = Gate { root, component, capability, binding: binding.as_ref() };
            let result = gate.run(tree.take(), &hasher, &mut probes);
            tree.clone_from(&result.tree_after);
            results.push(result);
        }
    }
    Ok(results)
}

/// Lists every tool the bindings of the manifest's stacks pin, with the
/// version found on this machine.
pub(crate) fn tools(manifest: &Manifest, overrides: &[Binding]) -> Result<Vec<ToolStatus>, VerifyError> {
    let mut probes = Probes::default();
    let mut statuses: Vec<ToolStatus> = Vec::new();
    for component in manifest.components() {
        let Some(binding) = binding_for(component, overrides)? else { continue };
        if statuses.iter().any(|status| status.stack == binding.stack()) {
            continue;
        }
        for (name, tool) in binding.tools() {
            let found = probes.version(tool);
            statuses.push(ToolStatus {
                stack: binding.stack(),
                tool: name.to_owned(),
                pinned: tool.version().to_owned(),
                ok: found.as_deref().is_some_and(|found| tool.accepts(found)),
                found,
            });
        }
    }
    Ok(statuses)
}

/// One pinned tool and what this machine has.
#[derive(Debug, Serialize)]
pub(crate) struct ToolStatus {
    stack: sofa_core::Stack,
    tool: String,
    pinned: String,
    found: Option<String>,
    pub(crate) ok: bool,
}

impl ToolStatus {
    pub(crate) fn write(&self, out: &mut impl io::Write) -> io::Result<()> {
        let verdict = if self.ok { "ok" } else { "MISMATCH" };
        let found = self.found.as_deref().unwrap_or("not found");
        writeln!(out, "{verdict:<8} {} {}: pinned {}, found {found}", self.stack, self.tool, self.pinned)
    }
}

/// Versions already read in this run, by version command.
#[derive(Default)]
struct Probes(BTreeMap<Vec<String>, Option<String>>);

impl Probes {
    /// The version the tool reports, or `None` when it cannot be run or prints none.
    fn version(&mut self, tool: &Tool) -> Option<String> {
        if let Some(known) = self.0.get(tool.version_command()) {
            return known.clone();
        }
        let found = tool.version_command().split_first().and_then(|(program, arguments)| {
            let output = Command::new(program).args(arguments).stdin(Stdio::null()).output().ok()?;
            let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
            text.push_str(&String::from_utf8_lossy(&output.stderr));
            output.status.success().then(|| first_version(&text).map(str::to_owned)).flatten()
        });
        self.0.insert(tool.version_command().to_vec(), found.clone());
        found
    }
}

fn binding_for(component: &Component, overrides: &[Binding]) -> Result<Option<Binding>, VerifyError> {
    let stack = component.stack();
    if let Some(binding) = overrides.iter().find(|binding| binding.stack() == stack) {
        return Ok(Some(binding.clone()));
    }
    Binding::builtin(stack).transpose().map_err(|source| VerifyError::Builtin { stack, source })
}

/// One capability of one component, ready to run.
struct Gate<'a> {
    root: &'a Path,
    component: &'a Component,
    capability: Capability,
    binding: Option<&'a Binding>,
}

/// What running a check observed, before it is judged.
struct Observed {
    exit: Exit,
    tests: Tests,
    output_tail: String,
    tree_after: Option<String>,
    tools: BTreeMap<String, String>,
}

impl Gate<'_> {
    fn run(&self, tree_before: Option<String>, hasher: &TreeHasher, probes: &mut Probes) -> GateResult {
        let started = Instant::now();
        let check = self.binding.and_then(|binding| binding.check(self.capability));
        let observed = self.observe(check, tree_before.as_ref(), hasher, probes);
        let tree = match (&tree_before, &observed.tree_after) {
            (Some(before), Some(after)) if before == after => Tree::Unchanged,
            (Some(_), Some(_)) => Tree::Mutated,
            _ => Tree::Unknown,
        };
        let reason = judge(observed.exit, tree, observed.tests);
        GateResult {
            schema_version: "sofa.gate-result/v1",
            component: self.component.name().to_string(),
            capability: self.capability,
            decision: reason.decision(),
            reason: reason.to_string(),
            commands: check.map(|check| check.commands().to_vec()).unwrap_or_default(),
            tools: observed.tools,
            duration_ms: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
            tests_executed: match observed.tests {
                Tests::Ran(count) => Some(count),
                _ => None,
            },
            tree_before,
            tree_after: observed.tree_after,
            output_tail: observed.output_tail,
        }
    }

    fn observe(
        &self,
        check: Option<&Check>,
        tree_before: Option<&String>,
        hasher: &TreeHasher,
        probes: &mut Probes,
    ) -> Observed {
        let not_run = |exit, output_tail, tools| Observed {
            exit,
            tests: Tests::NotCounted,
            output_tail,
            tree_after: tree_before.cloned(),
            tools,
        };
        let Some(check) = check else {
            return not_run(Exit::Unbound, String::new(), BTreeMap::new());
        };
        let mut tools = BTreeMap::new();
        for name in check.tools() {
            let Some(tool) = self.binding.and_then(|binding| binding.tool(name)) else { continue };
            let command = tool.version_command().join(" ");
            match probes.version(tool) {
                None => {
                    let detail = format!(
                        "{name}: `{command}` did not run or printed no version; install {name} {}",
                        tool.version()
                    );
                    return not_run(Exit::ToolMissing, detail, tools);
                }
                Some(found) if !tool.accepts(&found) => {
                    let detail = format!("{name}: found {found}, the binding pins {}", tool.version());
                    return not_run(Exit::ToolVersionMismatch, detail, tools);
                }
                Some(found) => {
                    tools.insert(name.clone(), found);
                }
            }
        }
        let report = check.junit().map(|path| self.root.join(path));
        // A report left by an earlier run must not be read as this run's.
        let stale = report.as_deref().is_some_and(|path| !remove_if_present(path));
        let (exit, output_tail) = run_commands(check, &self.root.join(self.component.path()));
        let tests = match &report {
            None => Tests::NotCounted,
            Some(_) if stale => Tests::ReportMissing,
            Some(path) => fs::read_to_string(path)
                .ok()
                .and_then(|xml| junit_test_count(&xml))
                .map_or(Tests::ReportMissing, Tests::Ran),
        };
        Observed { exit, tests, output_tail, tree_after: hasher.hash(), tools }
    }
}

/// Removes `path`, returning whether it is now known to be absent.
fn remove_if_present(path: &Path) -> bool {
    match fs::remove_file(path) {
        Ok(()) => true,
        Err(error) => error.kind() == io::ErrorKind::NotFound,
    }
}

/// Runs the check's commands in `directory` until one does not exit 0, and
/// returns how that went with the tail of the failing command's output.
fn run_commands(check: &Check, directory: &Path) -> (Exit, String) {
    for command in check.commands() {
        let Some((program, arguments)) = command.split_first() else {
            return (Exit::NotStarted, String::new());
        };
        let output = Command::new(program).args(arguments).current_dir(directory).stdin(Stdio::null()).output();
        let output = match output {
            Ok(output) => output,
            Err(error) => return (Exit::NotStarted, format!("{program}: {error}")),
        };
        match output.status.code() {
            Some(0) => {}
            code => {
                let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
                text.push_str(&String::from_utf8_lossy(&output.stderr));
                return (code.map_or(Exit::Signalled, Exit::Code), tail(&text, OUTPUT_TAIL_LINES));
            }
        }
    }
    (Exit::Code(0), String::new())
}

/// The last `count` lines of `text`.
fn tail(text: &str, count: usize) -> String {
    let lines: Vec<&str> = text.lines().collect();
    lines.get(lines.len().saturating_sub(count)..).unwrap_or_default().join("\n")
}

/// The `tests` attribute of the `testsuites` element of a `JUnit` report.
fn junit_test_count(xml: &str) -> Option<u64> {
    let (_, after) = xml.split_once("<testsuites")?;
    let (tag, _) = after.split_once('>')?;
    let (_, value) = tag.split_once(" tests=\"")?;
    let (digits, _) = value.split_once('"')?;
    digits.parse().ok()
}

/// Hashes the working tree, tracked and untracked files alike, through a
/// private git index that is removed when the hasher is dropped. The
/// project's own index is never touched.
struct TreeHasher {
    root: PathBuf,
    index: PathBuf,
}

impl TreeHasher {
    fn new(root: &Path) -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let name = format!("sofa-index-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
        Self { root: root.to_owned(), index: std::env::temp_dir().join(name) }
    }

    /// The tree's hash, or `None` when git cannot produce one.
    fn hash(&self) -> Option<String> {
        self.git(&["add", "--all"])?;
        let tree = self.git(&["write-tree"])?;
        let tree = tree.trim();
        (!tree.is_empty()).then(|| format!("git:{tree}"))
    }

    fn git(&self, arguments: &[&str]) -> Option<String> {
        let output = Command::new("git")
            .arg("-C")
            .arg(&self.root)
            .args(arguments)
            .env("GIT_INDEX_FILE", &self.index)
            .stdin(Stdio::null())
            .output()
            .ok()?;
        output.status.success().then(|| String::from_utf8_lossy(&output.stdout).into_owned())
    }
}

impl Drop for TreeHasher {
    fn drop(&mut self) {
        // Best effort: a leftover index under the system temp dir is harmless.
        let _ = fs::remove_file(&self.index);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_test_count_is_read_from_the_testsuites_element() {
        let report = "<?xml version=\"1.0\"?>\n<testsuites name=\"nextest-run\" tests=\"47\" failures=\"0\">\n<testsuite tests=\"3\"/>";

        assert_eq!(junit_test_count(report), Some(47));
        assert_eq!(junit_test_count("<testsuites tests=\"0\">"), Some(0));
    }

    #[test]
    fn a_report_without_a_readable_count_has_none() {
        for report in [
            "",
            "<testsuite tests=\"3\">",
            "<testsuites failures=\"0\">",
            "<testsuites tests=\"many\">",
            "<testsuites tests=\"3",
        ] {
            assert_eq!(junit_test_count(report), None, "{report:?}");
        }
    }

    #[test]
    fn durations_print_as_seconds_with_one_truncated_decimal() {
        assert_eq!([0, 99, 100, 1250, 61_999].map(seconds), ["0.0", "0.0", "0.1", "1.2", "61.9"]);
    }

    #[test]
    fn the_private_index_is_removed_when_the_hasher_is_dropped() {
        let root = std::env::temp_dir().join(format!("sofa-hasher-test-{}", std::process::id()));
        let created = fs::create_dir_all(&root).is_ok()
            && Command::new("git").arg("-C").arg(&root).args(["init", "--quiet"]).status().is_ok_and(|s| s.success());
        assert!(created, "a git repository can be created under the temp dir");
        let hasher = TreeHasher::new(&root);
        let index = hasher.index.clone();

        let hash = hasher.hash();
        let existed = index.exists();
        drop(hasher);

        assert!(hash.is_some_and(|hash| hash.starts_with("git:")));
        assert!(existed && !index.exists());
        assert!(fs::remove_dir_all(&root).is_ok());
    }

    #[test]
    fn tail_keeps_the_last_lines_in_order() {
        assert_eq!(tail("a\nb\nc\n", 2), "b\nc");
        assert_eq!(tail("a\nb", 5), "a\nb");
        assert_eq!(tail("", 3), "");
    }
}
