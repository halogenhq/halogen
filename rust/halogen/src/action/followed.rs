// The queued actions, imports and exports that a user's pages follow, under one panel and tenant.

use std::time::Duration;

use laravel::cache;
use laravel::inertia::{LiveChannel, LiveListener};
use laravel::notification::Receives;
use laravel::queue::{self, BatchId};
use laravel::time::Timestamp;
use laravel::workflow::{self, RunId, Status};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::queued::LIFETIME;
use crate::cache_lock::locked;
use crate::export::queued::PLAN_TIMEOUT;
use crate::export::{owner, owner_id, owner_key};
use crate::hash::cache_key;
use crate::panel::AnyPanel;
use crate::schema::{self, props};
use crate::workplace::Workplace;
use crate::{Database, Notification, PanelUser, icon_nodes};

const PROGRESS_EVENT: &str = "halogen.queued-run";

const LOCK_SECONDS: i64 = 5;

// How long an ended run stays for each page that asks.
const ENDED: Duration = Duration::from_secs(60);

// How long a run whose jobs have all run waits for its notification.
const UNTOLD: Duration = Duration::from_secs(5 * 60);

/// How long the queue waits before it runs a job of an export, or the last one of a run, again.
pub const RETRY_AFTER: Duration = Duration::from_secs(60);

// The macros write the same number, since a job's `tries` takes a literal.
pub(crate) const TRIES: u32 = 3;

/// A queued action's run, an import or an export, as its jobs know it.
#[derive(Debug, Clone)]
pub struct FollowedRun {
    pub(crate) id: String,
    pub(crate) progress: Option<u8>,
    pub(crate) is_cancelled: bool,
    pub(crate) owner: String,
    pub(crate) workplace: Workplace,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Followed {
    id: String,
    label: String,
    records: u64,
    // The queue that the run names, or none for the connection's default.
    queue: Option<String>,
    // When its first job began, and none while it waits for a worker.
    started_at: Option<Timestamp>,
    state: State,
}

/// What the pages say of a run as the queue takes it.
pub(crate) struct Queued {
    pub(crate) label: String,
    pub(crate) records: u64,
    pub(crate) queue: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) enum State {
    // Until its batch or its workflow's run has an ID, which an export has once its plan has run.
    Waiting {
        since: Timestamp,
    },
    Action {
        batch: BatchId,
        // A run of one job has no parts to count.
        is_counted: bool,
    },
    Import {
        run: RunId,
    },
    Export {
        batch: BatchId,
    },
    Ended {
        at: Timestamp,
        progress: Option<u8>,
        is_cancelled: bool,
        notification: Box<schema::Notification>,
    },
}

fn is_past(at: Timestamp, lifetime: Duration) -> bool {
    let passed = laravel::now().timestamp().as_millisecond() - at.as_millisecond();
    u128::try_from(passed).is_ok_and(|passed| passed > lifetime.as_millis())
}

impl Followed {
    fn has_left(&self) -> bool {
        matches!(self.state, State::Ended { at, .. } if is_past(at, ENDED))
    }

    fn is_waiting(&self) -> bool {
        self.started_at.is_none() && !matches!(self.state, State::Ended { .. })
    }

    // The command of a worker that takes the run.
    fn worker_command(&self) -> String {
        match &self.queue {
            Some(queue) => format!("laravel queue:work --queue={queue}"),
            None => "laravel queue:work".to_owned(),
        }
    }

