//! Start a program of the system and hand it a private file. Pattern: Strategy ([`Commander`]: the real one or a test double).
//!
//! One responsibility: the start. As the user ([`Commander::run`]) or with root rights through `pkexec` ([`run_as_root`]),
//! and the file such a program is to read ([`PrivateFile`]). The person confirms root themselves; we never see a password.
//! Not here: what the program is for, reading its output, refusals of any contract, a search on the PATH, retries, the
//! cancel of a running program.
#![deny(missing_docs)]

mod commander;
mod private_file;

#[cfg(feature = "fake")]
pub mod fake;

pub use commander::{Commander, Ended, NotStarted, SystemCommander, run_as_root};
pub use private_file::PrivateFile;
