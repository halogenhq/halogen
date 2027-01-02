use std::collections::BTreeSet;
use std::sync::Arc;

use laravel::cache;
use laravel::console::{Console, command};
use laravel::prelude::*;
use laravel::storage::{Disk, NotFound};
use laravel::stream::TryStreamExt;
use laravel::time::{ZonedDateTime, ZonedDateTimeArithmetic};

use crate::Resource;
use crate::activity_log::store::PruneActivity;
use crate::ai::{AccessTokens, Oauth};
use crate::assistant::Conversations;
use crate::collaboration::drafts::PanelDrafts;
use crate::discussions::PruneDiscussions;
use crate::export::{DIRECTORY, panel_url};
use crate::form::{TEMPORARY_DIRECTORY, UPLOAD_LIFETIME_HOURS, delete_paths, disk, is_older_than};
use crate::import::import_of;
use crate::panel::files::PrunePart;
use crate::panel::{AnyPanel, Panels, RowsPlace};
use crate::relation_manager::RelationManager;
use crate::resource::BoxFuture;

/// What `halogen:prune` cleans: the disks of a panel's files, where `None` is the default disk, its
/// activity log, when the panel keeps its entries for a while, and its stale records: imports' rows,
/// discussions, collaborative drafts, the assistant's conversations, personal access tokens and the
/// OAuth server's codes and tokens.
#[derive(Clone)]
pub(crate) struct PanelFiles {
    /// The host that the panel answers on alone, if it has one, and its path, by which its files are told from another
    /// panel's.
    domain: Option<String>,
    path: String,
    /// Where the panel keeps its users' rows, such as their conversations with the assistant: its path, after its
    /// domain when it has one.
    place: String,
    /// The panel's files disk, where the uploads wait for a save.
    uploads: Option<String>,
    /// The disks of the exports' and imports' files: the panel's, and those that their `file_disk`
    /// names.
    files: Vec<Option<String>>,
    /// How many seconds the exports' and imports' files stay: a queued export's file, the rows that an
    /// import failed on, and the rows that a batch which never finished left behind.
    retention: i64,
    /// The activity log whose older entries go, with its panel's path and how long they stay.
    activity_log: Option<(RowsPlace, ZonedDateTimeArithmetic, Arc<dyn PruneActivity>)>,
    /// The resources with an import of their own or of a relation manager, whose record of the rows
    /// that old imports wrote goes.
    imports: Vec<Arc<dyn PruneImportedRows>>,
    /// The discussions, whose messages of the records that no longer exist go.
    discussions: Option<PruneDiscussions>,
    /// The collaborative fields' drafts, whose idle ones go, with their panel's path and how long they stay.
    collaboration_drafts: Option<(RowsPlace, ZonedDateTimeArithmetic, Arc<dyn PanelDrafts>)>,
    /// The assistant's conversations, whose idle ones go, with whether the panel's tenants keep theirs under its place,
    /// and how long they stay.
    conversations: Option<(bool, ZonedDateTimeArithmetic, Arc<dyn PruneConversations>)>,
    /// The users' personal access tokens, whose expired and revoked ones go a day later.
    access_tokens: Option<Arc<dyn PruneAccessTokens>>,
    /// The OAuth server's codes and tokens, whose expired and revoked ones go a day later.
    oauth: Option<Arc<dyn PruneAccessTokens>>,
    /// What the host and the plugins added with [`Panel::on_prune`](crate::Panel::on_prune).
    added: Vec<PrunePart>,
}

/// A panel's [`AccessTokens::prune`] or [`Oauth::prune`], for any panel's user.
trait PruneAccessTokens: Send + Sync {
    fn prune(&self) -> BoxFuture<'_, u64>;
}

/// A panel's conversations, for any panel's user.
trait PruneConversations: Send + Sync {
    fn prune<'a>(&'a self, panel: &'a str, tenants: bool, nested: &'a [String], before: &'a str) -> BoxFuture<'a, u64>;
}

