//! Pattern: Test Double - a [`Commander`] that starts nothing. Test equipment (feature `fake`).

use std::fs;
use std::sync::{Arc, Mutex, PoisonError};

use crate::commander::absolute;
use crate::{Commander, Ended, NotStarted};

/// One start that was asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    /// The program.
    pub program: String,
    /// Its arguments.
    pub args: Vec<String>,
    /// What the file named by the last argument held at the start, when there was one.
    pub file: Option<Vec<u8>>,
}

type Answer = dyn FnMut(&str, &[&str]) -> Result<Ended, NotStarted> + Send;

/// Writes down every start and answers with the given function. A clone shares both. A program that is not an absolute
/// path is refused and not written down, as by the real one.
#[derive(Clone)]
pub struct Fake {
    calls: Arc<Mutex<Vec<Call>>>,
    answer: Arc<Mutex<Box<Answer>>>,
}

impl std::fmt::Debug for Fake {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Fake")
            .field("calls", &self.calls())
            .finish_non_exhaustive()
    }
}

impl Fake {
    /// A double that answers every start with `answer`.
    #[must_use]
    pub fn new(
        answer: impl FnMut(&str, &[&str]) -> Result<Ended, NotStarted> + Send + 'static,
    ) -> Self {
        Self {
            calls: Arc::default(),
            answer: Arc::new(Mutex::new(Box::new(answer))),
        }
    }

    /// Every start so far.
    #[must_use]
    pub fn calls(&self) -> Vec<Call> {
        self.calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl Commander for Fake {
    fn run(&self, program: &str, args: &[&str]) -> Result<Ended, NotStarted> {
        absolute(program)?;
        let call = Call {
            program: program.to_owned(),
            args: args.iter().map(|a| (*a).to_owned()).collect(),
            file: args.last().and_then(|p| fs::read(p).ok()),
        };
        self.calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(call);
        let mut answer = self.answer.lock().unwrap_or_else(PoisonError::into_inner);
        answer(program, args)
    }
}
