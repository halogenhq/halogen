use std::borrow::Cow;
use std::sync::Arc;

use laravel::config::Config;
use laravel::config::filesystems::{DiskConfig, Filesystems};
use laravel::http::middleware::LimitUploads;
use laravel::time::ExactDuration;

use super::notifications::declared_actions;
use super::{AnyPanel, Panel};
use crate::PanelUser;
use crate::form::{FormSpec, largest_upload};
use crate::import::Importer;
use crate::page::SubPage;
use crate::panel_id::PanelId;
use crate::resource::BoxFuture;
use crate::schema::Action;

const EXPORTS_RETENTION_SECONDS: i64 = 7 * 86_400;

const LARAVEL_MAX_UPLOAD: u64 = 16 << 20;

#[derive(Clone)]
pub(crate) struct Files {
    pub(crate) max_pending_upload_bytes: Option<u64>,
    pub(crate) disk: Option<String>,
    pub(crate) exports_retention: i64,
    pub(crate) allows_public_disk: bool,
    pub(crate) prune: Vec<PrunePart>,
}

#[derive(Clone)]
pub(crate) struct PrunePart {
    pub(crate) name: Cow<'static, str>,
    pub(crate) run: Arc<dyn Fn() -> BoxFuture<'static, u64> + Send + Sync>,
}

impl Default for Files {
    fn default() -> Self {
        Self {
            max_pending_upload_bytes: None,
            disk: None,
            exports_retention: EXPORTS_RETENTION_SECONDS,
            allows_public_disk: false,
            prune: Vec::new(),
        }
    }
}

impl<U> AnyPanel<U> {
    // Why a link to a file that the panel kept for a while finds none.
    pub(crate) fn expired_message(&self) -> String {
        let days = (self.files.exports_retention + 86_399) / 86_400;
        self.trans("exports.expired", &[("days", &days)])
    }
}

impl<U: PanelUser, I: PanelId> Panel<U, I> {
    /// Refuses an upload, with a `422` on the file, once the uploads that one user's saves haven't
    /// taken yet would hold more than `bytes`. Without it, the per-user throttle of 60 uploads a
    /// minute and each field's `max_size` bound them.
    pub fn max_pending_upload_bytes(mut self, bytes: u64) -> Self {
        self.checks.sets("max_pending_upload_bytes");
        self.files.max_pending_upload_bytes = Some(bytes);
        self
    }

    /// Keeps the panel's own files on the disk named `disk`, as `config/filesystems` configures it,
    /// rather than on the default disk: the uploads that wait for a save, the files of the exports and
    /// imports whose `file_disk` names no other, and those that actions make. The panel authorizes each
    /// download. An action's file then opens with the disk's temporary URL, for about half an hour, and
    /// the others through the panel alone, so the disk must be private: the panel fails to boot when it
    /// isn't configured, or when anyone may download its files, as from the `public` disk, a local disk
    /// marked `public()` or a public Laravel Cloud bucket, unless
    /// [`allow_public_files_disk`](Self::allow_public_files_disk). An S3 bucket's policy, which the
    /// panel can't read, decides whether its files are public. A panel that
    /// [keeps the files of actions](crate::ActionDefinition::downloads) also fails to boot on a local
    /// disk without a `mount`, which has no temporary URLs.
    ///
    /// `halogen:prune`, which the application schedules, deletes the stale files.
    pub fn files_disk(mut self, disk: impl Into<String>) -> Self {
        self.checks.sets("files_disk");
        self.files.disk = Some(disk.into());
        self
    }

    /// Keeps the files of queued exports and imports, the downloads that their notifications link to
    /// and the rows that an import failed on, for `retention`, as in `.exports_retention(30.days())`,
    /// rather than for a week. A month or a year counts from the moment the panel builds. A download
    /// of an older file answers that it expired, even before `halogen:prune` deletes it.
    ///
    /// # Panics
    ///
    /// When `retention` is shorter than a second, so that the panel fails to build.
    #[track_caller]
    pub fn exports_retention(mut self, retention: impl Into<ExactDuration>) -> Self {
        let retention = *retention.into();
        assert!(
            retention.as_secs() >= 1,
            "the exports' retention of {retention:?} isn't positive"
        );
        self.checks.sets("exports_retention");
        self.files.exports_retention = i64::try_from(retention.as_secs()).unwrap_or(i64::MAX);
        self
    }

