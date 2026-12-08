//! The ratchet: which manifest changes weaken what a project promises.
//!
//! Raising a level is ordinary work. Lowering one, or dropping a component
//! from the manifest, removes checks, so it is reported for a human to
//! approve in the same way as a change that weakens a test.

use std::fmt;

use serde::Serialize;

use crate::level::{Assurance, Level};
use crate::manifest::{ComponentName, Manifest};

/// One way a new manifest promises less than the one it replaces.
///
/// [`Display`](fmt::Display) prints the rule identifier, the component and
/// what changed.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
#[non_exhaustive]
pub enum Weakening {
    /// A component is no longer declared, so nothing is checked for it. A
    /// rename shows up as this, alongside the new name.
    ComponentRemoved {
        /// The component that disappeared.
        component: ComponentName,
    },
    /// The level a component is held to went down.
    CurrentLowered {
        /// The component.
        component: ComponentName,
        /// The level before.
        from: Level,
        /// The level after.
        to: Level,
    },
    /// The level a component is aiming for went down.
    TargetLowered {
        /// The component.
        component: ComponentName,
        /// The target before.
        from: Level,
        /// The target after.
        to: Level,
    },
}

impl Weakening {
    /// Stable identifier of the rule, such as `RATCHET-CURRENT-LOWERED`.
    #[must_use]
    pub const fn rule(&self) -> &'static str {
        match self {
            Self::ComponentRemoved { .. } => "RATCHET-COMPONENT-REMOVED",
            Self::CurrentLowered { .. } => "RATCHET-CURRENT-LOWERED",
            Self::TargetLowered { .. } => "RATCHET-TARGET-LOWERED",
        }
    }

    /// The component the weakening concerns.
    #[must_use]
    pub const fn component(&self) -> &ComponentName {
        match self {
            Self::ComponentRemoved { component }
            | Self::CurrentLowered { component, .. }
            | Self::TargetLowered { component, .. } => component,
        }
    }
}

impl fmt::Display for Weakening {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} [{}] ", self.rule(), self.component())?;
        match self {
            Self::ComponentRemoved { .. } => formatter.write_str("no longer declared, so nothing is checked for it"),
            Self::CurrentLowered { from, to, .. } => write!(formatter, "current level {from} -> {to}"),
            Self::TargetLowered { from, to, .. } => write!(formatter, "target level {from} -> {to}"),
        }
    }
}

/// Whether moving from `base` to `head` lowers the current or target level.
#[must_use]
pub fn is_weakened(base: Assurance, head: Assurance) -> bool {
    head.current() < base.current() || head.target() < base.target()
}

