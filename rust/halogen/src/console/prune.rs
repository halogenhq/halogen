use std::sync::Arc;

use laravel::console::{Console, command};
use laravel::prelude::*;
use laravel::stream::TryStreamExt;
use laravel::time::{Span, ZonedDateTime};

use crate::Resource;
use crate::activity_log::store::PruneActivity;
use crate::ai::{AccessTokens, Oauth};
use crate::collaboration::drafts::PanelDrafts;
use crate::discussions::PruneDiscussions;
use crate::export::DIRECTORY;
use crate::form::{TEMPORARY_DIRECTORY, UPLOAD_LIFETIME_HOURS, disk, is_older_than};
use crate::panel::AnyPanel;
use crate::panel::Panels;
use crate::relation_manager::RelationManager;
use crate::resource::BoxFuture;

/// What `halogen:prune` cleans: the disks of a panel's files, where `None` is the default disk, its
/// activity log, when the panel keeps its entries for a while, and its stale records: imports' rows,
/// discussions, collaborative drafts, personal access tokens and the OAuth server's codes and tokens.
#[derive(Clone)]
pub(crate) struct PanelFiles {
    /// The panel's files disk, where the uploads wait for a save.
    uploads: Option<String>,
    /// The disks of the exports' and imports' files: the panel's, and those that their `file_disk`
    /// names.
    files: Vec<Option<String>>,
    /// How many seconds the exports' and imports' files stay: a queued export's file, the rows that an
    /// import failed on, and the rows that a batch which never finished left behind.
    retention: i64,
    /// The activity log whose older entries go, with its panel's path and how long they stay.
    activity_log: Option<(String, Span, Arc<dyn PruneActivity>)>,
    /// The resources with an import of their own or of a relation manager, whose record of the rows
    /// that old imports wrote goes.
    imports: Vec<Arc<dyn PruneImportedRows>>,
    /// The discussions, whose messages of the records that no longer exist go.
    discussions: Option<PruneDiscussions>,
    /// The collaborative fields' drafts, whose idle ones go, with their panel's path and how long they stay.
    collaboration_drafts: Option<(String, Span, Arc<dyn PanelDrafts>)>,
    /// The users' personal access tokens, whose expired and revoked ones go a day later.
    access_tokens: Option<Arc<dyn PruneAccessTokens>>,
    /// The OAuth server's codes and tokens, whose expired and revoked ones go a day later.
    oauth: Option<Arc<dyn PruneAccessTokens>>,
}

/// A panel's [`AccessTokens::prune`] or [`Oauth::prune`], for any panel's user.
trait PruneAccessTokens: Send + Sync {
    fn prune(&self) -> BoxFuture<'_, u64>;
}

impl<U: 'static> PruneAccessTokens for AccessTokens<U> {
    fn prune(&self) -> BoxFuture<'_, u64> {
        Box::pin(AccessTokens::prune(self))
    }
}

impl<U: 'static> PruneAccessTokens for Oauth<U> {
    fn prune(&self) -> BoxFuture<'_, u64> {
        Box::pin(Oauth::prune(self))
    }
}

/// A resource's [`ResourceImports::prune_imported_rows`](crate::ResourceImports::prune_imported_rows)
/// and its relation managers'
/// [`ManagesRelation::prune_imported_rows`](crate::relation_manager::ManagesRelation::prune_imported_rows),
/// for any panel's user.
trait PruneImportedRows: Send + Sync {
    fn prune<'a>(&'a self, before: &'a str) -> BoxFuture<'a, ()>;
}

impl<U: 'static> PruneImportedRows for Arc<dyn Resource<U>> {
    fn prune<'a>(&'a self, before: &'a str) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            if let Some(imports) = self.imports().filter(|imports| imports.importer().is_some()) {
                imports.prune_imported_rows(before).await?;
            }
            for manager in self.schema().relation_managers().iter().map(RelationManager::manager) {
                if manager.importer().is_some() {
                    manager.prune_imported_rows(before).await?;
                }
            }
            Ok(())
        })
    }
}

/// Whether `resource` or one of its relation managers has an import.
fn has_import<U: 'static>(resource: &dyn Resource<U>) -> bool {
    resource.imports().and_then(|imports| imports.importer()).is_some()
        || resource
            .schema()
            .relation_managers()
            .iter()
            .any(|manager| manager.manager().importer().is_some())
}