    /// Adds a part to `halogen:prune`: `prune` deletes what is old and returns how many it deleted, and
    /// `name` says what they are. A part that fails is reported and leaves the others to run. A plugin
    /// prunes its own tables with it:
    ///
    /// ```ignore
    /// panel.on_prune("webhook deliveries", || async {
    ///     Delivery::query().filter(Delivery::created_at.lt(laravel::now() - 30.days())).delete().await
    /// })
    /// ```
    pub fn on_prune<F, Fut>(mut self, name: impl Into<Cow<'static, str>>, prune: F) -> Self
    where
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<u64>> + Send + 'static,
    {
        self.files.prune.push(PrunePart {
            name: name.into(),
            run: Arc::new(move || Box::pin(prune())),
        });
        self
    }

    /// Lets the panel's [`files_disk`](Self::files_disk), and an export's or import's `file_disk`,
    /// be a public disk, whose files anyone with their URL downloads: the users' uploads, exports of
    /// the records they may list and the rows their imports failed on. Only for a disk whose public
    /// URLs nobody can guess or list. Only the host sets it: the panel fails to boot when a plugin
    /// does.
    pub fn allow_public_files_disk(mut self) -> Self {
        self.checks.host_only("allow_public_files_disk");
        self.files.allows_public_disk = true;
        self
    }
}

pub(crate) fn problems<U: 'static>(panel: &AnyPanel<U>, config: Option<&Config>) -> Vec<String> {
    config.map_or_else(Vec::new, |config| disk_problems(panel, &config.filesystems))
}

fn disk_problems<U: 'static>(panel: &AnyPanel<U>, filesystems: &Filesystems) -> Vec<String> {
    let mut disks = vec![(
        "the panel's files disk".to_owned(),
        panel.files.disk.as_deref().unwrap_or(&filesystems.default),
    )];
    for resource in &panel.resources {
        if let Some(disk) = resource.exports().and_then(|exports| exports.export_file_disk()) {
            disks.push((
                format!("the `{}` resource's export file disk", resource.identity().slug()),
                disk,
            ));
        }
        if let Some(disk) = resource
            .imports()
            .and_then(|imports| imports.importer())
            .and_then(Importer::file_disk)
        {
            disks.push((
                format!("the `{}` resource's import file disk", resource.identity().slug()),
                disk,
            ));
        }
    }
    let mut problems = Vec::new();
    let files_disk = disks[0].1;
    if panel.has_ui
        && !signs_links(filesystems, files_disk, 0)
        && let Some(action) = kept_file_action(panel)
    {
        problems.push(format!(
            "the panel's files disk is `{files_disk}`, a local disk that the application doesn't serve, so no link \
             opens the file of the `{action}` action: give the disk a `mount`, or name another with `Panel::files_disk`"
        ));
    }
    for (owner, name) in disks {
        if !filesystems.disks.contains_key(name) {
            problems.push(format!(
                "{owner} is `{name}`, which the `filesystems` configuration doesn't have: add the disk, or name \
                 another"
            ));
        } else if !panel.files.allows_public_disk && is_public_disk(filesystems, name, 0) {
            problems.push(format!(
                "{owner} is `{name}`, a public disk, from which anyone with a file's URL would download the users' \
                 uploads, exports, failed import rows and actions' files: name a private disk, such as `local`, or allow it with \
                 `Panel::allow_public_files_disk`"
            ));
        }
    }
    for name in panel.http.content_security_policy.disks() {
        if !filesystems.disks.contains_key(name) {
            problems.push(format!(
                "the panel's `content_security_policy_disk` is `{name}`, which the `filesystems` configuration \
                 doesn't have: add the disk, or name another"
            ));
        }
    }
    problems
}

