use crate::outcome::Outcome;
use crate::step::Step;

/// One unit of work that produces an [`Outcome`]: a [`Step`], or work `sisho`
/// does in-process.
///
/// Jobs of both kinds sit in the same list, which is why this is a type of its
/// own rather than a bare closure.
pub struct Job<'a>(Box<dyn FnOnce() -> Outcome + Send + 'a>);

impl<'a> Job<'a> {
    /// A job that runs `work`.
    pub fn new(work: impl FnOnce() -> Outcome + Send + 'a) -> Self {
        Self(Box::new(work))
    }

    /// A job that runs `step` as a subprocess.
    pub fn step(step: &'a Step) -> Self {
        Self::new(|| step.run())
    }
}

/// Run `jobs` in parallel within the jobserver budget, calling `on_complete`
/// with each job's index and outcome as soon as it finishes, and return all
/// outcomes in the original order.
///
/// A job holds its slot while it runs, so a step it starts runs on that slot
/// and draws on the same jobserver for anything beyond it.
pub fn run_parallel_streaming<F>(jobs: Vec<Job<'_>>, on_complete: F) -> Vec<Outcome>
where
    F: Fn(usize, Outcome) + Send + Sync,
{
    jobserver_pool::map(jobs.into_iter().enumerate(), |(index, Job(work))| {
        let outcome = work();
        on_complete(index, outcome.clone());
        outcome
    })
}

/// Run `jobs` in parallel within the jobserver budget and return their
/// outcomes in the order the jobs were given -- not the order they finished.
///
/// If a job panics, no further job is started and the panic is passed on.
pub fn run_parallel(jobs: Vec<Job<'_>>) -> Vec<Outcome> {
    run_parallel_streaming(jobs, |_, _| {})
}
