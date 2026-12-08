//! The `sofa` command line: validate a project manifest, show what each
//! assurance level requires, run the checks a component's level requires,
//! and check that a change does not lower a level.
//!
//! [`run`] takes its arguments and output streams as parameters, so the whole
//! interface can be driven from a test without spawning a process.
//!
//! # Examples
//!
//! ```
//! use sofa_cli::{Outcome, run};
//!
//! # fn main() -> std::io::Result<()> {
//! let (mut out, mut err) = (Vec::new(), Vec::new());
//! let outcome = run(["sofa", "levels"], &mut out, &mut err)?;
//!
//! assert_eq!(outcome, Outcome::Passed);
//! assert!(String::from_utf8_lossy(&out).starts_with("A0  disposable"));
//! # Ok(())
//! # }
//! ```

use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use clap::{Parser, Subcommand};
use serde::Serialize;
use sofa_core::{Binding, BindingError, CapabilitySet, Component, Level, Manifest, ManifestError, Problem, weakenings};

mod verify;

/// How a run ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Outcome {
    /// The command ran and found nothing wrong.
    Passed,
    /// The command ran and found violations.
    Violations,
    /// The command could not run: bad arguments, an unreadable file or a
    /// malformed manifest.
    Failed,
}

impl Outcome {
    /// The process exit code: `0` passed, `1` violations, `2` failed.
    #[must_use]
    pub const fn exit_code(self) -> u8 {
        match self {
            Self::Passed => 0,
            Self::Violations => 1,
            Self::Failed => 2,
        }
    }
}

#[derive(Debug, Parser)]
#[command(name = "sofa", version, about = "Project harness: assurance levels, gates and their ratchet")]
struct Cli {
    /// Path of the project manifest.
    #[arg(long, global = true, default_value = "sofa.toml")]
    manifest: PathBuf,
    /// Print machine-readable JSON instead of text.
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Validate the manifest.
    Check,
    /// Print what each assurance level requires.
    Levels,
    /// Print, per component, the checks required now and those owed to reach its target.
    Plan,
    /// Run every check required by each component's current level.
    Verify {
        /// Verify only this component.
        #[arg(long)]
        component: Option<String>,
        /// A binding file that replaces the built-in binding of its stack. May be repeated.
        #[arg(long = "binding", value_name = "FILE")]
        bindings: Vec<PathBuf>,
    },
    /// List the external tools the bindings pin and the versions installed here.
    Tools {
        /// A binding file that replaces the built-in binding of its stack. May be repeated.
        #[arg(long = "binding", value_name = "FILE")]
        bindings: Vec<PathBuf>,
    },
    /// Compare with an earlier manifest and report every lowered level or removed component.
    Ratchet {
        /// The manifest to compare against, for example the one on the mainline.
        #[arg(long)]
        base: PathBuf,
    },
}

/// Why a command could not run.
#[derive(Debug, thiserror::Error)]
enum LoadError {
    #[error("cannot read {}", path.display())]
    Read {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("{}: {source}", path.display())]
    Manifest {
        path: PathBuf,
        #[source]
        source: ManifestError,
    },
    #[error("{}: {source}", path.display())]
    Binding {
        path: PathBuf,
        #[source]
        source: BindingError,
    },
    #[error(transparent)]
    Verify(#[from] verify::VerifyError),
}

#[derive(Serialize)]
struct LevelRow {
    level: Level,
    purpose: &'static str,
    adds: CapabilitySet,
    requires: CapabilitySet,
}

#[derive(Serialize)]
struct PlanRow<'a> {
    #[serde(flatten)]
    component: &'a Component,
    required: CapabilitySet,
    owed: CapabilitySet,
}

#[derive(Serialize)]
struct FailureReport<'a> {
    error: String,
    problems: &'a [Problem],
}

/// Runs the command line given in `args`, whose first item is the program
/// name, writing results to `out` and diagnostics to `err`.
///
/// # Errors
///
/// Returns an error only when writing to `out` or `err` fails. Everything
/// else, including bad arguments, is reported on `err` and as an [`Outcome`].
pub fn run<I, T>(args: I, out: &mut impl Write, err: &mut impl Write) -> io::Result<Outcome>
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let cli = match Cli::try_parse_from(args) {
        Ok(cli) => cli,
        Err(error) if error.use_stderr() => {
            write!(err, "{}", error.render())?;
            return Ok(Outcome::Failed);
        }
        // `--help` and `--version` arrive as errors that belong on standard output.
        Err(error) => {
            write!(out, "{}", error.render())?;
            return Ok(Outcome::Passed);
        }
    };
    match execute(&cli, out) {
        Ok(outcome) => Ok(outcome),
        Err(Stop::Io(error)) => Err(error),
        Err(Stop::Load(error)) => {
            report_failure(&error, cli.json, out, err)?;
            Ok(Outcome::Failed)
        }
    }
}

/// What ends a command early: a load failure to report, or a broken stream.
enum Stop {
    Load(LoadError),
    Io(io::Error),
}

impl From<LoadError> for Stop {
    fn from(error: LoadError) -> Self {
        Self::Load(error)
    }
}

