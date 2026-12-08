//! The project manifest, `sofa.toml`.
//!
//! Parsing is the only way to obtain a [`Manifest`], so a value of that type
//! has already passed every rule in this module.

use std::collections::BTreeSet;
use std::fmt;
use std::path::Path;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::level::{Assurance, Level};

/// The language a component is written in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum Stack {
    /// Rust.
    Rust,
    /// Python.
    Python,
    /// TypeScript.
    TypeScript,
}

impl fmt::Display for Stack {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Rust => "rust",
            Self::Python => "python",
            Self::TypeScript => "typescript",
        })
    }
}

/// The shape of a component, which decides its architecture rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum Topology {
    /// A package other code depends on.
    Library,
    /// A command-line tool.
    Cli,
    /// A long-running process that answers requests.
    Service,
    /// A process that consumes work: a queue consumer, a pipeline, a job.
    Worker,
    /// A user interface.
    Frontend,
    /// A script run by hand.
    Script,
}

impl fmt::Display for Topology {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Library => "library",
            Self::Cli => "cli",
            Self::Service => "service",
            Self::Worker => "worker",
            Self::Frontend => "frontend",
            Self::Script => "script",
        })
    }
}

/// The name of a component: a lowercase letter followed by lowercase letters,
/// digits and hyphens.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(transparent)]
pub struct ComponentName(String);

impl ComponentName {
    /// Wraps `name`, or returns `None` when it is not a valid component name.
    #[must_use]
    pub fn new(name: &str) -> Option<Self> {
        let mut characters = name.chars();
        let valid = characters.next().is_some_and(|first| first.is_ascii_lowercase())
            && characters.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        valid.then(|| Self(name.to_owned()))
    }

    /// The name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ComponentName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// One unit of a project with its own stack, shape and assurance level.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct Component {
    name: ComponentName,
    path: String,
    stack: Stack,
    topology: Topology,
    #[serde(rename = "level")]
    assurance: Assurance,
}

impl Component {
    /// The component's name, unique in the manifest.
    #[must_use]
    pub const fn name(&self) -> &ComponentName {
        &self.name
    }

    /// The component's directory, relative to the manifest, without a
    /// leading `./` or a trailing `/`.
    #[must_use]
    pub fn path(&self) -> &Path {
        Path::new(&self.path)
    }

    /// The language the component is written in.
    #[must_use]
    pub const fn stack(&self) -> Stack {
        self.stack
    }

    /// The shape of the component.
    #[must_use]
    pub const fn topology(&self) -> Topology {
        self.topology
    }

    /// The component's current and target levels.
    #[must_use]
    pub const fn assurance(&self) -> Assurance {
        self.assurance
    }
}

/// A validated project manifest, obtained by parsing the text of a `sofa.toml`.
///
/// # Examples
///
/// Every broken rule is reported at once, each with a stable identifier:
///
/// ```
/// use sofa_core::Manifest;
///
/// # fn main() -> Result<(), &'static str> {
/// let error = r#"
///     [harness]
///     version = "0.0.1"
///
///     [[component]]
///     name = "Ledger"
///     path = "../elsewhere"
///     stack = "rust"
///     topology = "library"
///     level = { current = "A2" }
/// "#
/// .parse::<Manifest>()
/// .err()
/// .ok_or("the manifest above breaks two rules")?;
///
/// let rules: Vec<_> = error.problems().iter().map(|problem| problem.rule()).collect();
/// assert_eq!(rules, ["MANIFEST-NAME-FORMAT", "MANIFEST-PATH-RELATIVE"]);
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct Manifest {
    harness_version: String,
    components: Vec<Component>,
}

impl Manifest {
    /// The harness version the project is pinned to.
    #[must_use]
    pub fn harness_version(&self) -> &str {
        &self.harness_version
    }

    /// The project's components, in manifest order.
    #[must_use]
    pub fn components(&self) -> &[Component] {
        &self.components
    }

    /// The component called `name`, if there is one.
    #[must_use]
    pub fn component(&self, name: &str) -> Option<&Component> {
        self.components.iter().find(|component| component.name.as_str() == name)
    }
}

impl FromStr for Manifest {
    type Err = ManifestError;