    // None once the run has left the pages.
    async fn to_props<U: PanelUser>(&self, panel: &AnyPanel<U>) -> laravel::Result<Option<props::QueuedRun>> {
        let is_waiting = self.is_waiting();
        let shown = |progress: Option<u8>, is_cancelled: bool| props::QueuedRun {
            id: self.id.clone(),
            label: self.label.clone(),
            records: self.records,
            progress: progress.filter(|_| !is_waiting),
            is_cancelled,
            is_waiting,
            worker_command: (is_waiting && laravel::config().app.debug).then(|| self.worker_command()),
            cancel_url: None,
            notification: None,
        };
        let cancellable = |progress, is_cancelled: bool| props::QueuedRun {
            cancel_url: (!is_cancelled).then(|| panel.url(&format!("/queued-runs/{}", self.id))),
            ..shown(progress, is_cancelled)
        };
        let is_untold = |finished: Option<Timestamp>| finished.is_some_and(|at| is_past(at, UNTOLD));
        // The job after an export's batch writes the whole file.
        let is_unwritten = |finished: Option<Timestamp>| {
            finished.is_some_and(|at| is_past(at, UNTOLD + (PLAN_TIMEOUT + RETRY_AFTER) * TRIES))
        };
        Ok(match &self.state {
            State::Ended {
                progress,
                is_cancelled,
                notification,
                ..
            } => (!self.has_left()).then(|| props::QueuedRun {
                notification: Some((**notification).clone()),
                ..shown(*progress, *is_cancelled)
            }),
            State::Action { batch, is_counted } => queue::find_batch(*batch)
                .await?
                .filter(|batch| !is_untold(batch.finished_at()))
                .map(|batch| cancellable(is_counted.then(|| batch.progress()), batch.is_cancelled())),
            State::Import { run } => match workflow::find(*run).await? {
                Some(run) if !is_untold(run.finished_at()) => Some(cancellable(
                    Some(crate::import::progress(&self.id, self.records).await?),
                    run.status() == Status::Cancelled,
                )),
                _ => None,
            },
            State::Export { batch } => queue::find_batch(*batch)
                .await?
                .filter(|batch| !is_unwritten(batch.finished_at()))
                .map(|_| shown(None, false)),
            State::Waiting { since } => (!is_past(*since, LIFETIME)).then(|| shown(None, false)),
        })
    }
}

async fn runs_key<U: 'static>(owner: &str, workplace: &Workplace) -> String {
    let (key, workplace) = (owner_key(owner), workplace.name());
    match crate::panel::user_type::<U>().await {
        Some(user_type) => cache_key("halogen.queued-runs", &[&user_type, &key, &workplace]),
        None => cache_key("halogen.queued-runs", &[&key, &workplace]),
    }
}

// Behind a lock, so that the runs that two tabs and two jobs change at once are all kept.
async fn change_runs<F, Fut>(key: &str, change: F) -> laravel::Result<()>
where
    F: FnOnce(Vec<Followed>) -> Fut,
    Fut: Future<Output = laravel::Result<Vec<Followed>>>,
{
    locked(&format!("{key}:lock"), LOCK_SECONDS, || async move {
        let mut runs = change(cache::get(key).await?.unwrap_or_default()).await?;
        runs.retain(|run| !run.has_left());
        if runs.is_empty() {
            cache::forget(key).await?;
        } else {
            cache::put(key, runs, LIFETIME).await?;
        }
        Ok(())
    })
    .await
}

/// Follows `run` before `start` dispatches it, since the `sync` queue ends it before the dispatch answers.
pub(crate) async fn start<U: 'static, T>(
    run: &FollowedRun,
    Queued { label, records, queue }: Queued,
    start: impl Future<Output = laravel::Result<T>>,
    state: impl FnOnce(&T) -> Option<State>,
) -> laravel::Result<T> {
    let key = runs_key::<U>(&run.owner, &run.workplace).await;
    let followed = Followed {
        id: run.id.clone(),
        label,
        records,
        queue,
        started_at: None,
        state: State::Waiting {
            since: laravel::now().timestamp(),
        },
    };
    // An import that is tried again keeps its ID, and its old notification leaves.
    change_runs(&key, |mut runs| async move {
        runs.retain(|run| run.id != followed.id);
        runs.push(followed);
        Ok(runs)
    })
    .await?;
    match start.await {
        Ok(started) => {
            if let Some(state) = state(&started) {
                enter::<U>(run, state).await?;
            }
            Ok(started)
        }
        Err(error) => {
            change_runs(&key, |mut runs| async move {
                runs.retain(|followed| followed.id != run.id);
                Ok(runs)
            })
            .await?;
            Err(error)
        }
    }
}

// A run that has ended stays ended, and one that no page started, such as an import that the application stored itself,
// isn't followed.
pub(crate) async fn enter<U: 'static>(run: &FollowedRun, state: State) -> laravel::Result<()> {
    change_runs(
        &runs_key::<U>(&run.owner, &run.workplace).await,
        |mut runs| async move {
            if let Some(followed) = runs.iter_mut().find(|followed| followed.id == run.id)
                && !matches!(followed.state, State::Ended { .. })
            {
                followed.state = state;
            }
            Ok(runs)
        },
    )
    .await
}

/// Tells the pages of the first of `run`'s jobs to begin. Each later job finds that it has. The jobs go on without it, so
/// an error is only reported.
pub(crate) async fn begin<U: PanelUser>(panel: &AnyPanel<U>, run: &FollowedRun) {
    let key = runs_key::<U>(&run.owner, &run.workplace).await;
    let runs: Vec<Followed> = match cache::get(&key).await {
        Ok(runs) => runs.unwrap_or_default(),
        Err(error) => return laravel::report(error),
    };
    if !runs
        .iter()
        .any(|followed| followed.id == run.id && followed.is_waiting())
    {
        return;
    }
    let began = change_runs(&key, |mut runs| async move {
        for followed in runs.iter_mut().filter(|followed| followed.id == run.id) {
            followed.started_at = Some(laravel::now().timestamp());
        }
        Ok(runs)
    });
    if let Err(error) = began.await {
        laravel::report(error);
    }
    progressed(panel, &run.owner, &run.id).await;
}

