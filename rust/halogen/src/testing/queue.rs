use laravel::Application;
use laravel::queue::{PushedBatch, QueueFake};
use laravel::testing::{RunsWorkflows, TestWorkflow};

use crate::action::{ActionName, QueuedActions};
use crate::import::{DurableImport, QueuedImport};
use crate::page::PanelPage;
use crate::relation_manager::OwnedBy;
use crate::resource::engine::managers::ManagesRelation;
use crate::{ModelResource, Resource};

const BATCH_PREFIX: &str = "halogen.action.";

/// Assertions on the queued actions' runs that laravel-rust's queue fake recorded, which it holds
/// without running their jobs, and the jobs themselves, for a test to run one at a time (D35):
///
/// ```ignore
/// use halogen::testing::prelude::*;
/// use laravel::queue;
///
/// let queue = queue::fake();
/// app.halogen()
///     .bulk_action::<SubscriberResource, UnsubscribeSelected>(keys, FormData::new())
///     .acting_as(&editor)
///     .await
///     .assert_redirect();
/// queue.assert_action_queued::<UnsubscribeSelected>().assert_bulk_batch(100);
///
/// let (jobs, finished) = queue.queued_run::<SubscriberResource, DatabaseNotification, _>();
/// for job in jobs {
///     app.job(job).await.assert_succeeded();
/// }
/// app.callback(finished).finally().await?;
/// app.job(queue.queued_run_finish::<DatabaseNotification>()).await.assert_succeeded();
/// ```
///
/// Without the fake, the tests' `sync` queue runs a run's jobs and its callback during the request,
/// so a test asserts on the records and the notification instead.
pub trait AssertsQueuedActions: super::sealed::Sealed {
    /// Assert that a run of the action `A` was queued, from any resource.
    ///
    /// # Panics
    ///
    /// Panics when none was.
    fn assert_action_queued<A: ActionName>(&self) -> &Self;

    /// Assert that a queued action's run was queued in `jobs` jobs: one for each chunk of at most
    /// 100 selected records of a bulk action, and one for a record action's, an atomic bulk
    /// action's, a bulk collection action's or an action on no record's run.
    ///
    /// # Panics
    ///
    /// Panics when none was.
    fn assert_bulk_batch(&self, jobs: usize) -> &Self;

    /// The jobs and the callback of the run of one of `R`'s own actions that was queued last, of
    /// the panel's notification store `S`, which laravel-rust's `app.job(..)` and `app.callback(..)`
    /// run, as workers would, with the records or the user's access changing between them. A run of
    /// a relation manager's action on one of `R`'s records is the manager's, which
    /// [`queued_relation_manager_run`](Self::queued_relation_manager_run) finds.
    ///
    /// # Panics
    ///
    /// Panics when no run of `R`'s actions was queued.
    fn queued_run<R: Resource<U> + Default, S: QueuedActions, U>(&self) -> (Vec<S::Job>, S::Finished);

    /// The jobs and the callback of the run of one of the page `P`'s header actions that was queued
    /// last, as [`queued_run`](Self::queued_run) finds a resource's.
    ///
    /// # Panics
    ///
    /// Panics when no run of `P`'s actions was queued.
    fn queued_page_run<P: PanelPage, S: QueuedActions>(&self) -> (Vec<S::Job>, S::Finished);

    /// The jobs and the callback of the run of an action of the relation manager `M`, on a record of
    /// `R`, that was queued last, as [`queued_run`](Self::queued_run) finds a resource's.
    ///
    /// # Panics
    ///
    /// Panics when no run of `M`'s actions was queued.
    fn queued_relation_manager_run<R, M, S, U>(&self) -> (Vec<S::Job>, S::Finished)
    where
        R: Resource<U> + ModelResource + Default,
        M: ManagesRelation<U> + OwnedBy<R::Model> + Default,
        S: QueuedActions;

    /// The last job of the run whose callback ran last, which laravel-rust's `app.job(..)` runs: it
    /// tells the user how the run went.
    ///
    /// # Panics
    ///
    /// Panics when no run's callback ran.
    fn queued_run_finish<S: QueuedActions>(&self) -> S::Finish;
}

impl AssertsQueuedActions for QueueFake {
    #[track_caller]
    fn assert_action_queued<A: ActionName>(&self) -> &Self {
        let suffix = format!(".{}", A::NAME);
        let names = action_batches(self);
        assert!(
            names.iter().any(|(name, _)| name.ends_with(&suffix)),
            "expected a queued run of the action `{}`; recorded {names:?}",
            A::NAME,
        );
        self
    }

