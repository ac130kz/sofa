//! Language bindings: which commands establish each capability for a stack.
//!
//! The core knows capabilities; a binding spells each one for a language.
//! Bindings are data. The ones for the supported stacks are compiled into the
//! binary, and a project can supply its own in the same format.

use std::collections::BTreeMap;
use std::str::FromStr;

use serde::Deserialize;

use crate::capability::Capability;
use crate::manifest::Stack;
use crate::tool::{Tool, is_version};

/// The commands that establish one capability.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Check {
    commands: Vec<Vec<String>>,
    tools: Vec<String>,
    junit: Option<String>,
}

impl Check {
    /// The commands, each as a program followed by its arguments. There is at
    /// least one, and every command has a program. All must exit 0.
    #[must_use]
    pub fn commands(&self) -> &[Vec<String>] {
        &self.commands
    }

    /// Names of the tools the commands run, each declared in the binding.
    #[must_use]
    pub fn tools(&self) -> &[String] {
        &self.tools
    }

    /// Path of the `JUnit` report the commands write, relative to the project
    /// root, when the check is a test run.
    #[must_use]
    pub fn junit(&self) -> Option<&str> {
        self.junit.as_deref()
    }
}

/// The checks bound for one stack.
///
/// # Examples
///
/// ```
/// use sofa_core::{Binding, Capability, Stack};
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let binding = Binding::builtin(Stack::Rust).ok_or("rust has a built-in binding")??;
/// let format = binding.check(Capability::Format).ok_or("format is bound")?;
/// assert_eq!(format.commands(), [["cargo", "fmt", "--check"]]);
/// assert!(binding.check(Capability::Proof).is_none());
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Binding {
    stack: Stack,
    tools: BTreeMap<String, Tool>,
    checks: BTreeMap<Capability, Check>,
}

impl Binding {
    /// The binding compiled into the binary for `stack`, or `None` when the
    /// stack has none yet.
    ///
    /// The inner result is an error only if a built-in file is malformed,
    /// which the test suite rules out.
    #[must_use]
    pub fn builtin(stack: Stack) -> Option<Result<Self, BindingError>> {
        let text = match stack {
            Stack::Rust => include_str!("../bindings/rust.toml"),
            Stack::Python => include_str!("../bindings/python.toml"),
            Stack::TypeScript => return None,
        };
        Some(text.parse())
    }

    /// The stack the binding is for.
    #[must_use]
    pub const fn stack(&self) -> Stack {
        self.stack
    }

    /// The declared tool called `name`, if any.
    #[must_use]
    pub fn tool(&self, name: &str) -> Option<&Tool> {
        self.tools.get(name)
    }

    /// Every declared tool with its name, in name order.
    pub fn tools(&self) -> impl Iterator<Item = (&str, &Tool)> {
        self.tools.iter().map(|(name, tool)| (name.as_str(), tool))
    }

    /// The check bound to `capability`, if any.
    #[must_use]
    pub fn check(&self, capability: Capability) -> Option<&Check> {
        self.checks.get(&capability)
    }
}

impl FromStr for Binding {
    type Err = BindingError;

    /// Parses the text of a binding file.
    ///
    /// # Errors
    ///
    /// Fails when the text is not TOML of a binding's shape; when a
    /// capability has no command or a command has no program; when a tool's
    /// version command is empty or its pin is not a version of at least two
    /// components; or when a capability names a tool that is not declared.
    fn from_str(text: &str) -> Result<Self, BindingError> {
        let raw: RawBinding = toml::from_str(text).map_err(|error| BindingError(Failure::Syntax(Box::new(error))))?;
        let mut tools = BTreeMap::new();
        for (name, tool) in raw.tool {
            if tool.version_command.is_empty() || !is_version(&tool.version) {
                return Err(BindingError(Failure::BadTool(name)));
            }
            tools.insert(name, Tool { version_command: tool.version_command, version: tool.version });
        }
        let mut checks = BTreeMap::new();
        for (capability, check) in raw.capability {
            if check.commands.is_empty() || check.commands.iter().any(Vec::is_empty) {
                return Err(BindingError(Failure::EmptyCommand(capability)));
            }
            if let Some(tool) = check.tools.iter().find(|tool| !tools.contains_key(*tool)) {
                return Err(BindingError(Failure::UndeclaredTool(capability, tool.clone())));
            }
            checks.insert(capability, Check { commands: check.commands, tools: check.tools, junit: check.junit });
        }
        Ok(Self { stack: raw.stack, tools, checks })
    }
}

/// Why a binding file could not be accepted.
#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub struct BindingError(Failure);

