//! External tools a binding relies on, and their pinned versions.
//!
//! A check is only as reproducible as the tools it runs. A binding therefore
//! declares each tool with the command that prints its version and the
//! version it expects; a check does not run with a tool that is missing or at
//! another version.

/// An external program a binding's checks run.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Tool {
    pub(crate) version_command: Vec<String>,
    pub(crate) version: String,
}

impl Tool {
    /// The command that prints the tool's version: a program and its arguments.
    #[must_use]
    pub fn version_command(&self) -> &[String] {
        &self.version_command
    }

    /// The pinned version. `8.30` accepts any `8.30.x`; `8.30.1` accepts
    /// only that release.
    #[must_use]
    pub fn version(&self) -> &str {
        &self.version
    }

    /// Whether `found`, a version as extracted by [`first_version`], satisfies the pin.
    #[must_use]
    pub fn accepts(&self, found: &str) -> bool {
        version_matches(&self.version, found)
    }
}

/// The first version number in a tool's `--version` output: digits and dots,
/// with at least one dot, starting a word.
///
/// # Examples
///
/// ```
/// use sofa_core::first_version;
///
/// assert_eq!(first_version("cargo-nextest 0.9.137 (75ddba7e9 2026-05-26)"), Some("0.9.137"));
/// assert_eq!(first_version("rustfmt 1.11.0-stable (20ddd01716 2026-11-25)"), Some("1.11.0"));
/// assert_eq!(first_version("no version here"), None);
/// ```
#[must_use]
pub fn first_version(output: &str) -> Option<&str> {
    output
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '.'))
        .map(|word| {
            let end = word.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(word.len());
            word.get(..end).unwrap_or_default().trim_end_matches('.')
        })
        .find(|candidate| is_version(candidate))
}

/// Whether `text` is dot-separated runs of digits with at least one dot.
#[must_use]
pub fn is_version(text: &str) -> bool {
    text.contains('.') && text.split('.').all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
}

/// Whether the components of `pinned` are a prefix of those of `found`.
fn version_matches(pinned: &str, found: &str) -> bool {
    let mut found = found.split('.');
    is_version(pinned) && pinned.split('.').all(|part| found.next() == Some(part))
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn tool(version: &str) -> Tool {
        Tool { version_command: vec!["tool".to_owned(), "--version".to_owned()], version: version.to_owned() }
    }

    #[test]
    fn the_version_is_found_in_the_output_real_tools_print() {
        assert_eq!(first_version("cargo 1.100.1 (3acc79c0c 2026-11-05)"), Some("1.100.1"));
        assert_eq!(first_version("clippy 0.1.100 (20ddd01716 2026-11-25)"), Some("0.1.100"));
        assert_eq!(first_version("8.30.1\n"), Some("8.30.1"));
        assert_eq!(first_version("ruff 0.17.6"), Some("0.17.6"));
        assert_eq!(first_version("tool v2.4.3."), None, "a v prefix does not start with a digit");
        assert_eq!(first_version("build 7 of 2026-11-05"), None);
        assert_eq!(first_version("release 3.2. Next"), Some("3.2"));
        assert_eq!(first_version(""), None);
    }

    #[test]
    fn a_pin_accepts_exactly_the_versions_it_is_a_prefix_of() {
        assert!(tool("8.30").accepts("8.30.1"));
        assert!(tool("8.30.1").accepts("8.30.1"));
        assert!(!tool("8.30.1").accepts("8.30"));
        assert!(!tool("8.3").accepts("8.30.1"), "components are compared whole, not as text");
        assert!(!tool("8.30").accepts("9.30.1"));
        assert!(!tool("8").accepts("8.30.1"), "a pin names at least a major and a minor version");
        assert_eq!(tool("8.30").version(), "8.30");
        assert_eq!(tool("8.30").version_command(), ["tool", "--version"]);
    }

    #[test]
    fn a_version_is_digits_separated_by_single_dots() {
        for text in ["1.2", "0.9.137", "10.0.0.1"] {
            assert!(is_version(text), "{text}");
        }
        for text in ["", "1", "1.", ".1", "1..2", "1.x", "v1.2"] {
            assert!(!is_version(text), "{text}");
        }
    }

    proptest! {
        #[test]
        fn whatever_is_extracted_is_a_version(output in ".{0,40}") {
            if let Some(version) = first_version(&output) {
                prop_assert!(is_version(version), "{version:?}");
            }
        }

        #[test]
        fn a_version_is_found_inside_surrounding_text(parts in proptest::collection::vec(0..1000u32, 2..5)) {
            let version = parts.iter().map(u32::to_string).collect::<Vec<_>>().join(".");
            let output = format!("tool {version} (abc)");
            prop_assert_eq!(first_version(&output), Some(version.as_str()));
        }

        #[test]
        fn every_version_satisfies_its_own_prefix_pins(parts in proptest::collection::vec(0..50u32, 2..5), keep in 2..5usize) {
            let text = |parts: &[u32]| parts.iter().map(u32::to_string).collect::<Vec<_>>().join(".");
            let pinned = text(parts.get(..keep.min(parts.len())).unwrap_or(&parts));
            prop_assert!(tool(&pinned).accepts(&text(&parts)));
        }
    }
}
