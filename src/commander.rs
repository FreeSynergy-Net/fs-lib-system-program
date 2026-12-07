//! Pattern: Strategy - how a program of the system is started ([`Commander`]); tests hand in one that starts nothing.

use std::fmt;
use std::path::Path;
use std::process::{Command, Stdio};

/// The one program that gives root rights, after the person confirmed.
const PKEXEC: &str = "/usr/bin/pkexec";
/// A program that starts helpers finds only those of the system.
const PATH: &str = "/usr/sbin:/usr/bin:/sbin:/bin";
/// How much of an error text is kept, in bytes.
const KEPT: usize = 2048;

/// The end of `text`, at most [`KEPT`] bytes, cut between characters.
fn tail(text: &str) -> &str {
    let mut from = text.len().saturating_sub(KEPT);
    while !text.is_char_boundary(from) {
        from += 1;
    }
    &text[from..]
}

/// How a program ended.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Ended {
    /// The exit code; `None` when a signal ended it.
    pub code: Option<i32>,
    /// What it wrote to standard output.
    pub out: String,
    err: String,
}

impl Ended {
    /// A program that ended with `code`; of `err` only the end is kept.
    #[must_use]
    pub fn new(code: Option<i32>, out: &str, err: &str) -> Self {
        Self {
            code,
            out: out.to_owned(),
            err: tail(err.trim()).to_owned(),
        }
    }

    /// The last 2 KiB of what it wrote to standard error.
    #[must_use]
    pub fn error_text(&self) -> &str {
        &self.err
    }
}

/// The program could not be started, so nothing is known. The text is bounded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotStarted(pub String);

impl NotStarted {
    pub(crate) fn because(program: &str, why: &str) -> Self {
        Self(tail(&format!("{program}: {why}")).to_owned())
    }
}

impl fmt::Display for NotStarted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for NotStarted {}

/// A name is never searched for: whoever sits first on a PATH would be started.
pub(crate) fn absolute(program: &str) -> Result<(), NotStarted> {
    if Path::new(program).is_absolute() {
        Ok(())
    } else {
        Err(NotStarted::because(program, "not an absolute path"))
    }
}

/// Pattern: Strategy - starts a program and waits for it.
pub trait Commander: Send + Sync {
    /// Runs `program` with `args`; standard input is closed.
    ///
    /// # Errors
    /// [`NotStarted`]: `program` is not an absolute path, or the system could not start it.
    fn run(&self, program: &str, args: &[&str]) -> Result<Ended, NotStarted>;
}

/// The real thing.
///
/// Every program is started with `LC_ALL=C` (what it writes is read by machines, whatever the person's language) and a fixed
/// `PATH`. A start as the user inherits nothing else. The start of `pkexec` keeps the rest of the environment, until a real
/// run has proven that the prompt still appears without it; `pkexec` cleans the environment of what it starts itself.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemCommander;

impl Commander for SystemCommander {
    fn run(&self, program: &str, args: &[&str]) -> Result<Ended, NotStarted> {
        absolute(program)?;
        let mut command = Command::new(program);
        if program != PKEXEC {
            command.env_clear();
        }
        let out = command
            .env("LC_ALL", "C")
            .env("PATH", PATH)
            .args(args)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| NotStarted::because(program, &e.to_string()))?;
        Ok(Ended::new(
            out.status.code(),
            &String::from_utf8_lossy(&out.stdout),
            &String::from_utf8_lossy(&out.stderr),
        ))
    }
}

/// `/usr/bin/pkexec <program> <args>`: the person confirms, then the program runs as root.
///
/// # Errors
/// [`NotStarted`]: `program` is not an absolute path (nothing is started then), or `pkexec` could not be started.
pub fn run_as_root(
    commander: &dyn Commander,
    program: &str,
    args: &[&str],
) -> Result<Ended, NotStarted> {
    absolute(program)?;
    let mut line = vec![program];
    line.extend_from_slice(args);
    commander.run(PKEXEC, &line)
}
