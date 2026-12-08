//! Assurance levels and what each one requires.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::capability::{Capability, CapabilitySet};

/// How much verification a component is held to, from least to most.
///
/// The level follows from what a failure of the component would cost, in the
/// manner of graded assurance in safety engineering. Each level requires
/// everything the level below it does.
///
/// # Examples
///
/// ```
/// use sofa_core::{Capability, Level};
///
/// // A critical component needs a checked specification; a product one does not.
/// assert!(Level::A3.required().contains(Capability::Model));
/// assert!(!Level::A2.required().contains(Capability::Model));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Level {
    /// Disposable: a one-off script, a spike, a notebook.
    A0,
    /// Supported: glue, wrappers, read-only tooling.
    A1,
    /// Product: ordinary services and libraries.
    A2,
    /// Critical: state management, money, authentication, concurrency.
    A3,
    /// Proven: a small kernel where a defect is unacceptable.
    A4,
}

impl Level {
    /// Every level, from lowest to highest.
    pub const ALL: [Self; 5] = [Self::A0, Self::A1, Self::A2, Self::A3, Self::A4];

    /// The capabilities a component at this level must pass.
    #[must_use]
    pub fn required(self) -> CapabilitySet {
        Capability::ALL.into_iter().filter(|capability| capability.introduced_at() <= self).collect()
    }

    /// The capabilities this level requires that the level below does not.
    #[must_use]
    pub fn added(self) -> CapabilitySet {
        Capability::ALL.into_iter().filter(|capability| capability.introduced_at() == self).collect()
    }

    /// One line on what the level is meant for.
    #[must_use]
    pub const fn purpose(self) -> &'static str {
        match self {
            Self::A0 => "disposable: one-off script, spike, notebook",
            Self::A1 => "supported: glue, wrappers, read-only tooling",
            Self::A2 => "product: ordinary services and libraries",
            Self::A3 => "critical: state management, money, auth, concurrency",
            Self::A4 => "proven: a small kernel where a defect is unacceptable",
        }
    }

    /// The level's name as written in a manifest, such as `A2`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::A0 => "A0",
            Self::A1 => "A1",
            Self::A2 => "A2",
            Self::A3 => "A3",
            Self::A4 => "A4",
        }
    }
}

impl fmt::Display for Level {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}

impl FromStr for Level {
    type Err = ParseLevelError;

    fn from_str(text: &str) -> Result<Self, ParseLevelError> {
        Self::ALL.into_iter().find(|level| level.name() == text).ok_or(ParseLevelError)
    }
}

/// The text is not the name of an assurance level.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("unknown assurance level, expected one of A0, A1, A2, A3, A4")]
pub struct ParseLevelError;

/// The level a component meets today and the level it is aiming for.
///
/// The target is never below the current level. `verify` enforces the current
/// level; the difference between the two is the work still owed.
///
/// # Examples
///
/// ```
/// use sofa_core::{Assurance, Level};
///
/// let assurance = Assurance::new(Level::A1, Level::A2).ok_or("target is not below current")?;
/// assert_eq!(assurance.gap().to_string(), "arch, coverage, contract, docs, supply");
/// assert_eq!(Assurance::new(Level::A2, Level::A1), None);
/// # Ok::<(), &str>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct Assurance {
    current: Level,
    target: Level,
}

impl Assurance {
    /// Pairs a current level with a target, or returns `None` when the target
    /// is below the current level.
    #[must_use]
    pub fn new(current: Level, target: Level) -> Option<Self> {
        (target >= current).then_some(Self { current, target })
    }

    /// The level the component is held to now.
    #[must_use]
    pub const fn current(self) -> Level {
        self.current
    }

    /// The level the component is working towards.
    #[must_use]
    pub const fn target(self) -> Level {
        self.target
    }

    /// The capabilities the target requires that the current level does not.
    #[must_use]
    pub fn gap(self) -> CapabilitySet {
        self.target.required().difference(self.current.required())
    }
}