    #[track_caller]
    fn assert_bulk_batch(&self, jobs: usize) -> &Self {
        let names = action_batches(self);
        assert!(
            names.iter().any(|(_, count)| *count == jobs),
            "expected a queued run of {jobs} job(s); recorded {names:?}",
        );
        self
    }

    #[track_caller]
    fn queued_run<R: Resource<U> + Default, S: QueuedActions, U>(&self) -> (Vec<S::Job>, S::Finished) {
        let slug = R::default().identity().slug().to_owned();
        let prefix = format!("{BATCH_PREFIX}{slug}.");
        // A resource that its configuration files in a cluster runs under its path, as `website/redirects`.
        let in_cluster = format!("/{slug}.");
        let of_resource =
            |name: &str| name.starts_with(&prefix) || name.starts_with(BATCH_PREFIX) && name.contains(&in_cluster);
        queued_batch::<S>(self, of_resource, &slug)
    }

    #[track_caller]
    fn queued_page_run<P: PanelPage, S: QueuedActions>(&self) -> (Vec<S::Job>, S::Finished) {
        // A page in a cluster runs under its path, as `website/settings`.
        let at_page = |name: &str| {
            let page = name.strip_prefix(BATCH_PREFIX).and_then(|rest| rest.rsplit_once('.'));
            page.is_some_and(|(path, _)| path.rsplit('/').next() == Some(P::SLUG))
        };
        queued_batch::<S>(self, at_page, P::SLUG)
    }

    #[track_caller]
    fn queued_relation_manager_run<R, M, S, U>(&self) -> (Vec<S::Job>, S::Finished)
    where
        R: Resource<U> + ModelResource + Default,
        M: ManagesRelation<U> + OwnedBy<R::Model> + Default,
        S: QueuedActions,
    {
        let run = format!("{}.{}", R::default().identity().slug(), M::default().relationship());
        let prefix = format!("{BATCH_PREFIX}{run}.");
        queued_batch::<S>(self, |name| name.starts_with(&prefix), &run)
    }

    #[track_caller]
    fn queued_run_finish<S: QueuedActions>(&self) -> S::Finish {
        let finish = self.pushed::<S::Finish>().pop().expect(
            "expected the callback of a queued run to have run: run it with `app.callback(finished).finally()`",
        );
        S::Finish::clone(finish.job())
    }
}

#[track_caller]
fn queued_batch<Q: QueuedActions>(
    queue: &QueueFake,
    named: impl Fn(&str) -> bool,
    of: &str,
) -> (Vec<Q::Job>, Q::Finished) {
    let batch = queue
        .batches()
        .into_iter()
        .rfind(|batch| batch.name().is_some_and(&named) && batch.jobs().get::<Q::Job>(0).is_some())
        .unwrap_or_else(|| panic!("expected a queued run of an action of `{of}`"));
    let jobs = batch.jobs();
    let runs = (0..jobs.len())
        .map(|index| {
            let job = jobs.get::<Q::Job>(index).expect("each job of the batch runs a chunk");
            Q::Job::clone(&job)
        })
        .collect();
    let finished = batch
        .finally()
        .get::<Q::Finished>(0)
        .expect("the batch has its callback");
    (runs, Q::Finished::clone(&finished))
}

fn action_batches(queue: &QueueFake) -> Vec<(String, usize)> {
    queue
        .batches()
        .iter()
        .filter_map(|batch: &PushedBatch| {
            let name = batch.name()?.to_owned();
            name.starts_with(BATCH_PREFIX).then(|| (name, batch.jobs().len()))
        })
        .collect()
}

/// Runs a resource's durable import in the test's process, over laravel-rust's workflow test
/// helpers, as a worker would, stopping where the test says. A dispatch step's output is the ID of
/// the batch that it queued, which the run reads once its callback is late:
///
/// ```ignore
/// use halogen::testing::prelude::*;
///
/// let run = app
///     .run_import_workflow::<SubscriberResource>(moderator.clone(), import.clone())
///     .claim(&import.batch_token(0))
///     .with_step("dispatch batch 0", "0198c3a0-7d6e-7c41-9a55-2f1f6f2f7a10")
///     .await;
/// run.assert_waiting_for(&import.batch_token(0));
/// ```
pub trait RunsImportWorkflows: super::sealed::Sealed {
    /// The run of `import` as `user` on `R`'s import workflow, about to start: awaiting it advances
    /// the run until it finishes or waits for a batch.
    fn run_import_workflow<R: DurableImport>(&self, user: R::User, import: QueuedImport) -> TestWorkflow<R::Workflow>;
}

impl RunsImportWorkflows for Application {
    fn run_import_workflow<R: DurableImport>(&self, user: R::User, import: QueuedImport) -> TestWorkflow<R::Workflow> {
        self.workflow(R::workflow(user, import))
    }
}