    /// Parses and validates the text of a `sofa.toml`.
    ///
    /// # Errors
    ///
    /// Fails when the text is not TOML of the manifest's shape, or when it is
    /// and breaks a rule; [`ManifestError::problems`] then lists every rule
    /// broken, not only the first.
    fn from_str(text: &str) -> Result<Self, ManifestError> {
        let raw: RawManifest = toml::from_str(text).map_err(|error| ManifestError(Failure::Syntax(Box::new(error))))?;
        let mut problems = Vec::new();
        if raw.harness.version.trim().is_empty() {
            problems.push(Problem::new(
                "MANIFEST-VERSION-EMPTY",
                None,
                "harness.version is empty; pin the harness version the project was set up with",
            ));
        }
        let mut names = BTreeSet::new();
        let mut paths = BTreeSet::new();
        let mut components = Vec::with_capacity(raw.components.len());
        for component in &raw.components {
            components.extend(check_component(component, &mut names, &mut paths, &mut problems));
        }
        if problems.is_empty() {
            Ok(Self { harness_version: raw.harness.version, components })
        } else {
            Err(ManifestError(Failure::Invalid(problems)))
        }
    }
}

/// One rule a manifest breaks.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct Problem {
    rule: &'static str,
    component: Option<String>,
    message: String,
}

impl Problem {
    fn new(rule: &'static str, component: Option<&str>, message: impl Into<String>) -> Self {
        Self { rule, component: component.map(str::to_owned), message: message.into() }
    }

    /// Stable identifier of the rule, such as `MANIFEST-NAME-UNIQUE`.
    #[must_use]
    pub const fn rule(&self) -> &'static str {
        self.rule
    }

    /// The name the manifest gives the component at fault, when the problem
    /// belongs to one. The name itself may be what is wrong.
    #[must_use]
    pub fn component(&self) -> Option<&str> {
        self.component.as_deref()
    }

    /// What is wrong and how to fix it.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.component {
            Some(component) => write!(formatter, "{} [{component}] {}", self.rule, self.message),
            None => write!(formatter, "{} {}", self.rule, self.message),
        }
    }
}

/// Why a manifest could not be accepted.
///
/// The text was either not TOML of the manifest's shape, in which case
/// [`source`](std::error::Error::source) carries the parser's message, or it
/// broke rules, which [`problems`](Self::problems) lists.
#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub struct ManifestError(Failure);

impl ManifestError {
    /// Every rule the manifest breaks; empty when the text did not parse.
    #[must_use]
    pub fn problems(&self) -> &[Problem] {
        match &self.0 {
            Failure::Syntax(_) => &[],
            Failure::Invalid(problems) => problems,
        }
    }
}

