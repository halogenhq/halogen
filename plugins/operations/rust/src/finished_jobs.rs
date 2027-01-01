use halogen::action::{Actions, BulkActions};
use halogen::table::{DateFilter, SelectFilter, SortDirection, Table, TextColumn};
use halogen::{HasOptions, Icon, ModelResource, ResourcePage};
use laravel::db::Builder;

use crate::runs::{FinishedJob, RunKind, RunOutcome, people, starters, took};
use crate::{FailedJobResource, OperationsPolicy, OperationsUser};

// The jobs, the panels' queued actions and the tasks that ended, under the plugin's `finished_jobs`.
#[halogen::resource(
    model = FinishedJob,
    policy = OperationsPolicy,
    configuration = halogen::Placement,
    slug = "finished-jobs",
    model_label = "finished job",
    plural_model_label = "finished jobs",
    navigation_label = "Finished jobs",
    record_title_attribute = FinishedJob::label,
    navigation_icon = Icon::ListChecks,
    navigation_sort = 3,
    without_tenant_scope,
    without_create_page,
    without_edit_page,
    without_view_page
)]
impl<U: OperationsUser> halogen::ResourceHooks for FinishedJobResource<U> {
    fn query(query: Builder<FinishedJob>, _user: Option<&U>, _: &halogen::Placement) -> Builder<FinishedJob> {
        query.filter(FinishedJob::finished_at.is_not_null())
    }

    // A long history is slow to count, so the list reads from a cursor and has no total.
    fn table(table: Table<FinishedJob>) -> Table<FinishedJob> {
        table
            .columns((
                TextColumn::new(FinishedJob::label).label("Name").searchable(),
                TextColumn::new(FinishedJob::outcome)
                    .label("Outcome")
                    .badge()
                    .enum_labels()
                    .enum_colors(),
                TextColumn::new(FinishedJob::finished_at)
                    .label("Finished")
                    .since()
                    .date_time_tooltip(),
                TextColumn::computed("took", |job: &FinishedJob| job.duration_ms.map(took)).label("Took"),
                TextColumn::loaded(
                    "started_by",
                    |job: &FinishedJob| (job.panel.clone(), job.user_id.clone()),
                    starters::<U>,
                )
                .label("Started by"),
                TextColumn::new(FinishedJob::kind)
                    .label("Kind")
                    .enum_labels()
                    .toggleable_hidden_by_default(),
                TextColumn::new(FinishedJob::queue)
                    .label("Queue")
                    .searchable()
                    .toggleable_hidden_by_default(),
                TextColumn::new(FinishedJob::connection)
                    .label("Connection")
                    .toggleable_hidden_by_default(),
                TextColumn::new(FinishedJob::attempts)
                    .label("Attempts")
                    .toggleable_hidden_by_default(),
            ))
            .filters((
                SelectFilter::new(FinishedJob::outcome).label("Outcome").options(
                    RunOutcome::options()
                        .into_iter()
                        .filter(|(outcome, _)| *outcome != RunOutcome::Running),
                ),
                SelectFilter::new(FinishedJob::kind).label("Kind").enum_options(),
                SelectFilter::new(FinishedJob::user_id)
                    .label("Started by")
                    .options_with(|_user: U| people::<U>()),
                DateFilter::new(FinishedJob::finished_at).label("Finished"),
            ))
            // Failed jobs keeps its error.
            .record_url_with(|job: &FinishedJob| {
                (job.kind == RunKind::Job && job.outcome == RunOutcome::Failed)
                    .then(|| <FailedJobResource<U> as ModelResource>::page_url(ResourcePage::Index).ok())
                    .flatten()
                    .map(|index| format!("{index}/{}", job.run_id))
            })
            .default_sort(FinishedJob::id, SortDirection::Desc)
            .search_placeholder("Search names and queues")
            .empty_state_heading("No finished jobs")
            .empty_state_description("A job comes here as it ends.")
            .empty_state_icon(Icon::ListChecks)
            .cursor_paginate()
            .paginated([25, 50, 100])
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions
    }
}