impl PanelFiles {
    pub(crate) fn of<U: 'static>(panel: &AnyPanel<U>) -> Self {
        let mut files = vec![panel.files.disk.clone()];
        for resource in &panel.resources {
            let mut named = vec![
                resource.exports().and_then(|exports| exports.export_file_disk()),
                resource
                    .imports()
                    .and_then(|imports| imports.importer())
                    .and_then(|importer| importer.file_disk()),
            ];
            for manager in resource
                .schema()
                .relation_managers()
                .iter()
                .map(RelationManager::manager)
            {
                named.push(manager.export_file_disk());
                named.push(manager.importer().and_then(|importer| importer.file_disk()));
            }
            for disk in named.into_iter().flatten().map(|disk| Some(disk.to_owned())) {
                if !files.contains(&disk) {
                    files.push(disk);
                }
            }
        }
        let activity_log = panel.features.activity_log.as_ref().and_then(|log| {
            let store: Arc<dyn PruneActivity> = log.store.clone();
            Some((panel.path.to_string(), log.retention?, store))
        });
        let imports = panel
            .resources
            .iter()
            .filter(|resource| has_import(&***resource))
            .map(|resource| Arc::new(Arc::clone(resource)) as Arc<dyn PruneImportedRows>)
            .collect();
        let collaboration_drafts = panel
            .features
            .collaboration_drafts
            .as_ref()
            .map(|drafts| (panel.path.to_string(), drafts.retention, Arc::clone(&drafts.store)));
        Self {
            uploads: panel.files.disk.clone(),
            files,
            retention: panel.files.exports_retention,
            activity_log,
            imports,
            discussions: PruneDiscussions::of(panel),
            collaboration_drafts,
            access_tokens: panel
                .ai
                .access_tokens
                .clone()
                .map(|tokens| Arc::new(tokens) as Arc<dyn PruneAccessTokens>),
            oauth: panel
                .ai
                .oauth
                .clone()
                .map(|oauth| Arc::new(oauth) as Arc<dyn PruneAccessTokens>),
        }
    }
}

/// What a prune deleted, and how many files it couldn't list or delete.
#[derive(Debug, Default)]
struct Pruned {
    deleted: usize,
    failed: usize,
}

impl Pruned {
    fn fail(&mut self, error: laravel::Error) {
        laravel::report(error);
        self.failed += 1;
    }
}

/// Delete the panel's stale files and old activity: the uploads that no save took within a day, the
/// files of exports and imports older than the panel's `exports_retention`, a week unless set, with
/// the record of the rows that those imports wrote, and the activity log's entries older than its
/// `activity_log_retention`, which it keeps forever unless set, the discussions' messages of the
/// records that no longer exist, the collaborative drafts that no edit changed within the
/// panel's `collaboration_draft_retention`, 30 days unless set, and the personal access tokens and
/// the OAuth server's codes and tokens that expired or were revoked more than a day ago. Schedule it, as in
/// `schedule.command("halogen:prune").hourly()`. A file that can't be deleted,
/// or entries that can't be, are reported, the rest is deleted, and the command fails.
#[command("halogen:prune")]
pub(super) async fn prune(panels: Inject<Panels>, console: &mut Console) -> laravel::Result<u8> {
    let mut failed = false;
    for files in panels.files() {
        failed |= prune_panel(&files, console).await;
    }
    Ok(u8::from(failed))
}

