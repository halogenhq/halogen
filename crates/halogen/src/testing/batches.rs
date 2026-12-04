use laravel::queue::{PushedBatch, QueueFake};

use crate::Resource;

/// Assertions on the queued exports and the imports that laravel-rust's queue fake recorded, which
/// it holds without running their jobs:
///
/// ```ignore
/// use halogen::testing::prelude::*;
/// use laravel::queue;
///
/// let queue = queue::fake();
/// app.halogen().export::<SubscriberResource>().acting_as(&ann).await.assert_redirect();
/// queue.assert_export_queued::<SubscriberResource, _>(1);
/// ```
///
/// Without the fake, the tests' `sync` queue runs a batch's jobs and its callback during the request,
/// so a test asserts on the records, the file and the notification instead.
pub trait BatchAssertions {
    /// Assert that an export of `R`'s list was queued, in `jobs` jobs.
    ///
    /// # Panics
    ///
    /// Panics when none was.
    fn assert_export_queued<R: Resource<U> + Default, U>(&self, jobs: usize) -> &Self;

    /// Assert that an import into `R`'s records was queued, in `jobs` jobs.
    ///
    /// # Panics
    ///
    /// Panics when none was.
    fn assert_import_queued<R: Resource<U> + Default, U>(&self, jobs: usize) -> &Self;
}

impl BatchAssertions for QueueFake {
    #[track_caller]
    fn assert_export_queued<R: Resource<U> + Default, U>(&self, jobs: usize) -> &Self {
        assert_queued(self, &format!("halogen.export.{}", R::default().slug()), jobs)
    }

    #[track_caller]
    fn assert_import_queued<R: Resource<U> + Default, U>(&self, jobs: usize) -> &Self {
        assert_queued(self, &format!("halogen.import.{}", R::default().slug()), jobs)
    }
}

#[track_caller]
fn assert_queued<'a>(fake: &'a QueueFake, name: &str, jobs: usize) -> &'a QueueFake {
    let batches = fake.batches();
    assert!(
        batches
            .iter()
            .any(|batch: &PushedBatch| batch.name() == Some(name) && batch.jobs().len() == jobs),
        "expected the batch {name:?} of {jobs} job(s); recorded {:?}",
        batches
            .iter()
            .map(|batch| (batch.name().map(str::to_owned), batch.jobs().len()))
            .collect::<Vec<_>>(),
    );
    fake
}
