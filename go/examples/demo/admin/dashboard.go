package admin

import (
	"context"
	"time"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/tenancy"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"demo/admin/newsroom"
	"demo/admin/widgets"
	"demo/models"
	"demo/policies"
)

func days(f *widgets.DashboardFilters) *form.DateRangePicker {
	return form.NewDateRangePicker(&f.From, &f.To).
		Label(newsroom.Words.Label("dashboard.days")).
		StartLabel(newsroom.Words.Label("dashboard.from")).
		EndLabel(newsroom.Words.Label("dashboard.to"))
}

// The widgets follow the moderators' work, and poll where no Reverb server reaches the panel.
func dashboards(comments *Resource[models.Comment], meetups *Resource[models.Meetup]) []halogen.DashboardPage[models.User] {
	home := panels.NewDashboard[widgets.DashboardFilters]("").
		PersistFilters().
		Filters(func(f *widgets.DashboardFilters) *form.Form {
			return form.New(
				days(f),
				form.NewSelect(&f.CategoryID).
					Relationship(&f.Category, "name").
					Label(newsroom.Words.Label("dashboard.section")).
					Placeholder(newsroom.Words.Label("dashboard.every_section")).
					VisibleFor(policies.Categories.ViewAny),
			).Columns(2)
		}).
		Widgets(
			halogenwidgets.New(widgets.AudienceOverview{Queue: func(ctx context.Context) (string, error) {
				return halogenwidgets.NewListURL(comments).Tab("pending").URL(ctx)
			}}).Eager().ColumnSpanFull().Live[models.Comment](),
			halogenwidgets.New(widgets.WriterFees{}).VisibleFor(policies.Posts.ViewFee),
			halogenwidgets.New(widgets.NewSubscribers{}).VisibleFor(policies.Subscribers.ViewAny).Cache(10*time.Minute, time.Hour),
			halogenwidgets.New(widgets.PostsByCategory{}),
			halogenwidgets.New(widgets.PendingComments{}).Poll(30*time.Second).PlaceholderHeight(320),
			halogenwidgets.New(widgets.NextMeetup{Calendar: func(ctx context.Context) (string, error) {
				return halogen.PageURL(ctx, CalendarPage{})
			}}),
		).
		// The home page is the editor-in-chief's morning. The sidebar's
		// Health item tells the admins what fails.
		WithoutPanelWidgets("health-summary")
	audience := panels.NewDashboard[widgets.DashboardFilters]("audience").
		Title(deskAudience).
		NavigationLabel(newsroom.Words.Label("desks.overview")).
		NavigationIcon(schema.IconChartLine).
		NavigationGroup(deskAudience).
		NavigationSort(0).
		FiltersInModal().
		VisibleFor(policies.Subscribers.ViewAny).
		Filters(func(f *widgets.DashboardFilters) *form.Form { return form.New(days(f)) }).
		Widgets(
			halogenwidgets.New(widgets.NewSubscribers{}).Cache(10*time.Minute, time.Hour).VisibleFrom(schema.ContainerSizeLG),
			halogenwidgets.New(widgets.PendingComments{}).Poll(30*time.Second).PlaceholderHeight(320),
		).
		HeaderActions(action.NewPageAction(RemoveBouncedReaders{}))

	return []halogen.DashboardPage[models.User]{home, audience}
}

// RemoveBouncedReaders takes the readers whose address bounced off the
// title's mailing list for good, from the audience desk's dashboard.
type RemoveBouncedReaders struct{}

// Definition asks for a confirmation, since the readers leave for good.
func (RemoveBouncedReaders) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label(newsroom.Words.Label("dashboard.remove_bounced")).
		RequiresConfirmation().
		ModalDescription(newsroom.Words.Label("dashboard.remove_bounced_description"))
}

// Authorize admits the staff who manage subscribers.
func (RemoveBouncedReaders) Authorize(ctx context.Context, user *models.User) error {
	return policies.Subscribers.ViewAny()(ctx, user)
}

// Handle deletes the title's bounced readers and says how many there were.
func (RemoveBouncedReaders) Handle(ctx context.Context, _ *models.User, _ struct{}) (*action.Result, error) {
	publication, _ := tenancy.Key[int64](ctx)
	removed, err := model.Query[models.Subscriber]().
		WhereEq("publication_id", publication).
		WhereEq("status", models.SubscriberStatusBounced).
		Delete(ctx)
	if err != nil {
		return nil, err
	}
	return action.Success(newsroom.Words.MessageCount(ctx, "dashboard.bounced_removed", int(removed), nil)), nil
}