/// Prints `A1` when nothing further is owed, and `A1 -> A3` otherwise.
impl fmt::Display for Assurance {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.current == self.target {
            write!(formatter, "{}", self.current)
        } else {
            write!(formatter, "{} -> {}", self.current, self.target)
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn level() -> impl Strategy<Value = Level> {
        proptest::sample::select(Level::ALL.to_vec())
    }

    #[test]
    fn disposable_level_requires_only_format_and_secret_scan() {
        let required: Vec<_> = Level::A0.required().iter().collect();
        assert_eq!(required, [Capability::Format, Capability::SecretScan]);
    }

    #[test]
    fn highest_level_requires_every_capability() {
        assert_eq!(Level::A4.required().len(), 15);
    }

    #[test]
    fn a_lower_level_does_not_require_what_a_higher_one_adds() {
        assert!(!Level::A4.required().is_subset_of(Level::A0.required()));
        assert!(!Level::A0.required().contains(Capability::Proof));
    }

    #[test]
    fn each_level_states_its_purpose() {
        let purposes: Vec<_> = Level::ALL.into_iter().map(|level| level.purpose().split(':').next()).collect();
        assert_eq!(
            purposes,
            [Some("disposable"), Some("supported"), Some("product"), Some("critical"), Some("proven")]
        );
    }

    #[test]
    fn a_level_prints_and_parses_as_its_manifest_name() {
        for level in Level::ALL {
            assert_eq!(level.to_string().parse(), Ok(level));
        }
        assert_eq!(Level::A2.to_string(), "A2");
        assert_eq!("a2".parse::<Level>(), Err(ParseLevelError));
    }

    #[test]
    fn an_assurance_prints_one_level_when_met_and_both_when_work_is_owed() {
        let met = Assurance::new(Level::A1, Level::A1).map(|assurance| assurance.to_string());
        let owed = Assurance::new(Level::A1, Level::A3).map(|assurance| assurance.to_string());

        assert_eq!(met.as_deref(), Some("A1"));
        assert_eq!(owed.as_deref(), Some("A1 -> A3"));
    }

    #[test]
    fn target_below_current_is_rejected() {
        assert_eq!(Assurance::new(Level::A3, Level::A2), None);
    }

    #[test]
    fn gap_from_product_to_critical_is_the_critical_additions() {
        let gap: Vec<_> = Assurance::new(Level::A2, Level::A3).map(|a| a.gap().iter().collect()).unwrap_or_default();

        assert_eq!(gap, [Capability::Pbt, Capability::Mutation, Capability::Model, Capability::Conformance]);
    }

    proptest! {
        #[test]
        fn a_higher_level_requires_a_superset(low in level(), high in level()) {
            prop_assume!(low <= high);
            prop_assert!(low.required().is_subset_of(high.required()));
        }

        #[test]
        fn required_is_the_union_of_additions_up_to_the_level(subject in level()) {
            let union = Level::ALL
                .into_iter()
                .filter(|l| *l <= subject)
                .flat_map(Level::added)
                .collect::<CapabilitySet>();
            prop_assert_eq!(union, subject.required());
        }

        #[test]
        fn gap_is_empty_exactly_when_target_equals_current(current in level(), target in level()) {
            prop_assume!(target >= current);
            let assurance = Assurance::new(current, target);
            prop_assert_eq!(assurance.map(|a| a.gap().is_empty()), Some(current == target));
        }
    }
}

#[cfg(kani)]
mod proofs {
    use super::*;

    fn any_level() -> Level {
        let index: u8 = kani::any();
        kani::assume(index < 5);
        match index {
            0 => Level::A0,
            1 => Level::A1,
            2 => Level::A2,
            3 => Level::A3,
            _ => Level::A4,
        }
    }

    /// A higher level never drops a requirement of a lower one.
    #[kani::proof]
    #[kani::unwind(16)]
    fn required_is_monotone() {
        let low = any_level();
        let high = any_level();
        kani::assume(low <= high);
        assert!(low.required().is_subset_of(high.required()));
    }

    /// Every level adds at least one requirement, so two levels are never
    /// interchangeable.
    #[kani::proof]
    #[kani::unwind(16)]
    fn every_level_adds_a_requirement() {
        let level = any_level();
        assert!(!level.added().is_empty());
    }

    /// Work is owed exactly when the target is above the current level.
    #[kani::proof]
    #[kani::unwind(16)]
    fn gap_is_empty_iff_levels_are_equal() {
        let current = any_level();
        let target = any_level();
        if let Some(assurance) = Assurance::new(current, target) {
            assert!(assurance.gap().is_empty() == (current == target));
        } else {
            assert!(target < current);
        }
    }
}
