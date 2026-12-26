package admin

import (
	"context"
	"strconv"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/export"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
)

// AgendaItems is the slots of a meetup's programme, nested under the
// meetup: its Agenda page lists them at /meetups/{meetup}/agenda-items, and
// each slot's pages follow, under the meetup's breadcrumbs, and the
// agenda's policy authorizes each slot.
func AgendaItems(meetups *Resource[models.Meetup]) *Resource[models.AgendaItem] {
	return panels.NewResource[models.AgendaItem]().
		WithoutTenantScope().
		ParentResource(meetups, func(a *models.AgendaItem) **models.Meetup { return &a.Meetup }).
		ModelLabel("agenda item").
		PluralModelLabel("agenda items").
		NavigationLabel("Agenda").
		ParentNavigationBadgeFunc(func(ctx context.Context, _ *models.User, m *models.Meetup) (*schema.NavigationBadge, error) {
			n, err := model.Related[models.AgendaItem](m).WhereEq("confirmed", false).Count(ctx)
			if err != nil || n == 0 {
				return nil, err
			}
			return &schema.NavigationBadge{Label: strconv.Itoa(n), Color: schema.ColorWarning}, nil
		}).
		NavigationIcon(schema.IconListOrdered).
		GloballySearchableAttributes(func(p *models.AgendaItem) []any { return []any{&p.Title} }).GlobalSearchResultDetailsFunc(searchAgendaItemDetails).
		RecordTitleAttribute(func(a *models.AgendaItem) *string { return &a.Title }).
		// The venue's screen shows the evening's programme as the editors
		// confirm it, read under its meetup with a staff member's token.
		AI(func(*models.AgendaItem) *ai.Access { return ai.NewReadAccess() }).
		API(func(*models.AgendaItem) *api.Access { return api.NewReadAccess() }).
		Policy(Policy[models.AgendaItem]{
			Owner:   "AgendaItemPolicy",
			ViewAny: policies.ViewAnyAgendaItems,
			Create:  policies.CreateAgendaItem,
			Update:  policies.UpdateAgendaItem,
			Delete:  policies.DeleteAgendaItem,
		}).
		Form(func(a *models.AgendaItem) *form.Form {
			return form.New(
				form.NewTextInput(&a.Title).Required().MaxLength(255),
				form.NewTimePicker(&a.StartsAt).Required().MinutesStep(5).ColumnSpan(1),
				form.NewTextInput(&a.Minutes).MinValue(5).MaxValue(240).ColumnSpan(1),
				form.NewToggle(&a.Confirmed).HelperText("Agreed with its speaker: it can move, but not go"),
			).Columns(2)
		}).
		Table(func(a *models.AgendaItem) *table.Table {
			return table.New(
				table.NewTextColumn(&a.Position).Label("#"),
				table.NewTextColumn(&a.Title).Searchable(),
				table.NewTextColumn(&a.StartsAt).Time(),
				table.NewTextColumn(&a.Minutes).Numeric(0),
				table.NewToggleColumn(&a.Confirmed),
			).DefaultSort(&a.Position, table.SortDirectionAsc)
		}).
		// A slot opens to read from the meetup's View page too, where its
		// programme lists the same rows.
		RecordActions(action.NewViewAction(), action.NewEditAction(), action.NewDeleteAction()).
		// The programme as the venue prints it for the evening, in the
		// order the list shows.
		Export(func(*models.AgendaItem) *export.Exporter { return export.New() }).
		// The editors clear the slots that fell through in one go; the
		// policy keeps each confirmed one.
		ToolbarActions(
			action.NewExportAction().Label("Export the programme").Icon(schema.IconPrinter),
			action.NewDeleteBulkAction(),
		)
}
