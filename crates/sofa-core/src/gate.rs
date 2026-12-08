//! What a check observed, and the decision that follows from it.
//!
//! Running a check is I/O and lives outside this crate. Turning what was
//! observed into a decision is a pure function, [`judge`], so the rule that
//! nothing but a clean, observed success passes can be tested and proved.

use std::fmt;

use serde::Serialize;

/// The decision a gate returns.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum Decision {
    /// The check ran and found nothing.
    Pass,
    /// The check ran and found a violation.
    Fail,
    /// No result could be established. This is never treated as success.
    Error,
}

impl Decision {
    /// Whether the decision stops the transition the gate protects. Only
    /// [`Pass`](Self::Pass) does not.
    #[must_use]
    pub const fn blocks(self) -> bool {
        !matches!(self, Self::Pass)
    }
}

impl fmt::Display for Decision {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        // `pad` honours a width, so results line up in a column.
        formatter.pad(match self {
            Self::Pass => "pass",
            Self::Fail => "fail",
            Self::Error => "error",
        })
    }
}

/// How the check's commands ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Exit {
    /// No command is bound to the capability.
    Unbound,
    /// A tool the check needs is not installed, or its version could not be read.
    ToolMissing,
    /// A tool the check needs is installed at a version other than the pinned one.
    ToolVersionMismatch,
    /// A command could not be started.
    NotStarted,
    /// A command was killed by a signal.
    Signalled,
    /// The commands ran; this is the code of the first that did not exit 0, or 0.
    Code(i32),
}

/// What happened to the source tree while the check ran.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Tree {
    /// The tree is the same after the check as before.
    Unchanged,
    /// The check changed tracked or untracked files.
    Mutated,
    /// The tree could not be hashed, so a change cannot be ruled out.
    Unknown,
}

/// How many tests the check executed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Tests {
    /// The check is not a test run.
    NotCounted,
    /// The check is a test run and its report is missing or unreadable.
    ReportMissing,
    /// The report says this many tests ran.
    Ran(u64),
}

/// Why a gate decided as it did. [`Display`](fmt::Display) prints a sentence
/// that says what to do next.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Reason {
    /// Everything observed was clean.
    Clean,
    /// No command is bound.
    Unbound,
    /// A required tool is missing.
    ToolMissing,
    /// A required tool is at the wrong version.
    ToolVersionMismatch,
    /// A command could not be started.
    NotStarted,
    /// A command was killed by a signal.
    Signalled,
    /// A command exited with this non-zero code.
    ExitCode(i32),
    /// The check changed the tree it was checking.
    TreeMutated,
    /// The tree could not be hashed.
    TreeUnknown,
    /// The test report is missing.
    TestReportMissing,
    /// The test run executed no tests.
    NoTestsRan,
}

impl Reason {
    /// The decision this reason leads to.
    #[must_use]
    pub const fn decision(self) -> Decision {
        match self {
            Self::Clean => Decision::Pass,
            Self::ExitCode(_) | Self::TreeMutated | Self::NoTestsRan => Decision::Fail,
            Self::Unbound
            | Self::ToolMissing
            | Self::ToolVersionMismatch
            | Self::NotStarted
            | Self::Signalled
            | Self::TreeUnknown
            | Self::TestReportMissing => Decision::Error,
        }
    }
}

impl fmt::Display for Reason {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Clean => formatter.write_str("clean"),
            Self::Unbound => formatter.write_str("no command is bound to this capability for the component's stack"),
            Self::ToolMissing => formatter.write_str("a pinned tool is not installed or does not report a version"),
            Self::ToolVersionMismatch => {
                formatter.write_str("a tool is installed at a version other than the one the binding pins")
            }
            Self::NotStarted => formatter.write_str("a command could not be started; is its tool installed?"),
            Self::Signalled => formatter.write_str("a command was killed by a signal"),
            Self::ExitCode(code) => write!(formatter, "a command exited with code {code}"),
            Self::TreeMutated => {
                formatter.write_str("the check changed files; a check must leave the tree as it found it")
            }
            Self::TreeUnknown => formatter.write_str("the tree could not be hashed; run inside a git repository"),
            Self::TestReportMissing => {
                formatter.write_str("the test report is missing, so no executed test was observed")
            }
            Self::NoTestsRan => formatter.write_str("the test run executed no tests"),
        }
    }
}

