//! Core data model of the sofa harness.
//!
//! A project declares its components in a manifest, `sofa.toml`. Each
//! [`Component`] has an [`Assurance`]: the [`Level`] it is held to today and
//! the level it is aiming for. A level requires a set of [`Capability`]
//! checks, and every level requires everything the level below it does.
//! [`weakenings`] reports where a new manifest promises less than an old one.
//! A [`Binding`] spells each capability as commands for one language, and
//! [`judge`] turns what running them observed into a [`Decision`].
//!
//! Nothing in this crate performs I/O.
//!
//! # Examples
//!
//! Find out which checks a component still owes before it reaches its target:
//!
//! ```
//! use sofa_core::{Capability, Manifest};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let manifest: Manifest = r#"
//!     [harness]
//!     version = "0.0.1"
//!
//!     [[component]]
//!     name = "ledger"
//!     path = "crates/ledger"
//!     stack = "rust"
//!     topology = "library"
//!     level = { current = "A2", target = "A3" }
//! "#
//! .parse()?;
//!
//! let ledger = manifest.component("ledger").ok_or("ledger is declared above")?;
//! let owed: Vec<Capability> = ledger.assurance().gap().into_iter().collect();
//! assert_eq!(
//!     owed,
//!     [Capability::Pbt, Capability::Mutation, Capability::Model, Capability::Conformance]
//! );
//! # Ok(())
//! # }
//! ```

mod binding;
mod capability;
mod gate;
mod level;
mod manifest;
mod ratchet;
mod tool;

#[doc(inline)]
pub use binding::{Binding, BindingError, Check};
#[doc(inline)]
pub use capability::{Capability, CapabilitySet, Iter};
#[doc(inline)]
pub use gate::{Decision, Exit, Reason, Tests, Tree, judge};
#[doc(inline)]
pub use level::{Assurance, Level, ParseLevelError};
#[doc(inline)]
pub use manifest::{Component, ComponentName, Manifest, ManifestError, Problem, Stack, Topology};
#[doc(inline)]
pub use ratchet::{Weakening, is_weakened, weakenings};
#[doc(inline)]
pub use tool::{Tool, first_version, is_version};
