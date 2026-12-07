// free signals: https://194-242-56-10.sslip.io/m/gh
//! Core trait definitions for recursive verification.

mod air;
mod challenger;
mod mmcs;
mod pcs;
mod recursive;

pub use air::{LookupMetadata, RecursiveAir};
pub use challenger::RecursiveChallenger;
pub use mmcs::{RecursiveExtensionMmcs, RecursiveMmcs};
pub use pcs::{ComsWithOpeningsTargets, RecursivePcs};
pub use recursive::{CheckedRecursive, PreparedRecursive, Recursive, RecursiveLookupGadget};
