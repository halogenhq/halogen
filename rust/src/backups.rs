use halogen::action::{Actions, BulkActions, DeleteAction, ResourceAction};
use halogen::form::Form;
use halogen::i18n::Catalog;
use halogen::table::{SortDirection, Table, TextColumn};
use halogen::widgets::Widgets;
use halogen::{Action, ActionDefinition, ActionResult, Badge, Color, Icon, Notification, Status};
use laravel::auth::Access;
use laravel::http::Download;
use laravel::rate_limit::Limit;
use laravel::time::ToSpan;

use crate::destinations;
use crate::runs::{MakeBackup, Run, RunState};
use crate::widgets::{DestinationCards, LastRun};
use crate::{Archive, Archives, BackupPolicy, BackupText, BackupUser, Placement};

#[halogen::resource(
    store = Archives,
    slug = "backups",
    policy = BackupPolicy,
    configuration = Placement,
    model_label = BackupText::Archive,
    plural_model_label = BackupText::Archives,
    navigation_label = BackupText::Backups,
    record_title_attribute = Archive::name,
    navigation_icon = Icon::DatabaseBackup,
    without_create_page,
    without_edit_page,
    without_view_page
)]
impl<U: BackupUser> halogen::StoreHooks for BackupResource<U> {
    fn form(form: Form<Archive>) -> Form<Archive> {
        form
    }

    fn table(table: Table<Archive>) -> Table<Archive> {
        table
            .columns((
                TextColumn::new(Archive::name)
                    .label(BackupText::ArchiveColumn)
                    .searchable()
                    .sortable(),
                TextColumn::new(Archive::disk)
                    .label(BackupText::DiskColumn)
                    .badge()
                    .searchable()
                    .sortable(),
                TextColumn::new(Archive::size)
                    .label(BackupText::SizeColumn)
                    .divide_by(1024 * 1024)
                    .numeric(2)
                    .suffix(BackupText::Megabytes)
                    .sortable(),
                TextColumn::new(Archive::made_at)
                    .label(BackupText::MadeColumn)
                    .since()
                    .date_time_tooltip()
                    .sortable(),
            ))
            .default_sort(Archive::made_at, SortDirection::Desc)
            .poll(10.seconds())
            .empty_state_heading(BackupText::EmptyHeading)
            .empty_state_description(BackupText::EmptyDescription)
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
        actions.add::<DownloadArchive>().add::<DeleteAction>()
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

/// Queues a whole backup, as `backup:run --isolated` makes it.
#[derive(Action)]
pub struct BackUpNow;

impl<U: BackupUser> ResourceAction<BackupResource<U>> for BackUpNow {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label(BackupText::BackUpNow)
            .icon(Icon::DatabaseBackup)
            .rate_limit(Limit::per_hour(5))
            .requires_confirmation()
            .modal_description(BackupText::BackUpNowDescription)
    }

    async fn authorize(user: &U) -> laravel::Result<Access> {
        Ok(BackupPolicy::manage(user))
    }

    async fn handle(user: &U, _input: ()) -> laravel::Result<ActionResult> {
        if Run::last().await?.is_some_and(|run| run.is_on()) {
            let notification = Notification::new(BackupText::BackUpNowBusy.message()).status(Status::Warning);
            return Ok(ActionResult::notify(notification));
        }
        let by = name(user)?;
        Run::keep(&by, RunState::Queued).await?;
        let job = MakeBackup { by: by.clone() }.dispatch();
        let queued = match laravel::resolve::<crate::Queue>().await?.0.clone() {
            Some(queue) => job.on_queue(queue).await,
            None => job.await,
        };
        if let Err(error) = queued {
            Run::keep(&by, RunState::Failed(error.to_string())).await?;
            return Err(error);
        }
        Ok(ActionResult::success(BackupText::BackUpNowQueued.message()))
    }
}

// The user's name as the application serializes it, or else their key, until the panel names its users for
// plugins.
fn name<U: BackupUser>(user: &U) -> laravel::Result<String> {
    if let Some(name) = serde_json::to_value(user)?["name"]
        .as_str()
        .filter(|name| !name.is_empty())
    {
        return Ok(name.to_owned());
    }
    Ok(match serde_json::to_value(user.auth_id())? {
        serde_json::Value::String(key) => key,
        key => key.to_string(),
    })
}

/// Streams an archive from its disk, once the user has confirmed their password.
#[derive(Action)]
pub struct DownloadArchive;

impl<U: BackupUser> Action<BackupResource<U>> for DownloadArchive {
    type Input = ();

    fn definition(definition: ActionDefinition<Archive, ()>) -> ActionDefinition<Archive, ()> {
        definition
            .label(BackupText::Download)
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