impl<U: 'static> PruneConversations for Conversations<U> {
    fn prune<'a>(&'a self, panel: &'a str, tenants: bool, nested: &'a [String], before: &'a str) -> BoxFuture<'a, u64> {
        (**self).prune(panel, tenants, nested, before)
    }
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

/// A resource's [`ResourceImports::prune_imported_rows`](crate::resource::ResourceImports::prune_imported_rows)
/// and its relation managers'
/// [`ManagesRelation::prune_imported_rows`](crate::resource::engine::managers::ManagesRelation::prune_imported_rows),
/// for any panel's user.
trait PruneImportedRows: Send + Sync {
    fn prune<'a>(&'a self, imports: &'a [String]) -> BoxFuture<'a, ()>;
}

// Within the number of values that each database binds in a statement.
const PRUNED_IMPORTS: usize = 500;

impl<U: 'static> PruneImportedRows for Arc<dyn Resource<U>> {
    fn prune<'a>(&'a self, imports: &'a [String]) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            for ids in imports.chunks(PRUNED_IMPORTS) {
                if let Some(imports) = self.imports().filter(|imports| imports.importer().is_some()) {
                    imports.prune_imported_rows(ids).await?;
                }
                for manager in self.schema().relation_managers().iter().map(RelationManager::manager) {
                    if manager.importer().is_some() {
                        manager.prune_imported_rows(ids).await?;
                    }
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
            Some((panel.rows_place(), log.retention?, store))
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
            .map(|drafts| (panel.rows_place(), drafts.retention, Arc::clone(&drafts.store)));
        Self {
            domain: panel.domain.as_deref().map(str::to_ascii_lowercase),
            path: panel.path.trim_end_matches('/').to_owned(),
            place: panel.channel_path(),
            uploads: panel.files.disk.clone(),
            files,
            retention: panel.files.exports_retention,
            activity_log,
            imports,
            discussions: PruneDiscussions::of(panel),
            collaboration_drafts,
            conversations: match (&panel.ai.assistant, &panel.ai.conversations) {
                (Some(assistant), Some(store)) => Some((
                    panel.tenancy.is_enabled(),
                    assistant.retention,
                    Arc::new(Arc::clone(store)) as Arc<dyn PruneConversations>,
                )),
                _ => None,
            },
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
            added: panel.files.prune.clone(),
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

/// The cache's mark of a run that began less than an hour ago, short of the panels' next one.
const RECENT_RUN: &str = "halogen.prune";

/// Whether a prune ran since the panels' last one could, as where the application schedules its own.
pub(crate) async fn ran_recently() -> laravel::Result<bool> {
    cache::has(RECENT_RUN).await
}

/// Delete the panel's stale files and old activity: the uploads that no save took within a day, the
/// files of exports and imports older than the panel's `exports_retention`, a week unless set, with
/// the record of the rows that those imports wrote, and the activity log's entries older than its
/// `activity_log_retention`, which it keeps forever unless set, the discussions' messages of the
/// records that no longer exist, the collaborative drafts that no edit changed within the
/// panel's `collaboration_draft_retention`, 30 days unless set, the conversations with the assistant
/// whose last message is older than its `retention`, 90 days unless set, and the personal access tokens and
/// the OAuth server's codes and tokens that expired or were revoked more than a day ago, and what the panel's
/// `on_prune` deletes. The panels schedule it every hour. A file that can't be deleted, or entries that can't be, are
/// reported, the rest is deleted, and the command fails. One run goes at a time, on every server that shares the
/// application's cache store: another says that it is already running and stops.
// The lock outlasts the longest prune, so that a run which a crash stopped keeps the next one off for a few hours at most.
#[command("halogen:prune", isolated, isolated_for = 6.hours())]
pub(super) async fn prune(panels: Inject<Panels>, console: &mut Console) -> laravel::Result<u8> {
    cache::put(RECENT_RUN, true, 45.minutes()).await?;
    let panels = panels.files();
    let mut failed = false;
    for (index, files) in panels.iter().enumerate() {
        // Panels may share a disk, and each has a retention of its own. A panel that the application no longer
        // has leaves its files to the others.
        let is_own = |path: &str| writer(&panels, path).is_none_or(|writer| writer == index);
        failed |= prune_panel(files, &is_own, &nested(&panels, &files.place), console).await;
    }
    Ok(u8::from(failed))
}

/// The panel of `panels` that wrote the export's or the import's file at `path`. A panel with a domain answers there
/// before one without, as its routes do.
fn writer(panels: &[PanelFiles], path: &str) -> Option<usize> {
    let url = panel_url(path)?;
    let (_, address) = url.split_once("://")?;
    let (host, path) = address.split_at(address.find('/').unwrap_or(address.len()));
    let host = host.split(':').next().unwrap_or_default().to_ascii_lowercase();
    let at = |domain: Option<&str>| {
        panels
            .iter()
            .position(|panel| panel.domain.as_deref() == domain && panel.path == path)
    };
    at(Some(&host)).or_else(|| at(None))
}

/// The places of the panels at a path under `place`, as `/admin/desk` is under `/admin`, whose rows stay when the panel
/// at `place` prunes its own and its tenants'.
fn nested(panels: &[PanelFiles], place: &str) -> Vec<String> {
    let under = format!("{place}/");
    panels
        .iter()
        .filter(|panel| panel.place.starts_with(&under))
        .map(|panel| panel.place.clone())
        .collect()
}

/// Prunes one panel's files and old activity, and says whether a part of it failed. `nested` are the places of the
/// panels under it.
async fn prune_panel(
    files: &PanelFiles,
    is_own: &(dyn Fn(&str) -> bool + Sync),
    nested: &[String],
    console: &mut Console,
) -> bool {
    let mut pruned = Pruned::default();
    match all_files(files.uploads.as_deref(), TEMPORARY_DIRECTORY).await {
        Ok((disk, paths)) => prune_files(&disk, &paths, UPLOAD_LIFETIME_HOURS * 3600, &mut pruned).await,
        Err(error) => pruned.fail(error),
    }
    let mut transfers = Vec::new();
    for name in &files.files {
        match all_files(name.as_deref(), DIRECTORY).await {
            Ok((disk, mut paths)) => {
                paths.retain(|path| is_own(path));
                transfers.push((disk, paths));
            }
            Err(error) => pruned.fail(error),
        }
    }
    let paths = transfers.iter().flat_map(|(_, paths)| paths.iter().map(String::as_str));
    let imports = imports_before(paths, laravel::now().timestamp().as_millisecond(), files.retention);
    let mut failed = false;
    for resource in &files.imports {
        if let Err(error) = resource.prune(&imports).await {
            laravel::report(error);
            console.error("The record of old imports' rows couldn't be deleted, as the error log reports.");
            failed = true;
        }
    }
    // The imports are known by their files, so the files stay until the record of their rows is gone.
    if !failed {
        for (disk, paths) in &transfers {
            prune_files(disk, paths, files.retention, &mut pruned).await;
        }
    }
    failed |= pruned.failed > 0;
    if pruned.failed > 0 {
        console.error(format!(
            "Deleted {} stale files; {} couldn't be listed or deleted, as the error log reports.",
            pruned.deleted, pruned.failed,
        ));
    } else {
        console.success(format!("Deleted {} stale files.", pruned.deleted));
    }
    if let Some((place, retention, store)) = &files.activity_log {
        let pruned = match retained_since(laravel::now(), *retention, "the activity log's retention") {
            Ok(since) => {
                let deleted = store.prune(place.key(), &since).await;
                deleted.map(|deleted| (deleted, since))
            }
            Err(error) => Err(error),
        };
        match pruned {
            Ok((deleted, since)) => console.success(format!(
                "Deleted {deleted} activity log entries written before {since}."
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
    if let Some((place, retention, store)) = &files.collaboration_drafts {
        let pruned = match retained_since(laravel::now(), *retention, "the collaborative drafts' retention") {
            Ok(since) => {
                let deleted = store.prune(place.key(), &since).await;
                deleted.map(|deleted| (deleted, since))
            }
            Err(error) => Err(error),
        };
        match pruned {
            Ok((deleted, since)) => console.success(format!(
                "Deleted {deleted} collaborative drafts left idle since {since}."
            )),
            Err(error) => {
                laravel::report(error);
                console.error("The idle collaborative drafts couldn't be deleted, as the error log reports.");
                failed = true;
            }
        }
    }
    if let Some((tenants, retention, store)) = &files.conversations {
        let pruned = match retained_since(laravel::now(), *retention, "the conversations' retention") {
            Ok(since) => {
                let deleted = store.prune(&files.place, *tenants, nested, &since).await;
                deleted.map(|deleted| (deleted, since))
            }
            Err(error) => Err(error),
        };
        match pruned {
            Ok((deleted, since)) => console.success(format!(
                "Deleted {deleted} conversations with the assistant idle since {since}."
            )),
            Err(error) => {
                laravel::report(error);
                console.error("The idle conversations couldn't be deleted, as the error log reports.");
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
    let at = if files.place.is_empty() { "/" } else { &files.place };
    for part in &files.added {
        match (part.run)().await {
            Ok(deleted) => console.success(format!("Deleted {deleted} {} of the panel at `{at}`.", part.name)),
            Err(error) => {
                laravel::report(error);
                console.error(format!(
                    "The {} of the panel at `{at}` couldn't be deleted, as the error log reports.",
                    part.name
                ));
                failed = true;
            }
        }
    }
    failed
}

/// The IDs of the imports with a work file among `paths` that started more than `seconds` before the moment `now`, in
/// milliseconds since the epoch, each once and as its path spells it.
fn imports_before<'a>(paths: impl Iterator<Item = &'a str>, now: i64, seconds: i64) -> Vec<String> {
    let cutoff = u64::try_from(now.saturating_sub(seconds.saturating_mul(1000))).unwrap_or_default();
    let imports: BTreeSet<&str> = paths
        .filter_map(import_of)
        .filter(|(_, started)| *started < cutoff)
        .map(|(id, _)| id)
        .collect();
    imports.into_iter().map(str::to_owned).collect()
}

/// The moment `retention` before `now`, counted back on the calendar, in RFC 3339.
fn retained_since(now: ZonedDateTime, retention: ZonedDateTimeArithmetic, what: &str) -> laravel::Result<String> {
    let before = now
        .checked_sub(retention)
        .map_err(|error| laravel::Error::msg(format!("{what}: {error}")))?;
    Ok(before.timestamp().to_string())
}

/// The disk `name` and the files in its `directory`, at any depth.
async fn all_files(name: Option<&str>, directory: &str) -> laravel::Result<(Disk, Vec<String>)> {
    let disk = disk(name)?;
    let paths = disk.all_files(directory).try_collect().await?;
    Ok((disk, paths))
}

/// Deletes the files `paths` last written more than `seconds` ago. A file that went since the listing, as a finished
/// import's do, is passed over.
async fn prune_files(disk: &Disk, paths: &[String], seconds: i64, pruned: &mut Pruned) {
    let mut stale = Vec::new();
    for path in paths {
        match is_older_than(disk, path, seconds).await {
            Ok(false) => {}
            Ok(true) => stale.push(path.as_str()),
            Err(error) if error.is::<NotFound>() => {}
            Err(error) => pruned.fail(error),
        }
    }
    let left = delete_paths(disk, &stale).await;
    pruned.deleted += stale.len() - left.len();
    for (_, error) in left {
        pruned.fail(error);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ready::ready;

    fn panel(domain: Option<&str>, path: &str) -> PanelFiles {
        PanelFiles {
            domain: domain.map(str::to_owned),
            path: path.to_owned(),
            place: format!("{}{path}", domain.unwrap_or_default()),
            uploads: None,
            files: vec![None],
            retention: 3600,
            activity_log: None,
            imports: Vec::new(),
            discussions: None,
            collaboration_drafts: None,
            conversations: None,
            access_tokens: None,
            oauth: None,
            added: Vec::new(),
        }
    }

    fn file_of(url: &str, tenant: &str) -> String {
        let workplace: String = format!("{url} {tenant}")
            .bytes()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        format!("{DIRECTORY}/31/{workplace}/706f737473/01arz3ndektsv4rrffq69g5fav/000000.json")
    }

    #[test]
    fn a_panel_prunes_none_of_the_rows_of_a_panel_at_a_path_under_it() {
        let panels = [
            panel(None, "/admin"),
            panel(None, "/admin/desk"),
            panel(None, "/admin/desk/night"),
            panel(None, "/administration"),
            panel(Some("write.example.com"), "/admin/desk"),
        ];
        assert_eq!(nested(&panels, "/admin"), ["/admin/desk", "/admin/desk/night"]);
        assert_eq!(nested(&panels, "/admin/desk"), ["/admin/desk/night"]);
        assert!(nested(&panels, "write.example.com/admin/desk").is_empty());
    }

    #[test]
    fn a_file_is_its_own_panels_on_any_host_and_under_any_tenant() {
        let panels = [
            panel(None, "/admin"),
            panel(None, ""),
            panel(Some("write.example.com"), "/admin"),
        ];
        for (url, tenant, expected) in [
            ("http://localhost/admin", "", Some(0)),
            ("https://theforge.test:8001/admin", "7", Some(0)),
            ("https://theforge.test", "", Some(1)),
            ("https://write.example.com/admin", "", Some(2)),
            ("https://Write.example.com:8001/admin", "a tenant", Some(2)),
            ("https://write.example.com", "", Some(1)),
            ("http://localhost/old", "", None),
        ] {
            assert_eq!(writer(&panels, &file_of(url, tenant)), expected, "{url}");
        }
        assert_eq!(
            writer(&panels, "halogen-files/31/20/706f737473/a.csv"),
            None,
            "outside a request"
        );
        assert_eq!(writer(&panels, "halogen-files/31/stray.csv"), None);
    }

    #[test]
    fn the_imports_that_started_before_a_moment_are_found_by_their_files_in_either_case() {
        // 2016-07-30T23:54:10.259Z, in both cases.
        const STARTED: i64 = 1_469_922_850_259;
        let files = [
            "halogen-files/31/20/706f737473/01ARZ3NDEKTSV4RRFFQ69G5FAV/000000.json",
            "halogen-files/31/20/706f737473/01ARZ3NDEKTSV4RRFFQ69G5FAV/000001-failures.json",
            "halogen-files/31/20/706f737473/01arz3ndektsv4rrffq69g5faw/000000.json",
            // The jobs' rows of an export, and the file of the rows that an import failed on.
            "halogen-files/31/20/706f737473/01arz3ndektsv4rrffq69g5fax/000000.keys",
            "halogen-files/31/20/706f737473/01arz3ndektsv4rrffq69g5fay-failures.csv",
        ];
        assert_eq!(
            imports_before(files.into_iter(), STARTED + 3_600_001, 3600),
            ["01ARZ3NDEKTSV4RRFFQ69G5FAV", "01arz3ndektsv4rrffq69g5faw"],
        );
        assert!(
            imports_before(files.into_iter(), STARTED + 3_600_000, 3600).is_empty(),
            "an import is kept for an hour"
        );
        assert!(
            imports_before(files.into_iter(), 0, 3600).is_empty(),
            "before the epoch"
        );
    }

    /// The drafts of one test, by panel and when an edit last changed them.
    static DRAFTS: std::sync::Mutex<Vec<(&'static str, laravel::time::Timestamp)>> = std::sync::Mutex::new(Vec::new());

    struct Memory;

    impl crate::store::CollaborationDraftStore for Memory {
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
        let since = retained_since(
            now.to_zoned_datetime(laravel::time::tz::TimeZone::UTC),
            drafts.retention,
            "the retention",
        )
        .unwrap();
        assert_eq!(ready(drafts.store.prune("/admin", &since)).unwrap(), 1);
        assert_eq!(
            *DRAFTS.lock().unwrap(),
            [("/admin", days_ago(29)), ("/members", days_ago(90))],
            "the draft edited within the retention, and another panel's, stay"
        );
    }
}