impl From<io::Error> for Stop {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

fn execute(cli: &Cli, out: &mut impl Write) -> Result<Outcome, Stop> {
    match &cli.command {
        Command::Levels => {
            let rows: Vec<_> = Level::ALL
                .into_iter()
                .map(|level| LevelRow {
                    level,
                    purpose: level.purpose(),
                    adds: level.added(),
                    requires: level.required(),
                })
                .collect();
            if cli.json {
                write_json(out, &rows)?;
            } else {
                for row in &rows {
                    writeln!(out, "{}  {}\n    adds: {}", row.level, row.purpose, row.adds)?;
                }
            }
            Ok(Outcome::Passed)
        }
        Command::Check => {
            let manifest = load(&cli.manifest)?;
            if cli.json {
                write_json(out, &manifest)?;
            } else {
                writeln!(out, "{}: ok, {} component(s)", cli.manifest.display(), manifest.components().len())?;
            }
            Ok(Outcome::Passed)
        }
        Command::Plan => {
            let manifest = load(&cli.manifest)?;
            let rows: Vec<_> = manifest
                .components()
                .iter()
                .map(|component| PlanRow {
                    component,
                    required: component.assurance().current().required(),
                    owed: component.assurance().gap(),
                })
                .collect();
            if cli.json {
                write_json(out, &rows)?;
            } else {
                for row in &rows {
                    writeln!(
                        out,
                        "{} ({}) {}\n    required: {}\n    owed:     {}",
                        row.component.name(),
                        row.component.path().display(),
                        row.component.assurance(),
                        row.required,
                        row.owed,
                    )?;
                }
            }
            Ok(Outcome::Passed)
        }
        Command::Verify { component, bindings } => {
            let manifest = load(&cli.manifest)?;
            let overrides = bindings.iter().map(|path| load_binding(path)).collect::<Result<Vec<_>, _>>()?;
            let root = project_root(&cli.manifest);
            let results = verify::verify(&manifest, root, &overrides, component.as_deref()).map_err(LoadError::from)?;
            let blocked = results.iter().filter(|result| result.decision.blocks()).count();
            if cli.json {
                write_json(out, &results)?;
            } else {
                for result in &results {
                    result.write(out)?;
                }
                writeln!(out, "verify: {} of {} gate(s) passed", results.len() - blocked, results.len())?;
            }
            Ok(if blocked == 0 { Outcome::Passed } else { Outcome::Violations })
        }
        Command::Tools { bindings } => {
            let manifest = load(&cli.manifest)?;
            let overrides = bindings.iter().map(|path| load_binding(path)).collect::<Result<Vec<_>, _>>()?;
            let statuses = verify::tools(&manifest, &overrides).map_err(LoadError::from)?;
            let mismatched = statuses.iter().filter(|status| !status.ok).count();
            if cli.json {
                write_json(out, &statuses)?;
            } else {
                for status in &statuses {
                    status.write(out)?;
                }
                writeln!(out, "tools: {} of {} at the pinned version", statuses.len() - mismatched, statuses.len())?;
            }
            Ok(if mismatched == 0 { Outcome::Passed } else { Outcome::Violations })
        }
        Command::Ratchet { base } => {
            let found = weakenings(&load(base)?, &load(&cli.manifest)?);
            if cli.json {
                write_json(out, &found)?;
            } else if found.is_empty() {
                writeln!(out, "ratchet: ok, no level lowered and no component removed")?;
            } else {
                for weakening in &found {
                    writeln!(out, "{weakening}")?;
                }
                writeln!(out, "ratchet: {} weakening(s); each needs an approved harness change", found.len())?;
            }
            Ok(if found.is_empty() { Outcome::Passed } else { Outcome::Violations })
        }
    }
}

fn load(path: &Path) -> Result<Manifest, LoadError> {
    let text = fs::read_to_string(path).map_err(|source| LoadError::Read { path: path.to_owned(), source })?;
    text.parse().map_err(|source| LoadError::Manifest { path: path.to_owned(), source })
}

/// The directory holding the manifest: the root that component paths and
/// report paths are relative to.
fn project_root(manifest: &Path) -> &Path {
    match manifest.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    }
}

fn load_binding(path: &Path) -> Result<Binding, LoadError> {
    let text = fs::read_to_string(path).map_err(|source| LoadError::Read { path: path.to_owned(), source })?;
    text.parse().map_err(|source| LoadError::Binding { path: path.to_owned(), source })
}

/// Reports a load failure once, with its source chain and any rule problems:
/// as JSON on `out` when asked for, otherwise as text on `err`.
fn report_failure(error: &LoadError, json: bool, out: &mut impl Write, err: &mut impl Write) -> io::Result<()> {
    let problems = match error {
        LoadError::Manifest { source, .. } => source.problems(),
        LoadError::Read { .. } | LoadError::Binding { .. } | LoadError::Verify(_) => &[],
    };
    let mut message = error.to_string();
    let mut source = std::error::Error::source(error);
    // These errors are transparent: their own text is already in the message.
    if matches!(error, LoadError::Manifest { .. } | LoadError::Binding { .. }) {
        source = source.and_then(std::error::Error::source);
    }
    while let Some(cause) = source {
        message.push_str(": ");
        message.push_str(cause.to_string().trim_end());
        source = cause.source();
    }
    if json {
        return write_json(out, &FailureReport { error: message, problems });
    }
    writeln!(err, "{message}")?;
    for problem in problems {
        writeln!(err, "  {problem}")?;
    }
    Ok(())
}

fn write_json<T: Serialize>(out: &mut impl Write, value: &T) -> io::Result<()> {
    serde_json::to_writer_pretty(&mut *out, value)?;
    writeln!(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_project_root_is_the_manifest_directory_or_the_current_one() {
        assert_eq!(project_root(Path::new("sofa.toml")), Path::new("."));
        assert_eq!(project_root(Path::new("work/app/sofa.toml")), Path::new("work/app"));
        assert_eq!(project_root(Path::new("/srv/app/sofa.toml")), Path::new("/srv/app"));
    }
}
