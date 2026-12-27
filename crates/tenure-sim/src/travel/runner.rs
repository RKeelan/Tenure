//! Dividing the work of a rebuild among threads that the host makes.

use std::sync::{Mutex, MutexGuard};

/// What runs the searches of a rebuild. The simulation makes no threads, so a host that has some
/// lends them in this way.
///
/// The result of the searches is the same on any number of threads.
pub trait Runner {
    /// Calls `work` at least once, on as many threads at a time as it likes, and returns when every
    /// call has. Each call does a share of the work, and returns when none is left to take.
    ///
    /// If a call panics, the runner panics too, once the others have returned, as
    /// [`std::thread::scope`] does. What was made is then never used.
    fn run(&self, work: &(dyn Fn() + Sync));
}

/// Runs all the work on the thread that asks for it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Alone;

impl Runner for Alone {
    fn run(&self, work: &(dyn Fn() + Sync)) {
        work();
    }
}

/// Divides `tasks` among the calls that `runner` makes of `work`, which is given those that it is to
/// do, in order. It takes each when it has done the one before.
///
/// # Panics
///
/// If the runner returns before every task is done, which it does only if it breaks a rule of
/// [`Runner`].
pub(super) fn share<T: Send>(
    runner: &dyn Runner,
    tasks: Vec<T>,
    work: impl Fn(&mut dyn Iterator<Item = T>) + Sync,
) {
    let count = tasks.len();
    let tasks = Mutex::new(tasks.into_iter());
    let done = Mutex::new(0);
    runner.run(&|| {
        let mut taken = 0;
        work(&mut std::iter::from_fn(|| {
            let task = lock(&tasks).next();
            taken += usize::from(task.is_some());
            task
        }));
        *lock(&done) += taken;
    });
    assert_eq!(*lock(&done), count, "a runner does all the work");
}

/// What a lock guards.
///
/// # Panics
///
/// If another thread panicked while it held the lock, so that the work has failed.
pub(super) fn lock<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().expect("no other thread has panicked")
}