/// Whether `run` has a batch, or has ended.
pub(crate) async fn is_batched<U: 'static>(run: &FollowedRun) -> laravel::Result<bool> {
    let key = runs_key::<U>(&run.owner, &run.workplace).await;
    let runs: Vec<Followed> = cache::get(&key).await?.unwrap_or_default();
    Ok(runs
        .iter()
        .any(|followed| followed.id == run.id && !matches!(followed.state, State::Waiting { .. })))
}

fn told_key(id: &str) -> String {
    format!("halogen.queued-run.told:{id}")
}

/// Whether the user knows how an export or a queued action went, so that a job which the queue
/// hands out again does nothing.
pub(crate) async fn is_told(id: &str) -> laravel::Result<bool> {
    cache::has(&told_key(id)).await
}

/// Stores `notification`, which tells `user` how `run` went, and ends the run on their pages with it.
///
/// # Errors
///
/// Fails when the notification can't be stored, which leaves the run without an end.
pub async fn end_run<U: PanelUser + Receives<Database> + Sync>(
    user: &U,
    run: FollowedRun,
    notification: Notification,
) -> laravel::Result<()> {
    let told = notification.clone().into();
    notification.send_to_database(user).await?;
    if let Err(error) = cache::put(&told_key(&run.id), true, LIFETIME).await {
        laravel::report(error);
    }
    end::<U>(run, told).await;
    Ok(())
}

// Its error is reported, since a job that fails after its notification would send it again.
pub(crate) async fn end<U: PanelUser>(run: FollowedRun, mut notification: schema::Notification) {
    run.workplace.enter();
    notification.icon_nodes = icon_nodes::of(&notification);
    let state = State::Ended {
        at: laravel::now().timestamp(),
        progress: run.progress,
        is_cancelled: run.is_cancelled,
        notification: Box::new(notification),
    };
    if let Err(error) = enter::<U>(&run, state).await {
        laravel::report(error);
    }
    match crate::panel::current::<U>().await {
        Ok(panel) => progressed(&panel, &run.owner, &run.id).await,
        Err(error) => laravel::report(error),
    }
}

// Progress is a hint, so a failed broadcast doesn't fail the job.
pub(crate) async fn progressed<U: PanelUser>(panel: &AnyPanel<U>, owner: &str, id: &str) {
    if !crate::broadcast::is_connected(panel) {
        return;
    }
    let sent = laravel::broadcast::private(crate::broadcast::user_channel::<U>(&owner_id(owner)).await)
        .send(PROGRESS_EVENT, json!({ "id": id }))
        .await;
    if let Err(error) = sent {
        tracing::warn!(%error, "a queued run's progress wasn't broadcast");
    }
}

pub(crate) async fn runs<U: PanelUser>(panel: &AnyPanel<U>, user: &U) -> laravel::Result<Vec<props::QueuedRun>> {
    let key = runs_key::<U>(&owner(user), &Workplace::current()).await;
    let followed: Vec<Followed> = cache::get(&key).await?.unwrap_or_default();
    let mut shown = Vec::with_capacity(followed.len());
    let mut has_left = false;
    for run in &followed {
        match run.to_props(panel).await? {
            Some(run) => shown.push(run),
            None => has_left = true,
        }
    }
    if has_left {
        // Asked again under the lock, since an import may have been tried again meanwhile.
        change_runs(&key, |followed| async move {
            let mut kept = Vec::with_capacity(followed.len());
            for run in followed {
                if run.to_props(panel).await?.is_some() {
                    kept.push(run);
                }
            }
            Ok(kept)
        })
        .await?;
    }
    Ok(shown)
}

pub(crate) async fn runs_listener<U: 'static>(user: &Value) -> LiveListener {
    LiveListener::new(
        LiveChannel::private(crate::broadcast::user_channel::<U>(user).await),
        [PROGRESS_EVENT],
    )
}