#[derive(Debug, thiserror::Error)]
enum Failure {
    #[error("not a valid binding")]
    Syntax(#[source] Box<toml::de::Error>),
    #[error("capability {0} has no command, or a command with no program")]
    EmptyCommand(Capability),
    #[error("tool {0:?} needs a version command and a pinned version such as \"1.2\" or \"1.2.3\"")]
    BadTool(String),
    #[error("capability {0} uses tool {1:?}, which the binding does not declare")]
    UndeclaredTool(Capability, String),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawBinding {
    stack: Stack,
    #[serde(default)]
    tool: BTreeMap<String, RawTool>,
    #[serde(default)]
    capability: BTreeMap<Capability, RawCheck>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct RawTool {
    version_command: Vec<String>,
    version: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCheck {
    commands: Vec<Vec<String>>,
    #[serde(default)]
    tools: Vec<String>,
    junit: Option<String>,
}

#[cfg(test)]
#[expect(clippy::expect_used, reason = "a test fails by panicking")]
mod tests {
    use super::*;

    #[test]
    fn the_built_in_rust_binding_covers_every_supported_level_check() {
        let binding = Binding::builtin(Stack::Rust).expect("rust is built in").expect("the file is valid");

        let bound: Vec<_> =
            Capability::ALL.into_iter().filter(|capability| binding.check(*capability).is_some()).collect();

        assert_eq!(binding.stack(), Stack::Rust);
        assert_eq!(
            bound,
            [Capability::Format, Capability::SecretScan, Capability::Lint, Capability::Typecheck, Capability::Test]
        );
        let test = binding.check(Capability::Test).expect("test is bound");
        assert_eq!(test.junit(), Some("target/nextest/ci/junit.xml"));
        assert_eq!(test.commands().len(), 2);
        assert_eq!(test.tools(), ["cargo", "nextest"]);
        let nextest = binding.tool("nextest").expect("nextest is declared");
        assert_eq!(
            (nextest.version(), nextest.version_command()),
            ("0.9", &["cargo", "nextest", "--version"].map(String::from)[..])
        );
        let declared: Vec<_> = binding.tools().map(|(name, _)| name).collect();
        assert_eq!(declared, ["cargo", "clippy", "gitleaks", "nextest", "rustfmt"]);
    }

    #[test]
    fn every_built_in_check_names_the_tools_it_runs() {
        for stack in [Stack::Rust, Stack::Python] {
            let binding = Binding::builtin(stack).expect("the stack is built in").expect("the file is valid");
            for capability in Capability::ALL {
                if let Some(check) = binding.check(capability) {
                    assert!(!check.tools().is_empty(), "{stack} {capability} pins no tool");
                }
            }
        }
    }

    #[test]
    fn a_tool_needs_a_version_command_and_a_two_component_pin_and_must_be_declared_to_be_used() {
        let bad_pin = "stack = \"rust\"\n[tool.x]\nversion-command = [\"x\", \"-V\"]\nversion = \"8\"\n";
        let no_command = "stack = \"rust\"\n[tool.x]\nversion-command = []\nversion = \"8.1\"\n";
        let undeclared = "stack = \"rust\"\n[capability.lint]\ncommands = [[\"y\"]]\ntools = [\"y\"]\n";

        let messages =
            [bad_pin, no_command, undeclared].map(|text| text.parse::<Binding>().expect_err("unusable").to_string());

        assert_eq!(
            messages,
            [
                "tool \"x\" needs a version command and a pinned version such as \"1.2\" or \"1.2.3\"",
                "tool \"x\" needs a version command and a pinned version such as \"1.2\" or \"1.2.3\"",
                "capability lint uses tool \"y\", which the binding does not declare",
            ]
        );
    }

    #[test]
    fn the_built_in_python_binding_parses_and_typescript_has_none_yet() {
        let python = Binding::builtin(Stack::Python).expect("python is built in").expect("the file is valid");

        assert_eq!(python.stack(), Stack::Python);
        assert!(python.check(Capability::Format).is_some());
        assert_eq!(python.check(Capability::Format).and_then(Check::junit), None);
        assert!(Binding::builtin(Stack::TypeScript).is_none());
    }

    #[test]
    fn a_capability_without_a_command_or_with_an_empty_command_is_rejected() {
        for commands in ["[]", "[[]]", "[[\"true\"], []]"] {
            let text = format!("stack = \"rust\"\n[capability.lint]\ncommands = {commands}\n");

            let error = text.parse::<Binding>().expect_err("the command list is unusable");

            assert_eq!(error.to_string(), "capability lint has no command, or a command with no program");
        }
    }

    #[test]
    fn an_unknown_capability_or_field_is_a_syntax_error() {
        for text in [
            "stack = \"rust\"\n[capability.telepathy]\ncommands = [[\"true\"]]\n",
            "stack = \"rust\"\n[capability.lint]\ncommands = [[\"true\"]]\nextra = 1\n",
            "stack = \"cobol\"\n",
        ] {
            let error = text.parse::<Binding>().expect_err("the text is not a binding");

            assert_eq!(error.to_string(), "not a valid binding", "{text}");
            assert!(std::error::Error::source(&error).is_some());
        }
    }
}
