//! The checks a harness can run, and sets of them.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::level::Level;

/// One kind of check, named by what it establishes and not by the tool that
/// runs it. A language binding maps each capability to a command.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum Capability {
    /// Source is in the formatter's canonical form.
    Format,
    /// No credential is present in the tree.
    SecretScan,
    /// Lint rules pass.
    Lint,
    /// The strictest available static type check passes.
    Typecheck,
    /// Small tests pass, including tests of error paths.
    Test,
    /// Declared dependency directions hold.
    Arch,
    /// Changed lines are covered at least as well as the recorded baseline.
    Coverage,
    /// Each integration point is tested against its interface specification.
    Contract,
    /// Decision records, diagrams and reference documentation match the code.
    Docs,
    /// Dependencies are locked and pass the dependency policy.
    Supply,
    /// Property-based and stateful tests pass.
    Pbt,
    /// Mutation testing on changed code meets the recorded score.
    Mutation,
    /// An executable specification is model-checked.
    Model,
    /// The implementation is shown to conform to the specification.
    Conformance,
    /// Stated properties carry a machine-checked proof.
    Proof,
}

impl Capability {
    /// Every capability, in declaration order.
    pub const ALL: [Self; 15] = [
        Self::Format,
        Self::SecretScan,
        Self::Lint,
        Self::Typecheck,
        Self::Test,
        Self::Arch,
        Self::Coverage,
        Self::Contract,
        Self::Docs,
        Self::Supply,
        Self::Pbt,
        Self::Mutation,
        Self::Model,
        Self::Conformance,
        Self::Proof,
    ];

    /// The lowest level that requires this capability.
    #[must_use]
    pub const fn introduced_at(self) -> Level {
        match self {
            Self::Format | Self::SecretScan => Level::A0,
            Self::Lint | Self::Typecheck | Self::Test => Level::A1,
            Self::Arch | Self::Coverage | Self::Contract | Self::Docs | Self::Supply => Level::A2,
            Self::Pbt | Self::Mutation | Self::Model | Self::Conformance => Level::A3,
            Self::Proof => Level::A4,
        }
    }

    /// The name used in manifests, bindings and reports; also what
    /// [`Display`](fmt::Display) prints.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Format => "format",
            Self::SecretScan => "secret-scan",
            Self::Lint => "lint",
            Self::Typecheck => "typecheck",
            Self::Test => "test",
            Self::Arch => "arch",
            Self::Coverage => "coverage",
            Self::Contract => "contract",
            Self::Docs => "docs",
            Self::Supply => "supply",
            Self::Pbt => "pbt",
            Self::Mutation => "mutation",
            Self::Model => "model",
            Self::Conformance => "conformance",
            Self::Proof => "proof",
        }
    }

    const fn bit(self) -> u16 {
        1 << (self as u16)
    }
}

impl fmt::Display for Capability {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}

/// A set of capabilities.
///
/// # Examples
///
/// ```
/// use sofa_core::{Capability, CapabilitySet, Level};
///
/// let wanted: CapabilitySet = [Capability::Lint, Capability::Pbt].into_iter().collect();
/// let missing = wanted.difference(Level::A1.required());
/// assert_eq!(missing.to_string(), "pbt");
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct CapabilitySet(u16);

impl CapabilitySet {
    /// The set with no capabilities.
    pub const EMPTY: Self = Self(0);

    /// Creates an empty set.
    #[must_use]
    pub const fn new() -> Self {
        Self::EMPTY
    }

    /// Returns this set with `capability` added.
    #[must_use]
    pub const fn with(self, capability: Capability) -> Self {
        Self(self.0 | capability.bit())
    }

    /// Whether `capability` is in the set.
    #[must_use]
    pub const fn contains(self, capability: Capability) -> bool {
        self.0 & capability.bit() != 0
    }

    /// Whether every capability in this set is also in `other`.
    #[must_use]
    pub const fn is_subset_of(self, other: Self) -> bool {
        self.0 & !other.0 == 0
    }