/// Prunes one panel's files and old activity, and says whether a part of it failed.
async fn prune_panel(files: &PanelFiles, console: &mut Console) -> bool {
    let mut pruned = Pruned::default();
    let upload_lifetime = UPLOAD_LIFETIME_HOURS * 3600;
    prune_directory(
        files.uploads.as_deref(),
        TEMPORARY_DIRECTORY,
        upload_lifetime,
        &mut pruned,
    )
    .await;
    for disk in &files.files {
        prune_directory(disk.as_deref(), DIRECTORY, files.retention, &mut pruned).await;
    }
    let mut failed = pruned.failed > 0;
    if pruned.failed > 0 {
        console.error(format!(
            "Deleted {} stale files; {} couldn't be listed or deleted, as the error log reports.",
            pruned.deleted, pruned.failed,
        ));
    } else {
        console.success(format!("Deleted {} stale files.", pruned.deleted));
    }
    let before = imports_before(laravel::now().timestamp().as_millisecond(), files.retention);
    for resource in &files.imports {
        if let Err(error) = resource.prune(&before).await {
            laravel::report(error);
            console.error("The record of old imports' rows couldn't be deleted, as the error log reports.");
            failed = true;
        }
    }
    if let Some((panel, retention, store)) = &files.activity_log {
        match prune_activity(&**store, panel, *retention).await {
            Ok(deleted) => console.success(format!(
                "Deleted {deleted} activity log entries older than {retention:#}."
            )),
            Err(error) => {
                laravel::report(error);
                console.error("The activity log's old entries couldn't be deleted, as the error log reports.");
                failed = true;
            }
        }
    }
    if let Some(discussions) = &files.discussions {
        match discussions.prune().await {
            Ok(deleted) => console.success(format!(
                "Deleted {deleted} discussion messages of records that no longer exist."
            )),
            Err(error) => {
                laravel::report(error);
                console.error("The discussions of deleted records couldn't be deleted, as the error log reports.");
                failed = true;
            }
        }
    }
    if let Some((panel, retention, store)) = &files.collaboration_drafts {
        let pruned = match retained_since(laravel::now(), *retention, "the collaborative drafts' retention") {
            Ok(since) => store.prune(panel, &since).await,
            Err(error) => Err(error),
        };
        match pruned {
            Ok(deleted) => console.success(format!(
                "Deleted {deleted} collaborative drafts left idle for more than {retention:#}."
            )),
            Err(error) => {
                laravel::report(error);
                console.error("The idle collaborative drafts couldn't be deleted, as the error log reports.");
                failed = true;
            }
        }
    }
    if let Some(tokens) = &files.access_tokens {
        match tokens.prune().await {
            Ok(deleted) => console.success(format!(
                "Deleted {deleted} personal access tokens expired or revoked more than a day ago."
            )),
            Err(error) => {
                laravel::report(error);
                console.error("The expired and revoked access tokens couldn't be deleted, as the error log reports.");
                failed = true;
            }
        }
    }
    if let Some(oauth) = &files.oauth {
        match oauth.prune().await {
            Ok(deleted) => console.success(format!(
                "Deleted {deleted} OAuth codes and tokens expired or revoked more than a day ago."
            )),
            Err(error) => {
                laravel::report(error);
                console.error("The expired and revoked OAuth tokens couldn't be deleted, as the error log reports.");
                failed = true;
            }
        }
    }
    failed
}

/// The smallest id of an import that started `seconds` before the moment `now`, in milliseconds
/// since the epoch, or later: an import's id is a ULID, whose text sorts by the time that it starts
/// with.
fn imports_before(now: i64, seconds: i64) -> String {
    let millis = now.saturating_sub(seconds.saturating_mul(1000));
    ulid_text(u64::try_from(millis).unwrap_or_default(), 0)
}

/// The text of the ULID made of `millis` and `random`, in the case that `laravel::str::ulid()` writes an
/// import's id in, which laravel-rust chooses: ids only sort by time against text of the same case.
fn ulid_text(millis: u64, random: u128) -> String {
    let text = ulid::Ulid::from_parts(millis, random).to_string();
    text.parse::<laravel::str::Ulid>().map_or(text, |id| id.to_string())
}

/// Deletes the entries of the activity log of `panel` written more than `retention` ago, counted back
/// on the calendar from now, and returns how many it deleted.
async fn prune_activity(store: &dyn PruneActivity, panel: &str, retention: Span) -> laravel::Result<u64> {
    store
        .prune(
            panel,
            &retained_since(laravel::now(), retention, "the activity log's retention")?,
        )
        .await
}

/// The moment `retention` before `now`, counted back on the calendar, in RFC 3339.
fn retained_since(now: ZonedDateTime, retention: Span, what: &str) -> laravel::Result<String> {
    let before = now
        .checked_sub(retention)
        .map_err(|error| laravel::Error::msg(format!("{what} `{retention}`: {error}")))?;
    Ok(before.timestamp().to_string())
}

