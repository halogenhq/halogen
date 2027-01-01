use halogen::action::{Actions, BulkActions, DeleteAction, ResourceAction};
use halogen::table::{SortDirection, Table, TextColumn};
use halogen::widgets::Widgets;
use halogen::{Action, ActionDefinition, ActionResult, Badge, Color, Icon, Notification, Status};
use laravel::auth::Access;
use laravel::http::Download;
use laravel::lang;
use laravel::rate_limit::Limit;
use laravel::time::ToSpan;
use std::marker::PhantomData;
use std::time::Duration;

use crate::destinations;
use crate::runs;
use crate::widgets::{DestinationCards, LastRun};
use crate::{Archive, Archives, BackupPolicy, BackupUser};

pub(crate) const TIMEOUT: Duration = Duration::from_secs(6 * 60 * 60);

tokio::task_local! {
    // An action's definition takes no setting, so the plugin sets its own around the resource that it builds.
    pub(crate) static LIMIT: Duration;
}

#[halogen::resource(
    store = Archives,
    slug = "backups",
    policy = BackupPolicy,
    configuration = halogen::Placement,
    model_label = "archive",
    plural_model_label = "archives",
    navigation_label = "Backups",
    record_title_attribute = Archive::name,
    navigation_icon = Icon::DatabaseBackup,
    without_create_page,
    without_edit_page,
    without_view_page
)]
impl<U: BackupUser> halogen::StoreHooks for BackupResource<U> {
    fn table(table: Table<Archive>) -> Table<Archive> {
        table
            .columns((
                TextColumn::new(Archive::name).label("Archive").searchable().sortable(),
                TextColumn::new(Archive::disk)
                    .label("Disk")
                    .badge()
                    .searchable()
                    .sortable(),
                TextColumn::new(Archive::size)
                    .label("Size")
                    .divide_by(1_000_000)
                    .numeric(2)
                    .suffix(" MB")
                    .sortable(),
                TextColumn::new(Archive::made_at)
                    .label("Made")
                    .since()
                    .date_time_tooltip()
                    .sortable(),
            ))
            .default_sort(Archive::made_at, SortDirection::Desc)
            .poll(10.seconds())
            .empty_state_heading("No archives")
            .empty_state_description("Back up now to make the first one.")
            .empty_state_icon(Icon::DatabaseBackup)
            .paginated([25, 50, 100])
    }

    fn header_widgets(widgets: Widgets<U>) -> Widgets<U> {
        widgets
            .add_with::<LastRun<U>>(|widget| widget.poll(10.seconds()))
            .add_with::<DestinationCards<U>>(|widget| widget.poll(10.seconds()))
    }

    fn index_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_resource_action::<BackUpNow>()
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<DownloadArchive<U>>().add::<DeleteAction>()
    }

    // Each deletion reads the disks, and a selection could take all but one archive at a press.
    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions
    }

    async fn navigation_badge(_user: &U) -> laravel::Result<Option<Badge>> {
        let count = destinations::unhealthy().await?;
        Ok((count > 0).then(|| Badge::new(count).color(Color::Danger)))
    }
}

/// Makes a whole backup on the `backups` queue, as `backup:run --isolated` makes it, one at a time and for as
/// long as [`Backup::timeout`](crate::Backup::timeout) says, six hours by default. The page follows it, and its
/// notification says how it went.
#[derive(Action)]
pub struct BackUpNow;

impl<U: BackupUser> ResourceAction<BackupResource<U>> for BackUpNow {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Back up now")
            .icon(Icon::DatabaseBackup)
            .rate_limit(Limit::per_hour(5))
            .requires_confirmation()
            .modal_description("The databases and the files are backed up in the background. You may leave this page.")
            .queue("backups")
            .timeout(LIMIT.try_with(Clone::clone).unwrap_or(TIMEOUT))
            .without_overlapping()
    }

    async fn authorize(user: &U) -> laravel::Result<Access> {
        Ok(BackupPolicy::manage(user))
    }

    async fn handle(_user: &U, _input: ()) -> laravel::Result<ActionResult> {
        Ok(match runs::make().await {
            Ok(true) => ActionResult::success(lang::get!("The backup finished.")),
            Ok(false) => ActionResult::notify(
                Notification::new(lang::get!("No backup was made: another one was running.")).status(Status::Warning),
            ),
            Err(error) => {
                laravel::report(error);
                ActionResult::danger(
                    Notification::new(lang::get!("The backup failed.")).body(lang::get!("The log has the error.")),
                )
            }
        })
    }
}

/// Streams an archive from its disk, once the user has confirmed their password.
#[derive(Action)]
pub struct DownloadArchive<U>(PhantomData<fn() -> U>);

impl<U: BackupUser> Action for DownloadArchive<U> {
    type Model = Archive;
    type User = U;
    type Input = ();

    fn definition(definition: ActionDefinition<Archive, ()>) -> ActionDefinition<Archive, ()> {
        definition
            .label("Download")
            .icon(Icon::Download)
            .downloads()
            .requires_password_confirmation()
    }

    async fn authorize(user: &U, _archive: &Archive) -> laravel::Result<Access> {
        Ok(BackupPolicy::download(user))
    }

    async fn handle(archive: &mut Archive, _user: &U, _input: ()) -> laravel::Result<ActionResult> {
        let file = archive.stream().await?;
        Ok(ActionResult::download(Download::try_stream(&archive.name, file.stream)))
    }
}