// A mebibyte more than the largest `max_size`, for the rest of the request, where that is over Laravel's own limit.
pub(crate) fn upload_limit<U: 'static>(panel: &AnyPanel<U>) -> Option<LimitUploads> {
    let of_pages = panel.pages.iter().flat_map(|page| {
        let modals = page.modal_forms().into_iter().map(|(_, form)| form);
        page.form().into_iter().chain(modals)
    });
    let of_resources = panel.resources.iter().flat_map(|resource| {
        let pages = resource.navigation().sub_navigation().iter();
        let pages = pages.filter_map(|page| match page.kind() {
            SubPage::Page(page) => Some(page.form()),
            _ => None,
        });
        let managers = resource.schema().relation_managers().iter();
        let managers = managers.filter_map(|registered| registered.manager().form());
        let modals = resource.actions().modal_forms().into_iter().map(|(_, form)| form);
        pages.chain(managers).chain(modals)
    });
    let fields = panel
        .resources
        .iter()
        .flat_map(|resource| resource.schema().form_fields())
        .chain(of_pages.chain(of_resources).flat_map(FormSpec::fields));
    let limit = (u64::from(largest_upload(fields)?) << 10) + (1 << 20);
    (limit > LARAVEL_MAX_UPLOAD).then(|| LimitUploads::bytes(usize::try_from(limit).unwrap_or(usize::MAX)))
}

// The name of an action whose file the panel keeps.
fn kept_file_action<U: 'static>(panel: &AnyPanel<U>) -> Option<String> {
    fn kept(actions: Vec<Action>, in_manager: bool) -> Option<String> {
        actions.into_iter().find_map(|action| {
            let is_kept = action.downloads && (action.queued || action.openable || in_manager);
            if is_kept {
                return Some(action.name);
            }
            kept(action.extra_footer_actions, in_manager)
        })
    }

    let of_pages = panel.pages.iter().find_map(|page| kept(page.declared_actions(), false));
    of_pages.or_else(|| {
        panel.resources.iter().find_map(|resource| {
            kept(declared_actions(&**resource), false).or_else(|| {
                let managers = resource.schema().relation_managers();
                managers
                    .iter()
                    .find_map(|registered| kept(registered.manager().declared_actions(), true))
            })
        })
    })
}

// A local disk without a mount has no temporary URLs. A read-through disk writes to its primary.
fn signs_links(filesystems: &Filesystems, name: &str, depth: usize) -> bool {
    match filesystems.disks.get(name) {
        Some(DiskConfig::Local(disk)) => disk.mount.is_some(),
        Some(DiskConfig::ReadThrough(disk)) => {
            depth > filesystems.disks.len() || signs_links(filesystems, &disk.primary, depth + 1)
        }
        _ => true,
    }
}

// An S3 bucket's policy, which the panel can't read, decides for its files.
fn is_public_disk(filesystems: &Filesystems, name: &str, depth: usize) -> bool {
    // A read-through disk that reads through itself, however far, would never end.
    if depth > filesystems.disks.len() {
        return false;
    }
    match filesystems.disks.get(name) {
        Some(DiskConfig::Local(disk)) => disk.public,
        Some(DiskConfig::LaravelCloud(disk)) => disk.public_url.is_some(),
        Some(DiskConfig::ReadThrough(disk)) => {
            is_public_disk(filesystems, &disk.primary, depth + 1)
                || is_public_disk(filesystems, &disk.fallback, depth + 1)
        }
        Some(DiskConfig::S3(_)) | None => false,
    }
}

#[cfg(test)]
mod tests {
    use laravel::auth::Access;
    use serde::{Deserialize, Serialize};

    use super::*;
    use crate::action::{ActionName, Input, InputField, PageAction, PageActions};
    use crate::dashboard::Dashboard;
    use crate::form::{FileUpload, Form};
    use crate::i18n::Label;
    use crate::page::{Page, PanelPage};
    use crate::panel::tests::User;
    use crate::widgets::Widgets;
    use crate::{ActionDefinition, ActionResult, Panel};