#[derive(Debug, thiserror::Error)]
enum Failure {
    #[error("not a valid manifest")]
    Syntax(#[source] Box<toml::de::Error>),
    #[error("the manifest breaks {} rule(s)", .0.len())]
    Invalid(Vec<Problem>),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawManifest {
    harness: RawHarness,
    #[serde(default, rename = "component")]
    components: Vec<RawComponent>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawHarness {
    version: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawComponent {
    name: String,
    path: String,
    stack: Stack,
    topology: Topology,
    level: RawLevel,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawLevel {
    current: Level,
    /// Defaults to the current level: nothing further is owed.
    target: Option<Level>,
}

/// Validates one component, recording every rule it breaks in `problems`.
/// The sets carry the names and paths already taken.
fn check_component(
    raw: &RawComponent,
    names: &mut BTreeSet<ComponentName>,
    paths: &mut BTreeSet<String>,
    problems: &mut Vec<Problem>,
) -> Option<Component> {
    let label = raw.name.as_str();
    let name = ComponentName::new(label);
    match &name {
        None => problems.push(Problem::new(
            "MANIFEST-NAME-FORMAT",
            Some(label),
            "a component name starts with a lowercase letter and holds only lowercase letters, digits and hyphens",
        )),
        Some(name) if !names.insert(name.clone()) => {
            problems.push(Problem::new(
                "MANIFEST-NAME-UNIQUE",
                Some(label),
                "two components share this name; rename one",
            ));
        }
        Some(_) => {}
    }
    let path = normalize_path(&raw.path);
    match &path {
        None => problems.push(Problem::new(
            "MANIFEST-PATH-RELATIVE",
            Some(label),
            format!(
                "path {:?} must be relative to the manifest, use forward slashes and stay inside the project",
                raw.path
            ),
        )),
        Some(path) if !paths.insert(path.clone()) => {
            problems.push(Problem::new(
                "MANIFEST-PATH-UNIQUE",
                Some(label),
                format!("another component already owns path {path:?}"),
            ));
        }
        Some(_) => {}
    }
    let target = raw.level.target.unwrap_or(raw.level.current);
    let assurance = Assurance::new(raw.level.current, target);
    if assurance.is_none() {
        problems.push(Problem::new(
            "MANIFEST-TARGET-BELOW-CURRENT",
            Some(label),
            format!(
                "target {target} is below current {}; a target is the level being worked towards",
                raw.level.current
            ),
        ));
    }
    Some(Component { name: name?, path: path?, stack: raw.stack, topology: raw.topology, assurance: assurance? })
}

/// Returns the path without a leading `./` or a trailing `/`, or `None` when
/// it is empty, absolute, uses backslashes or a drive, or leaves the project.
/// An empty or absolute path has an empty first segment, which the segment
/// rule below rejects.
fn normalize_path(path: &str) -> Option<String> {
    if path.contains(['\\', ':']) {
        return None;
    }
    let segments: Vec<&str> = path.trim_end_matches('/').split('/').filter(|segment| *segment != ".").collect();
    if segments.iter().any(|segment| segment.is_empty() || *segment == "..") {
        return None;
    }
    Some(if segments.is_empty() { ".".to_owned() } else { segments.join("/") })
}

#[cfg(test)]
#[expect(clippy::expect_used, clippy::panic, reason = "a test fails by panicking")]
pub(crate) mod tests {
    use std::fmt::Write as _;

    use proptest::prelude::*;

    use super::*;

    const VALID: &str = r#"
        [harness]
        version = "0.0.1"

        [[component]]
        name = "core"
        path = "./crates/core/"
        stack = "rust"
        topology = "library"
        level = { current = "A1", target = "A3" }

        [[component]]
        name = "tools"
        path = "tools"
        stack = "python"
        topology = "script"
        level = { current = "A0" }
    "#;

    fn problems(text: &str) -> Vec<&'static str> {
        match text.parse::<Manifest>() {
            Err(error) if !error.problems().is_empty() => error.problems().iter().map(Problem::rule).collect(),
            other => panic!("expected rule violations, got {other:?}"),
        }
    }

    #[test]
    fn valid_manifest_is_accepted_with_normalized_paths_and_default_target() {
        let manifest = VALID.parse::<Manifest>().expect("the fixture is valid");
        let core = manifest.component("core").expect("core is declared");
        let tools = manifest.component("tools").expect("tools is declared");
        assert_eq!(manifest.harness_version(), "0.0.1");
        assert_eq!(core.path(), Path::new("crates/core"));
        assert_eq!((core.stack(), tools.topology()), (Stack::Rust, Topology::Script));
        assert_eq!((core.assurance().current(), core.assurance().target()), (Level::A1, Level::A3));
        assert_eq!((tools.assurance().current(), tools.assurance().target()), (Level::A0, Level::A0));
    }

    #[test]
    fn every_problem_is_reported_not_only_the_first() {
        let text = r#"
            [harness]
            version = " "
            [[component]]
            name = "Core"
            path = "../outside"
            stack = "rust"
            topology = "library"
            level = { current = "A3", target = "A1" }
        "#;
        assert_eq!(
            problems(text),
            [
                "MANIFEST-VERSION-EMPTY",
                "MANIFEST-NAME-FORMAT",
                "MANIFEST-PATH-RELATIVE",
                "MANIFEST-TARGET-BELOW-CURRENT"
            ]
        );
    }

    #[test]
    fn duplicate_name_and_duplicate_path_are_rejected() {
        let text = r#"
            [harness]
            version = "1"
            [[component]]
            name = "a"
            path = "x"
            stack = "rust"
            topology = "cli"
            level = { current = "A1" }
            [[component]]
            name = "a"
            path = "./x/"
            stack = "rust"
            topology = "cli"
            level = { current = "A1" }
        "#;
        assert_eq!(problems(text), ["MANIFEST-NAME-UNIQUE", "MANIFEST-PATH-UNIQUE"]);
    }

    #[test]
    fn a_name_may_hold_hyphens_and_digits_but_not_underscores_or_a_leading_digit() {
        let valid = ComponentName::new("a-b2");

        assert_eq!(valid.as_ref().map(ComponentName::as_str), Some("a-b2"));
        assert_eq!(valid.map(|name| name.to_string()).as_deref(), Some("a-b2"));
        for name in ["", "a_b", "2a", "-a", "A"] {
            assert_eq!(ComponentName::new(name), None, "{name:?}");
        }
    }

    #[test]
    fn a_problem_prints_its_rule_component_and_message() {
        let with_component = Problem::new("RULE-ID", Some("core"), "fix it");
        let without = Problem::new("RULE-ID", None, "fix it");
        assert_eq!(with_component.to_string(), "RULE-ID [core] fix it");
        assert_eq!(without.to_string(), "RULE-ID fix it");
    }

    #[test]
    fn an_invalid_manifest_reports_how_many_rules_it_breaks_and_which_component() {
        let text = "[harness]\nversion = \"1\"\n[[component]]\nname = \"a\"\npath = \"..\"\nstack = \"typescript\"\ntopology = \"frontend\"\nlevel = { current = \"A1\" }\n";

        let error = text.parse::<Manifest>().expect_err("the path leaves the project");

        assert_eq!(error.to_string(), "the manifest breaks 1 rule(s)");
        let problem = error.problems().first().expect("one problem is reported");
        assert_eq!((problem.rule(), problem.component()), ("MANIFEST-PATH-RELATIVE", Some("a")));
        assert!(problem.message().contains("stay inside the project"), "{}", problem.message());
    }

    #[test]
    fn stacks_and_topologies_print_as_written_in_a_manifest() {
        assert_eq!(
            [Stack::Rust, Stack::Python, Stack::TypeScript].map(|stack| stack.to_string()),
            ["rust", "python", "typescript"]
        );
        let topologies = [
            Topology::Library,
            Topology::Cli,
            Topology::Service,
            Topology::Worker,
            Topology::Frontend,
            Topology::Script,
        ];
        assert_eq!(
            topologies.map(|topology| topology.to_string()),
            ["library", "cli", "service", "worker", "frontend", "script"]
        );
    }

    #[test]
    fn public_types_are_send_and_sync() {
        fn assert_send_sync<T: Send + Sync + 'static>() {}
        assert_send_sync::<Manifest>();
        assert_send_sync::<ManifestError>();
        assert_send_sync::<Problem>();
    }

    #[test]
    fn unknown_field_is_a_syntax_error() {
        let text = "[harness]\nversion = \"1\"\nlevle = 3\n";

        let error = text.parse::<Manifest>().expect_err("levle is not a field of [harness]");

        assert_eq!(error.to_string(), "not a valid manifest");
        assert!(error.problems().is_empty());
        let source = std::error::Error::source(&error).map(ToString::to_string).unwrap_or_default();
        assert!(source.contains("unknown field `levle`"), "{source}");
    }

    #[test]
    fn absolute_backslash_drive_and_empty_segment_paths_are_rejected() {
        for path in ["", "/", "/abs", "a\\b", "c:/x", "a//b", "a/../b", ".."] {
            assert_eq!(normalize_path(path), None, "{path:?}");
        }
        assert_eq!(normalize_path("./").as_deref(), Some("."));
    }

    /// A manifest of `count` valid components with the given levels, as text.
    pub(crate) fn render(levels: &[(Level, Level)]) -> String {
        let mut text = String::from("[harness]\nversion = \"0.0.1\"\n");
        for (index, (current, target)) in levels.iter().enumerate() {
            writeln!(
                text,
                "[[component]]\nname = \"c{index}\"\npath = \"p/{index}\"\nstack = \"rust\"\ntopology = \"library\"\nlevel = {{ current = \"{current:?}\", target = \"{target:?}\" }}\n"
            )
            .expect("writing to a String cannot fail");
        }
        text
    }

    pub(crate) fn levels() -> impl Strategy<Value = Vec<(Level, Level)>> {
        let level = || proptest::sample::select(Level::ALL.to_vec());
        proptest::collection::vec((level(), level()).prop_map(|(a, b)| (a.min(b), a.max(b))), 0..6)
    }

    proptest! {
        #[test]
        fn parsing_arbitrary_text_never_panics(text in ".*") {
            let _ = text.parse::<Manifest>();
        }

        #[test]
        fn a_rendered_valid_manifest_parses_to_the_same_levels(levels in levels()) {
            let manifest = render(&levels).parse::<Manifest>().expect("rendered manifests are valid");
            let parsed: Vec<_> = manifest.components().iter().map(|c| (c.assurance().current(), c.assurance().target())).collect();
            prop_assert_eq!(parsed, levels);
        }

        #[test]
        fn an_accepted_path_is_relative_and_stays_inside(path in "[a-z./\\\\:]{0,12}") {
            if let Some(normal) = normalize_path(&path) {
                prop_assert!(!normal.starts_with('/'));
                prop_assert!(normal.split('/').all(|segment| segment != ".." && !segment.is_empty()));
            }
        }
    }
}
