package operations

import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// A long history is slow to count, so the list reads from a cursor and has
// no total.
func finishedJobsResource[U User](plugin *Plugin[U], failed *halogen.StoreResource[FailedJob, U]) *halogen.Resource[FinishedJob, U] {
	return halogen.For[U]().NewResource[FinishedJob]().
		Slug("finished-jobs").
		Policy(policy[FinishedJob](plugin.viewAny)).
		ModelLabel("finished job").
		PluralModelLabel("finished jobs").
		NavigationLabel("Finished jobs").
		NavigationIcon(schema.IconListChecks).
		NavigationSort(3).
		RecordTitleAttribute(func(j *FinishedJob) *string { return &j.Label }).
		WithoutTenantScope().
		WithoutCreatePage().
		WithoutEditPage().
		WithoutViewPage().
		QueryFunc(func(_ context.Context, query *model.Builder[FinishedJob], _ *U) (*model.Builder[FinishedJob], error) {
			return query.WhereNotNull("finished_at"), nil
		}).
		Table(func(j *FinishedJob) *table.Table {
			return table.New(
				table.NewTextColumn(&j.Label).Label("Name").Searchable(),
				table.NewTextColumn(&j.Outcome).Label("Outcome").Badge().
					EnumLabels(runOutcomes...).EnumColors(runOutcomes...),
				table.NewTextColumn(&j.FinishedAt).Label("Finished").Since().DateTimeTooltip(),
				table.NewComputedTextColumn("took", func(ctx context.Context, j *FinishedJob) *string { return took(ctx, j.DurationMS) }).
					Label("Took"),
				table.NewLoadedTextColumn("started_by", starterOf, namesOf[U]).Label("Started by"),
				table.NewTextColumn(&j.Kind).Label("Kind").EnumLabels(runKinds...).ToggleableHiddenByDefault(),
				table.NewTextColumn(&j.Queue).Label("Queue").Searchable().ToggleableHiddenByDefault(),
				table.NewTextColumn(&j.Connection).Label("Connection").ToggleableHiddenByDefault(),
				table.NewTextColumn(&j.Attempts).Label("Attempts").ToggleableHiddenByDefault(),
			).
				Filters(
					// The list holds what ended, so none of it is Running.
					table.NewSelectFilter(&j.Outcome).Label("Outcome").EnumOptions(runOutcomes[1:]...),
					table.NewSelectFilter(&j.Kind).Label("Kind").EnumOptions(runKinds...),
					table.NewSelectFilter(&j.UserID).Label("Started by").OptionsFunc(plugin.people),
					table.NewDateFilter(&j.FinishedAt).Label("Finished"),
				).
				// Failed jobs keeps its error.
				RecordURLFunc(func(ctx context.Context, job *FinishedJob) (string, error) {
					if job.Kind != RunKindJob || job.Outcome != RunOutcomeFailed {
						return "", nil
					}

					return failed.ViewURL(ctx, &FailedJob{JobID: job.RunID})
				}).
				DefaultSort(&j.ID, table.SortDirectionDesc).
				SearchPlaceholder("Search names and queues").
				EmptyStateHeading("No finished jobs").
				EmptyStateDescription("A job comes here as it ends.").
				EmptyStateIcon(schema.IconListChecks).
				CursorPaginate().
				Paginated(25, 50, 100)
		}).
		RecordActions().
		ToolbarActions()
}