    #[test]
    fn a_public_files_disk_fails_the_boot_without_its_opt_in() {
        use laravel::config::filesystems::{LocalDisk, ReadThroughDisk};

        let mut filesystems = Filesystems::default();
        let panel = || Panel::new(crate::any_user::<User>);
        assert!(disk_problems(&panel(), &filesystems).is_empty(), "`local` is private");

        let problems = disk_problems(&panel().files_disk("public"), &filesystems);
        assert_eq!(problems.len(), 1);
        assert!(
            problems[0].starts_with("the panel's files disk is `public`, a public disk"),
            "{problems:?}"
        );
        assert!(disk_problems(&panel().files_disk("public").allow_public_files_disk(), &filesystems).is_empty());

        filesystems.default = "public".into();
        assert_eq!(
            disk_problems(&panel(), &filesystems).len(),
            1,
            "the default disk is public"
        );

        filesystems.add_disk("mirror", ReadThroughDisk::new("documents", "public"));
        filesystems.add_disk("documents", LocalDisk::new("storage/app/documents"));
        let problems = disk_problems(&panel().files_disk("mirror"), &filesystems);
        assert_eq!(problems.len(), 1, "a read-through disk over a public one is public");

        let problems = disk_problems(&panel().files_disk("archive"), &filesystems);
        assert!(
            problems[0].contains("which the `filesystems` configuration doesn't have"),
            "{problems:?}"
        );

        let problems = disk_problems(
            &panel()
                .content_security_policy_disk("public")
                .content_security_policy_disk("archive"),
            &filesystems,
        );
        assert_eq!(problems.len(), 2, "the default disk and the unknown one: {problems:?}");
        assert!(
            problems[1].starts_with("the panel's `content_security_policy_disk` is `archive`"),
            "{problems:?}"
        );

        filesystems.add_disk("loop", ReadThroughDisk::new("loop", "loop"));
        assert!(disk_problems(&panel().files_disk("loop"), &filesystems).is_empty());
    }

    struct Statements;

    impl PanelPage for Statements {
        type User = User;
        const SLUG: &'static str = "statements";

        fn title() -> Label {
            "Statements".into()
        }
    }

    impl Dashboard for Statements {
        type Filters = ();

        fn widgets(widgets: Widgets<User>) -> Widgets<User> {
            widgets
        }

        fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
            actions.add::<Statement<true>>()
        }
    }

    struct Receipts;

    impl PanelPage for Receipts {
        type User = User;
        const SLUG: &'static str = "receipts";

        fn title() -> Label {
            "Receipts".into()
        }
    }

    impl Dashboard for Receipts {
        type Filters = ();

        fn widgets(widgets: Widgets<User>) -> Widgets<User> {
            widgets
        }

        fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
            actions.add::<Statement<false>>()
        }
    }

    struct Statement<const OPENS: bool>;

    impl<const OPENS: bool> ActionName for Statement<OPENS> {
        const NAME: &'static str = "statement";
    }

    impl<P: PanelPage<User = User>, const OPENS: bool> PageAction<P> for Statement<OPENS> {
        type Input = ();

        fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
            if OPENS {
                definition.openable()
            } else {
                definition.downloads()
            }
        }

        async fn authorize(_user: &User) -> laravel::Result<Access> {
            Ok(Access::allow())
        }

        async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
            Ok(ActionResult::none())
        }
    }

    #[test]
    fn a_kept_file_of_an_action_fails_the_boot_on_a_local_disk_without_a_mount() {
        use laravel::config::filesystems::{LocalDisk, ReadThroughDisk};

        let mut filesystems = Filesystems::default();
        filesystems.add_disk("documents", LocalDisk::new("storage/app/documents"));
        filesystems.add_disk("moving", ReadThroughDisk::new("documents", "local"));
        let panel = || Panel::new(crate::any_user::<User>);

        let kept = || panel().dashboard::<Statements>();
        assert!(disk_problems(&kept(), &filesystems).is_empty(), "`local` has a mount");
        for disk in ["documents", "moving"] {
            let problems = disk_problems(&kept().files_disk(disk), &filesystems);
            assert_eq!(problems.len(), 1, "{problems:?}");
            assert!(
                problems[0].contains("no link opens the file of the `statement` action"),
                "{problems:?}"
            );
        }
        let sent = panel().dashboard::<Receipts>().files_disk("documents");
        assert!(disk_problems(&sent, &filesystems).is_empty(), "the panel keeps no file");
    }

    #[derive(Serialize, Deserialize)]
    struct Scan {
        file: String,
    }

    impl Scan {
        const FILE: InputField<Self, String> = InputField::new("file");
    }

    impl Input for Scan {}

    struct Scans<const PAGE: u32, const ACTION: u32>;

    impl<const PAGE: u32, const ACTION: u32> PanelPage for Scans<PAGE, ACTION> {
        type User = User;
        const SLUG: &'static str = "scans";

        fn title() -> Label {
            "Scans".into()
        }
    }

    impl<const PAGE: u32, const ACTION: u32> Page for Scans<PAGE, ACTION> {
        type Data = Scan;

        async fn authorize(_user: &User) -> laravel::Result<Access> {
            Ok(Access::allow())
        }

        fn components(form: Form<Scan>) -> Form<Scan> {
            form.components((FileUpload::new(Scan::FILE).max_size(PAGE),))
        }

        fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
            actions.add::<AddScan<ACTION>>()
        }
    }

    struct AddScan<const KILOBYTES: u32>;

    impl<const KILOBYTES: u32> ActionName for AddScan<KILOBYTES> {
        const NAME: &'static str = "add-scan";
    }

    impl<P: PanelPage<User = User>, const KILOBYTES: u32> PageAction<P> for AddScan<KILOBYTES> {
        type Input = Scan;

        fn definition(definition: ActionDefinition<(), Scan>) -> ActionDefinition<(), Scan> {
            definition.schema((FileUpload::new(Scan::FILE).max_size(KILOBYTES),))
        }

        async fn authorize(_user: &User) -> laravel::Result<Access> {
            Ok(Access::allow())
        }

        async fn handle(_user: &User, _input: Scan) -> laravel::Result<ActionResult> {
            Ok(ActionResult::none())
        }
    }

    #[test]
    fn the_largest_max_size_over_laravels_upload_limit_raises_it() {
        let panel = || Panel::new(crate::any_user::<User>);
        assert_eq!(upload_limit(&panel()), None);
        assert_eq!(upload_limit(&panel().page::<Scans<15_360, 512>>()), None);
        assert_eq!(
            upload_limit(&panel().page::<Scans<20_480, 512>>()),
            Some(LimitUploads::megabytes(21))
        );
        assert_eq!(
            upload_limit(&panel().page::<Scans<20_480, 40_960>>()),
            Some(LimitUploads::megabytes(41))
        );
    }

    #[test]
    fn the_exports_retention_is_a_fixed_and_positive_length() {
        use std::panic::{AssertUnwindSafe, catch_unwind};

        use laravel::time::ToSpan;

        let panel = || Panel::new(crate::any_user::<User>);
        assert_eq!(panel().files.exports_retention, 7 * 86_400, "a week unless set");
        assert_eq!(panel().exports_retention(36.hours()).files.exports_retention, 36 * 3600);
        assert_eq!(panel().exports_retention(2.days()).files.exports_retention, 2 * 86_400);
        assert!(
            panel().exports_retention(1.month()).files.exports_retention >= 28 * 86_400,
            "a month counts from now"
        );
        for retention in [0.days(), (-1).days()] {
            let built = catch_unwind(AssertUnwindSafe(|| panel().exports_retention(retention)));
            assert!(built.is_err(), "{retention}");
        }
    }
}