pub(crate) async fn cancel<U: PanelUser>(user: &U, id: &str) -> laravel::Result<()> {
    let key = runs_key::<U>(&owner(user), &Workplace::current()).await;
    let followed: Vec<Followed> = cache::get(&key).await?.unwrap_or_default();
    let run = followed
        .into_iter()
        .find(|run| run.id == id)
        .ok_or_else(|| laravel::abort(404))?;
    match run.state {
        State::Action { batch, .. } => queue::cancel_batch(batch).await,
        State::Import { run } => crate::import::cancel::<U>(id, run).await,
        State::Waiting { .. } | State::Export { .. } => Err(laravel::abort(404)),
        // It ended as the user cancelled it.
        State::Ended { .. } => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use laravel::prelude::*;

    use super::*;
    use crate::Icon;
    use crate::renderer::fixture::Fixture;
    use crate::testing::FixtureUser;

    fn application() -> laravel::Application {
        laravel::Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .create()
    }

    fn panel() -> crate::Panel<FixtureUser> {
        crate::Panel::new(crate::any_user::<FixtureUser>).renderer::<Fixture>()
    }

    fn run() -> FollowedRun {
        FollowedRun {
            id: "01JA".to_owned(),
            progress: None,
            is_cancelled: false,
            owner: owner(&FixtureUser::new(31, "Linh")),
            workplace: Workplace::default(),
        }
    }

    async fn started(start: impl Future<Output = laravel::Result<BatchId>>) -> laravel::Result<BatchId> {
        let state = |batch: &BatchId| Some(State::Export { batch: *batch });
        super::start::<FixtureUser, _>(&run(), queued(), start, state).await
    }

    fn queued() -> Queued {
        Queued {
            label: "Export Subscribers".to_owned(),
            records: 0,
            queue: Some("exports".to_owned()),
        }
    }

    async fn followed() -> laravel::Result<Vec<Followed>> {
        let run = run();
        let key = runs_key::<FixtureUser>(&run.owner, &run.workplace).await;
        Ok(cache::get(&key).await?.unwrap_or_default())
    }

    fn told(title: &str) -> schema::Notification {
        Notification::new(title).icon(Icon::Package).into()
    }

    fn batch() -> laravel::Result<BatchId> {
        Ok("0198c3a0-7d6e-7c41-9a55-2f1f6f2f7a10".parse()?)
    }

    #[laravel::test(app = application)]
    async fn a_run_that_ends_inside_its_dispatch_stays_ended(_app: laravel::Application) -> laravel::Result<()> {
        started(async {
            end::<FixtureUser>(run(), told("Export ready")).await;
            batch()
        })
        .await?;
        assert!(matches!(followed().await?[0].state, State::Ended { .. }));

        started(async { batch() }).await?;
        let again = followed().await?;
        assert_eq!(again.len(), 1);
        assert_eq!(
            again[0].state,
            State::Export { batch: batch()? },
            "its old notification left"
        );
        Ok(())
    }

    #[laravel::test(app = application)]
    async fn a_run_that_was_not_dispatched_leaves(_app: laravel::Application) -> laravel::Result<()> {
        assert!(started(async { Err(laravel::abort(503)) }).await.is_err());
        assert_eq!(followed().await?, []);
        Ok(())
    }

    #[laravel::test(app = application)]
    async fn a_run_waits_for_a_worker_of_its_queue_until_its_first_job_begins(
        _app: laravel::Application,
    ) -> laravel::Result<()> {
        let (panel, user) = (panel(), FixtureUser::new(31, "Linh"));
        super::start::<FixtureUser, _>(&run(), queued(), async { Ok(()) }, |()| None).await?;
        assert!(runs(&panel, &user).await?[0].is_waiting);
        let mut waiting = followed().await?.remove(0);
        assert_eq!(waiting.worker_command(), "laravel queue:work --queue=exports");
        waiting.queue = None;
        assert_eq!(waiting.worker_command(), "laravel queue:work");

        begin(&panel, &run()).await;
        let shown = runs(&panel, &user).await?.remove(0);
        assert_eq!((shown.is_waiting, shown.worker_command), (false, None));
        let began = followed().await?;
        begin(&panel, &run()).await;
        assert_eq!(followed().await?, began);
        Ok(())
    }

    #[laravel::test(app = application)]
    async fn an_ended_run_stays_for_a_minute_with_its_icons_drawing(app: laravel::Application) -> laravel::Result<()> {
        let panel = panel();
        let user = FixtureUser::new(31, "Linh");
        started(async { batch() }).await?;
        end::<FixtureUser>(run(), told("Export ready")).await;
        app.travel(59.seconds());
        for _ in 0..2 {
            let shown = runs(&panel, &user).await?;
            let notification = shown[0].notification.as_ref().expect("the end");
            assert_eq!(notification.title, "Export ready");
            assert!(!notification.icon_nodes.is_empty());
        }
        app.travel(2.seconds());
        assert_eq!(runs(&panel, &user).await?, []);
        assert_eq!(followed().await?, []);
        Ok(())
    }
}