/// Every way `head` promises less than `base`, in `base`'s component order.
/// Components are matched by name.
///
/// # Examples
///
/// ```
/// use sofa_core::{Manifest, weakenings};
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let manifest = |level: &str| {
///     format!(
///         "[harness]\nversion = \"1\"\n[[component]]\nname = \"ledger\"\npath = \"ledger\"\n\
///          stack = \"rust\"\ntopology = \"library\"\nlevel = {{ current = \"{level}\" }}\n"
///     )
///     .parse::<Manifest>()
/// };
/// let (mainline, proposed) = (manifest("A3")?, manifest("A2")?);
///
/// let found: Vec<String> = weakenings(&mainline, &proposed).iter().map(ToString::to_string).collect();
/// assert_eq!(
///     found,
///     ["RATCHET-CURRENT-LOWERED [ledger] current level A3 -> A2", "RATCHET-TARGET-LOWERED [ledger] target level A3 -> A2"]
/// );
/// assert!(weakenings(&proposed, &mainline).is_empty());
/// # Ok(())
/// # }
/// ```
#[must_use]
pub fn weakenings(base: &Manifest, head: &Manifest) -> Vec<Weakening> {
    let mut found = Vec::new();
    for old in base.components() {
        let component = || old.name().clone();
        let Some(new) = head.component(old.name().as_str()) else {
            found.push(Weakening::ComponentRemoved { component: component() });
            continue;
        };
        let (before, after) = (old.assurance(), new.assurance());
        if after.current() < before.current() {
            found.push(Weakening::CurrentLowered {
                component: component(),
                from: before.current(),
                to: after.current(),
            });
        }
        if after.target() < before.target() {
            found.push(Weakening::TargetLowered { component: component(), from: before.target(), to: after.target() });
        }
    }
    found
}

#[cfg(test)]
#[expect(clippy::expect_used, reason = "a test fails by panicking")]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::manifest::tests::{levels, render};

    fn manifest(levels: &[(Level, Level)]) -> Manifest {
        render(levels).parse().expect("rendered manifests are valid")
    }

    #[test]
    fn lowering_current_and_target_and_removing_a_component_are_each_reported() {
        let base = manifest(&[(Level::A2, Level::A3), (Level::A1, Level::A1)]);
        let head = manifest(&[(Level::A1, Level::A2)]);

        let found: Vec<_> = weakenings(&base, &head).iter().map(ToString::to_string).collect();

        assert_eq!(
            found,
            [
                "RATCHET-CURRENT-LOWERED [c0] current level A2 -> A1",
                "RATCHET-TARGET-LOWERED [c0] target level A3 -> A2",
                "RATCHET-COMPONENT-REMOVED [c1] no longer declared, so nothing is checked for it",
            ]
        );
    }

    #[test]
    fn adding_a_component_is_not_a_weakening() {
        let base = manifest(&[(Level::A2, Level::A2)]);
        let head = manifest(&[(Level::A2, Level::A2), (Level::A0, Level::A0)]);
        assert_eq!(weakenings(&base, &head), []);
    }

    #[test]
    fn lowering_either_level_weakens_and_raising_either_does_not() {
        let assurance = |current, target| Assurance::new(current, target).expect("target is not below current");
        let base = assurance(Level::A1, Level::A3);
        assert!(is_weakened(base, assurance(Level::A0, Level::A3)));
        assert!(is_weakened(base, assurance(Level::A1, Level::A2)));
        assert!(!is_weakened(base, base));
        assert!(!is_weakened(base, assurance(Level::A2, Level::A3)));
        assert!(!is_weakened(base, assurance(Level::A1, Level::A4)));
    }

    proptest! {
        #[test]
        fn a_single_component_is_reported_exactly_when_its_assurance_is_weakened(base in levels(), head in levels()) {
            if let (Some(&old), Some(&new)) = (base.first(), head.first()) {
                let (before, after) = (manifest(&[old]), manifest(&[new]));
                let pair = before.components().first().zip(after.components().first());
                let weakened = pair.map(|(b, a)| is_weakened(b.assurance(), a.assurance()));
                prop_assert_eq!(Some(!weakenings(&before, &after).is_empty()), weakened);
            }
        }

        #[test]
        fn a_manifest_never_weakens_itself(levels in levels()) {
            let subject = manifest(&levels);
            prop_assert_eq!(weakenings(&subject, &subject), []);
        }

        #[test]
        fn raising_every_level_to_the_top_weakens_nothing(levels in levels()) {
            let raised: Vec<_> = levels.iter().map(|_| (Level::A4, Level::A4)).collect();
            prop_assert_eq!(weakenings(&manifest(&levels), &manifest(&raised)), []);
        }

        #[test]
        fn weakenings_are_reported_exactly_when_some_component_is_weakened(base in levels(), head in levels()) {
            let expected = base.iter().enumerate().any(|(index, (current, target))| {
                head.get(index).is_none_or(|(new_current, new_target)| new_current < current || new_target < target)
            });
            prop_assert_eq!(!weakenings(&manifest(&base), &manifest(&head)).is_empty(), expected);
        }
    }
}

#[cfg(kani)]
mod proofs {
    use super::*;

    fn any_assurance() -> Assurance {
        let pick = |index: u8| match index {
            0 => Level::A0,
            1 => Level::A1,
            2 => Level::A2,
            3 => Level::A3,
            _ => Level::A4,
        };
        let (current, target): (u8, u8) = (kani::any(), kani::any());
        kani::assume(current < 5 && target < 5 && current <= target);
        match Assurance::new(pick(current), pick(target)) {
            Some(assurance) => assurance,
            None => unreachable!(),
        }
    }

    /// Nothing weakens itself.
    #[kani::proof]
    fn no_change_is_not_a_weakening() {
        let assurance = any_assurance();
        assert!(!is_weakened(assurance, assurance));
    }

    /// A chain of accepted steps cannot add up to a weakening, so the ratchet
    /// cannot be defeated by lowering a level in several small changes.
    #[kani::proof]
    fn accepted_steps_compose() {
        let (first, second, third) = (any_assurance(), any_assurance(), any_assurance());
        kani::assume(!is_weakened(first, second) && !is_weakened(second, third));
        assert!(!is_weakened(first, third));
    }

    /// An accepted step never removes a required capability.
    #[kani::proof]
    #[kani::unwind(16)]
    fn an_accepted_step_keeps_every_required_check() {
        let (base, head) = (any_assurance(), any_assurance());
        kani::assume(!is_weakened(base, head));
        assert!(base.current().required().is_subset_of(head.current().required()));
    }
}