    /// The capabilities in this set that are not in `other`.
    #[must_use]
    pub const fn difference(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    /// Whether the set has no capabilities.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// The number of capabilities in the set.
    #[must_use]
    pub const fn len(self) -> u32 {
        self.0.count_ones()
    }

    /// The capabilities in the set, in declaration order.
    #[must_use]
    pub const fn iter(self) -> Iter {
        Iter { remaining: self }
    }
}

/// Iterator over a [`CapabilitySet`], in declaration order.
#[derive(Clone, Debug)]
pub struct Iter {
    remaining: CapabilitySet,
}

impl Iterator for Iter {
    type Item = Capability;

    fn next(&mut self) -> Option<Capability> {
        let next = Capability::ALL.into_iter().find(|capability| self.remaining.contains(*capability))?;
        self.remaining = self.remaining.difference(CapabilitySet::EMPTY.with(next));
        Some(next)
    }
}

impl IntoIterator for CapabilitySet {
    type Item = Capability;
    type IntoIter = Iter;

    fn into_iter(self) -> Iter {
        self.iter()
    }
}

impl FromIterator<Capability> for CapabilitySet {
    fn from_iter<I: IntoIterator<Item = Capability>>(capabilities: I) -> Self {
        capabilities.into_iter().fold(Self::EMPTY, Self::with)
    }
}

impl Extend<Capability> for CapabilitySet {
    fn extend<I: IntoIterator<Item = Capability>>(&mut self, capabilities: I) {
        *self = capabilities.into_iter().fold(*self, Self::with);
    }
}

/// Prints the names separated by `", "`, or `nothing` for the empty set.
impl fmt::Display for CapabilitySet {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_empty() {
            return formatter.write_str("nothing");
        }
        for (position, capability) in self.iter().enumerate() {
            if position > 0 {
                formatter.write_str(", ")?;
            }
            formatter.write_str(capability.name())?;
        }
        Ok(())
    }
}

impl Serialize for CapabilitySet {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(*self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_the_kebab_case_identifiers_used_in_reports() {
        let names: Vec<_> = Capability::ALL.into_iter().map(|capability| capability.to_string()).collect();
        assert_eq!(
            names,
            [
                "format",
                "secret-scan",
                "lint",
                "typecheck",
                "test",
                "arch",
                "coverage",
                "contract",
                "docs",
                "supply",
                "pbt",
                "mutation",
                "model",
                "conformance",
                "proof"
            ]
        );
    }

    #[test]
    fn adding_a_capability_twice_keeps_it_in_the_set() {
        let set = CapabilitySet::new().with(Capability::Lint).with(Capability::Lint);

        assert!(set.contains(Capability::Lint));
        assert_eq!(set.len(), 1);
    }

    #[test]
    fn a_set_is_not_a_subset_of_one_that_lacks_a_member() {
        let lint = CapabilitySet::EMPTY.with(Capability::Lint);
        let test = CapabilitySet::EMPTY.with(Capability::Test);

        assert!(!lint.is_subset_of(test));
        assert!(lint.is_subset_of(lint.with(Capability::Test)));
        assert_eq!(lint.with(Capability::Test).difference(test), lint);
    }

    #[test]
    fn a_set_collects_extends_and_iterates_in_declaration_order() {
        let mut set: CapabilitySet = [Capability::Proof, Capability::Format].into_iter().collect();
        set.extend([Capability::Lint, Capability::Format]);

        let members: Vec<_> = set.into_iter().collect();

        assert_eq!(members, [Capability::Format, Capability::Lint, Capability::Proof]);
    }

    #[test]
    fn a_set_prints_its_names_and_the_empty_set_prints_nothing() {
        let set = CapabilitySet::EMPTY.with(Capability::SecretScan).with(Capability::Format);

        assert_eq!(set.to_string(), "format, secret-scan");
        assert_eq!(CapabilitySet::EMPTY.to_string(), "nothing");
    }
}
