use laravel::queue::{PushedBatch, QueueFake};

use crate::Resource;
use crate::export::{ExportJobs, batch_name};

/// Assertions on the queued exports that laravel-rust's queue fake recorded, which it holds without
/// running their jobs, and the jobs themselves, for a test to run one at a time. The request queues
/// the job that plans the export, and that job queues the batch:
///
/// ```ignore
/// use halogen::testing::prelude::*;
/// use laravel::queue;
///
/// let queue = queue::fake();
/// app.halogen().export::<SubscriberResource>().acting_as(&ann).await.assert_redirect();
/// app.job(queue.queued_export_plan::<SubscriberResource, _>()).await.assert_succeeded();
/// queue.assert_export_queued::<SubscriberResource, _>(1);
///
/// let (jobs, finished) = queue.queued_export::<SubscriberResource, _>();
/// for job in jobs {
///     app.job(job).await.assert_succeeded();
/// }
/// app.callback(finished).then().await?;
/// app.job(queue.queued_export_finish::<SubscriberResource, _>()).await.assert_succeeded();
/// ```
///
/// Without the fake, the tests' `sync` queue runs the plan, the batch's jobs and its callback during
/// the request, so a test asserts on the file and the notification instead.
pub trait AssertsQueuedExports: super::sealed::Sealed {
    /// The job that plans the export of `R`'s list that was queued last, which laravel-rust's
    /// `app.job(..)` runs, as a worker would: it freezes the keys of the list's records, in its
    /// order, and queues the batch that writes them.
    ///
    /// # Panics
    ///
    /// Panics when no export of `R`'s list was queued.
    fn queued_export_plan<R: Resource<U> + ExportJobs + Default, U>(&self) -> R::Plan;

    /// Assert that the plan of an export of `R`'s list queued its batch, in `jobs` jobs: one for each
    /// range of at most [`RANGE_ROWS`](crate::export::RANGE_ROWS) records of the list's order.
    ///
    /// # Panics
    ///
    /// Panics when none was.
    fn assert_export_queued<R: Resource<U> + Default, U>(&self, jobs: usize) -> &Self;

    /// The jobs and the callback of the export of `R`'s list that was queued last, which
    /// laravel-rust's `app.job(..)` and `app.callback(..)` run, as workers would, with the list
    /// changing between them.
    ///
    /// # Panics
    ///
    /// Panics when no export of `R`'s list was queued.
    fn queued_export<R: Resource<U> + ExportJobs + Default, U>(&self) -> (Vec<R::Chunk>, R::Finished);

    /// The last job of the export of `R`'s list whose callback ran last, which laravel-rust's
    /// `app.job(..)` runs: after `then()`, it writes the file and sends its link, and after `catch()`,
    /// it tells the user that the export failed.
    ///
    /// # Panics
    ///
    /// Panics when no callback of an export of `R`'s list ran.
    fn queued_export_finish<R: Resource<U> + ExportJobs + Default, U>(&self) -> R::Finish;
}

impl AssertsQueuedExports for QueueFake {
    #[track_caller]
    fn queued_export_plan<R: Resource<U> + ExportJobs + Default, U>(&self) -> R::Plan {
        let plan = self.pushed::<R::Plan>().pop().unwrap_or_else(|| {
            panic!(
                "expected an export of `{}` to be queued",
                R::default().identity().slug()
            )
        });
        R::Plan::clone(plan.job())
    }

    #[track_caller]
    fn assert_export_queued<R: Resource<U> + Default, U>(&self, jobs: usize) -> &Self {
        let name = export_batch::<R, U>();
        let batches = self.batches();
        assert!(
            batches
                .iter()
                .any(|batch: &PushedBatch| batch.name() == Some(name.as_str()) && batch.jobs().len() == jobs),
            "expected the batch {name:?} of {jobs} job(s); recorded {:?}",
            batches
                .iter()
                .map(|batch| (batch.name().map(str::to_owned), batch.jobs().len()))
                .collect::<Vec<_>>(),
        );
        self
    }

    #[track_caller]
    fn queued_export<R: Resource<U> + ExportJobs + Default, U>(&self) -> (Vec<R::Chunk>, R::Finished) {
        let name = export_batch::<R, U>();
        let batch = self
            .batches()
            .into_iter()
            .rfind(|batch| batch.name() == Some(name.as_str()))
            .unwrap_or_else(|| panic!("expected the batch {name:?}"));
        let jobs = batch.jobs();
        let chunks = (0..jobs.len())
            .map(|index| {
                let job = jobs
                    .get::<R::Chunk>(index)
                    .expect("each job of the batch writes a range");
                R::Chunk::clone(&job)
            })
            .collect();
        let finished = batch.then().get::<R::Finished>(0).expect("the batch has its callback");
        (chunks, R::Finished::clone(&finished))
    }

    #[track_caller]
    fn queued_export_finish<R: Resource<U> + ExportJobs + Default, U>(&self) -> R::Finish {
        let finish = self.pushed::<R::Finish>().pop().unwrap_or_else(|| {
            panic!(
                "expected the callback of an export of `{}` to have run: run it with `app.callback(finished).then()`",
                R::default().identity().slug()
            )
        });
        R::Finish::clone(finish.job())
    }
}

fn export_batch<R: Resource<U> + Default, U>() -> String {
    batch_name("export", R::default().identity().slug(), None, None)
}