/// Deletes the files in `directory` of the disk `name`, at any depth, last written more than
/// `seconds` ago.
async fn prune_directory(name: Option<&str>, directory: &str, seconds: i64, pruned: &mut Pruned) {
    let listed = match disk(name) {
        Ok(disk) => disk
            .all_files(directory)
            .try_collect::<Vec<String>>()
            .await
            .map(|paths| (disk, paths)),
        Err(error) => Err(error),
    };
    let (disk, paths) = match listed {
        Ok(listed) => listed,
        Err(error) => return pruned.fail(error),
    };
    for path in paths {
        match is_older_than(&disk, &path, seconds).await {
            Ok(false) => {}
            Ok(true) => match disk.delete(&path).await {
                Ok(()) => pruned.deleted += 1,
                Err(error) => pruned.fail(error),
            },
            Err(error) => pruned.fail(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_imports_before_a_moment_are_those_whose_ids_sort_below_it() {
        let started = ulid_text(1_800_000_000_000, u128::MAX);
        assert!(
            imports_before(1_800_000_000_000, 3600) < started,
            "an import is kept for an hour"
        );
        assert!(
            imports_before(1_800_003_600_001, 3600) > started,
            "and goes an hour later"
        );
        assert_eq!(
            imports_before(0, 3600),
            "00000000000000000000000000",
            "before the epoch"
        );
    }

    #[test]
    fn an_import_id_that_laravel_rust_writes_sorts_against_the_bound_by_its_time() {
        let id = laravel::str::ulid();
        let millis = i64::try_from(id.timestamp_ms()).unwrap();
        assert!(imports_before(millis, 0) <= id.to_string());
        assert!(imports_before(millis + 1, 0) > id.to_string());
    }

    /// The drafts of one test, by panel and when an edit last changed them.
    static DRAFTS: std::sync::Mutex<Vec<(&'static str, laravel::time::Timestamp)>> = std::sync::Mutex::new(Vec::new());

    struct Memory;

    impl crate::collaboration::CollaborationDraftStore for Memory {
        async fn find(_: &crate::collaboration::Document<'_>) -> laravel::Result<Option<crate::collaboration::Draft>> {
            Ok(None)
        }

        async fn create(_: &crate::collaboration::Document<'_>, _: Vec<u8>) -> laravel::Result<bool> {
            Ok(false)
        }

        async fn replace(_: &crate::collaboration::Document<'_>, _: i64, _: Vec<u8>) -> laravel::Result<bool> {
            Ok(false)
        }

        async fn prune(panel: &str, before: &str) -> laravel::Result<u64> {
            let before: laravel::time::Timestamp = before
                .parse()
                .map_err(|error| laravel::Error::msg(format!("{error}")))?;
            let mut drafts = DRAFTS.lock().unwrap();
            let count = drafts.len();
            drafts.retain(|(draft_panel, updated_at)| *draft_panel != panel || *updated_at >= before);
            Ok((count - drafts.len()) as u64)
        }
    }

    /// The output of a future that is ready at once, as the in-memory store's are.
    fn block_on<T>(future: impl std::future::Future<Output = T>) -> T {
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        match std::pin::pin!(future).poll(&mut context) {
            std::task::Poll::Ready(output) => output,
            std::task::Poll::Pending => panic!("the future isn't ready"),
        }
    }

    #[test]
    fn a_draft_idle_past_the_retention_is_pruned() {
        use laravel::time::ToSpan;

        let now = laravel::time::Timestamp::now();
        let days_ago = |days: i64| now.checked_sub((days * 24).hours()).unwrap();
        *DRAFTS.lock().unwrap() = vec![
            ("/admin", days_ago(31)),
            ("/admin", days_ago(29)),
            ("/members", days_ago(90)),
        ];
        let drafts = crate::collaboration::drafts::Drafts::of::<Memory>();
        assert_eq!(drafts.retention.get_days(), 30, "a month unless the panel sets one");
        let since = retained_since(
            now.to_zoned_datetime(laravel::time::tz::TimeZone::UTC),
            drafts.retention,
            "the retention",
        )
        .unwrap();
        assert_eq!(block_on(drafts.store.prune("/admin", &since)).unwrap(), 1);
        assert_eq!(
            *DRAFTS.lock().unwrap(),
            [("/admin", days_ago(29)), ("/members", days_ago(90))],
            "the draft edited within the retention, and another panel's, stay"
        );
    }
}
