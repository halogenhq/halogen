package write

import (
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/admin"
	"demo/models"
	"demo/policies"
)

// Meetups returns the community's meetups as the writers read them, on a
// list and on its calendar, to pitch their posts around. The community team
// runs them in /admin, so the portal's open no page.
func Meetups() *Resource[models.Meetup] {
	return panels.NewResource[models.Meetup]().
		WithoutTenantScope().
		AI(func(*models.Meetup) *ai.Access { return ai.NewReadAccess() }).
		Policy(Policy[models.Meetup]{
			Owner:     "MeetupPolicy",
			ViewAny:   policies.ViewAnyMeetups,
			Create:    policies.CreateMeetup,
			Update:    policies.UpdateMeetup,
			Delete:    policies.DeleteMeetup,
			Replicate: policies.ReplicateMeetup,
		}).
		ModelLabel("meetup").
		PluralModelLabel("meetups").
		NavigationLabel("Meetups").
		NavigationIcon(schema.IconCalendarDays).
		NavigationSort(2).
		NavigationBadgeFunc(admin.WeekBadge).
		RecordTitleAttribute(func(m *models.Meetup) *string { return &m.Title }).
		Table(func(m *models.Meetup) *table.Table {
			return table.New(
				table.NewTextColumn(&m.Title).Searchable().Sortable().CardTitle(),
				table.NewTextColumn(&m.StartsAt).DateTime().Sortable().CardMeta(),
				table.NewTextColumn(&m.Venue.Name).Label("Venue").Placeholder("Online").CardMeta(),
			).
				DefaultSort(&m.StartsAt, table.SortDirectionDesc).
				Calendar(table.NewCalendar(&m.StartsAt).End(&m.EndsAt).WithoutMoves())
		})
}