/// Decides a gate from what its check observed.
///
/// A gate passes only when its commands all exited 0, the tree is known to be
/// unchanged, and a test run is known to have executed at least one test.
/// The first problem found, in that order, is the reason.
///
/// # Examples
///
/// A green test command that ran nothing does not pass:
///
/// ```
/// use sofa_core::{Decision, Exit, Reason, Tests, Tree, judge};
///
/// let reason = judge(Exit::Code(0), Tree::Unchanged, Tests::Ran(0));
/// assert_eq!(reason, Reason::NoTestsRan);
/// assert_eq!(reason.decision(), Decision::Fail);
/// ```
#[must_use]
pub const fn judge(exit: Exit, tree: Tree, tests: Tests) -> Reason {
    match exit {
        Exit::Unbound => return Reason::Unbound,
        Exit::ToolMissing => return Reason::ToolMissing,
        Exit::ToolVersionMismatch => return Reason::ToolVersionMismatch,
        Exit::NotStarted => return Reason::NotStarted,
        Exit::Signalled => return Reason::Signalled,
        Exit::Code(0) => {}
        Exit::Code(code) => return Reason::ExitCode(code),
    }
    match tree {
        Tree::Mutated => return Reason::TreeMutated,
        Tree::Unknown => return Reason::TreeUnknown,
        Tree::Unchanged => {}
    }
    match tests {
        Tests::ReportMissing => Reason::TestReportMissing,
        Tests::Ran(0) => Reason::NoTestsRan,
        Tests::NotCounted | Tests::Ran(_) => Reason::Clean,
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn exit() -> impl Strategy<Value = Exit> {
        prop_oneof![
            Just(Exit::Unbound),
            Just(Exit::ToolMissing),
            Just(Exit::ToolVersionMismatch),
            Just(Exit::NotStarted),
            Just(Exit::Signalled),
            Just(Exit::Code(0)),
            any::<i32>().prop_map(Exit::Code)
        ]
    }

    fn tree() -> impl Strategy<Value = Tree> {
        prop_oneof![Just(Tree::Unchanged), Just(Tree::Mutated), Just(Tree::Unknown)]
    }

    fn tests() -> impl Strategy<Value = Tests> {
        prop_oneof![Just(Tests::NotCounted), Just(Tests::ReportMissing), (0..3u64).prop_map(Tests::Ran)]
    }

    #[test]
    fn each_problem_has_its_reason_and_the_first_one_found_wins() {
        let clean = (Exit::Code(0), Tree::Unchanged, Tests::Ran(3));

        assert_eq!(judge(clean.0, clean.1, clean.2), Reason::Clean);
        assert_eq!(judge(clean.0, clean.1, Tests::NotCounted), Reason::Clean);
        assert_eq!(judge(Exit::Unbound, Tree::Mutated, Tests::Ran(0)), Reason::Unbound);
        assert_eq!(judge(Exit::ToolMissing, Tree::Mutated, Tests::Ran(0)), Reason::ToolMissing);
        assert_eq!(judge(Exit::ToolVersionMismatch, Tree::Mutated, Tests::Ran(0)), Reason::ToolVersionMismatch);
        assert_eq!(judge(Exit::NotStarted, Tree::Mutated, Tests::Ran(0)), Reason::NotStarted);
        assert_eq!(judge(Exit::Signalled, Tree::Mutated, Tests::Ran(0)), Reason::Signalled);
        assert_eq!(judge(Exit::Code(101), Tree::Mutated, Tests::Ran(0)), Reason::ExitCode(101));
        assert_eq!(judge(clean.0, Tree::Mutated, Tests::Ran(0)), Reason::TreeMutated);
        assert_eq!(judge(clean.0, Tree::Unknown, Tests::Ran(0)), Reason::TreeUnknown);
        assert_eq!(judge(clean.0, clean.1, Tests::ReportMissing), Reason::TestReportMissing);
        assert_eq!(judge(clean.0, clean.1, Tests::Ran(0)), Reason::NoTestsRan);
    }

    #[test]
    fn violations_fail_missing_evidence_errors_and_only_clean_passes() {
        let decisions = [
            Reason::Clean,
            Reason::ExitCode(1),
            Reason::TreeMutated,
            Reason::NoTestsRan,
            Reason::Unbound,
            Reason::ToolMissing,
            Reason::ToolVersionMismatch,
            Reason::NotStarted,
            Reason::Signalled,
            Reason::TreeUnknown,
            Reason::TestReportMissing,
        ]
        .map(Reason::decision);

        assert_eq!(decisions[..4], [Decision::Pass, Decision::Fail, Decision::Fail, Decision::Fail]);
        assert_eq!(decisions[4..], [Decision::Error; 7]);
        assert_eq!([Decision::Pass, Decision::Fail, Decision::Error].map(Decision::blocks), [false, true, true]);
    }

    #[test]
    fn decisions_and_reasons_print_for_a_reader() {
        assert_eq!([Decision::Pass, Decision::Fail, Decision::Error].map(|d| d.to_string()), ["pass", "fail", "error"]);
        assert_eq!(format!("[{:<5}]", Decision::Pass), "[pass ]");
        assert_eq!(Reason::ExitCode(101).to_string(), "a command exited with code 101");
        assert_eq!(Reason::NoTestsRan.to_string(), "the test run executed no tests");
        for reason in [
            Reason::Clean,
            Reason::Unbound,
            Reason::ToolMissing,
            Reason::ToolVersionMismatch,
            Reason::NotStarted,
            Reason::Signalled,
            Reason::TreeMutated,
            Reason::TreeUnknown,
            Reason::TestReportMissing,
        ] {
            assert!(!reason.to_string().is_empty(), "{reason:?}");
        }
    }

    proptest! {
        #[test]
        fn a_gate_passes_exactly_when_everything_observed_is_clean(exit in exit(), tree in tree(), tests in tests()) {
            let clean = exit == Exit::Code(0)
                && tree == Tree::Unchanged
                && matches!(tests, Tests::NotCounted | Tests::Ran(1..));
            prop_assert_eq!(!judge(exit, tree, tests).decision().blocks(), clean);
        }
    }
}

#[cfg(kani)]
mod proofs {
    use super::*;

    fn any_exit() -> Exit {
        match kani::any::<u8>() % 6 {
            0 => Exit::Unbound,
            1 => Exit::ToolMissing,
            2 => Exit::ToolVersionMismatch,
            3 => Exit::NotStarted,
            4 => Exit::Signalled,
            _ => Exit::Code(kani::any()),
        }
    }

    fn any_tree() -> Tree {
        match kani::any::<u8>() % 3 {
            0 => Tree::Unchanged,
            1 => Tree::Mutated,
            _ => Tree::Unknown,
        }
    }

    fn any_tests() -> Tests {
        match kani::any::<u8>() % 3 {
            0 => Tests::NotCounted,
            1 => Tests::ReportMissing,
            _ => Tests::Ran(kani::any()),
        }
    }

    /// For every exit code, tree state and test count: a gate passes only on
    /// a zero exit, an unchanged tree and, for a test run, at least one test.
    #[kani::proof]
    fn nothing_but_an_observed_clean_run_passes() {
        let (exit, tree, tests) = (any_exit(), any_tree(), any_tests());
        let passed = !judge(exit, tree, tests).decision().blocks();
        let clean =
            exit == Exit::Code(0) && tree == Tree::Unchanged && matches!(tests, Tests::NotCounted | Tests::Ran(1..));
        assert!(passed == clean);
    }
}
