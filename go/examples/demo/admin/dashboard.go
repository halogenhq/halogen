package admin

import (
	"context"
	_ "embed"
	"strconv"
	"time"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/tenancy"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"demo/admin/widgets"
	"demo/models"
	"demo/policies"
)

// newsroomKey is a key of the newsroom's own catalog of messages.
type newsroomKey string

// newsroomDays labels the dashboards' range of days.
const newsroomDays newsroomKey = "dashboard.days"

var (
	//go:embed lang/newsroom/en.json
	newsroomEn []byte
	//go:embed lang/newsroom/vi.json
	newsroomVi []byte
)

// newsroomCatalog is the newsroom's messages, in English and Vietnamese, the
// keys of the Rust edition's that the Go edition's pages show.
var newsroomCatalog = i18n.NewCatalog("newsroom", newsroomDays, "posts.subheading", "posts.archived_subheading", "search.author", "search.category", "search.uncategorized", "search.venue", "search.online", "search.date", "search.meetup").Messages("en", newsroomEn).Messages("vi", newsroomVi)

// days is the dashboards' range of days, which their widgets read.
func days(f *widgets.DashboardFilters) *form.DateRangePicker {
	return form.NewDateRangePicker(&f.From, &f.To).Label(newsroomCatalog.Label(newsroomDays))
}

// dashboards returns the panel's dashboards: its home, the newsroom's
// figures for the days and the section that its filters choose, which the
// browser keeps, and the audience desk's overview, for the staff who may see
// readers, whose filters open from its header. The pending comments' count
// follows the moderators' work as they approve and file comments, and the
// queue's table on both dashboards follows the comments as they come in and
// as the moderators work through them, and holds its place as it loads;
// where no Reverb server reaches the panel, it polls instead.
func dashboards(meetups *halogen.Resource[models.Meetup, models.User]) []halogen.DashboardPage[models.User] {
	home := halogen.NewDashboard[models.User, widgets.DashboardFilters]("").
		PersistFilters().
		Filters(func(f *widgets.DashboardFilters) *form.Form {
			return form.New(
				days(f),
				form.NewSelect(&f.CategoryID).
					Relationship(&f.Category, "name").
					Label("Section").
					Placeholder("Every section").
					VisibleFor(policies.ViewAnyCategories),
			).Columns(2)
		}).
		Widgets(
			halogenwidgets.New(widgets.AudienceOverview{}).Eager().ColumnSpanFull().Live[models.Comment](),
			halogenwidgets.New(widgets.WriterFees{}).VisibleFor(policies.ViewFee),
			halogenwidgets.New(widgets.NewSubscribers{}).VisibleFor(policies.ManageSubscribers).Cache(10*time.Minute, time.Hour),
			halogenwidgets.New(widgets.PostsByCategory{}),
			halogenwidgets.New(widgets.PendingComments{}).Poll(30*time.Second).PlaceholderHeight(320),
			halogenwidgets.New(widgets.NextMeetup{Calendar: func(ctx context.Context) (string, error) {
				return halogen.PageURL(ctx, CalendarPage{})
			}}),
		)
	audience := halogen.NewDashboard[models.User, widgets.DashboardFilters]("audience").
		Title("Audience").
		NavigationLabel("Overview").
		NavigationIcon(schema.IconChartLine).
		NavigationGroup(deskAudience).
		NavigationSort(0).
		FiltersInModal().
		VisibleFor(policies.ManageSubscribers).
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
	return d.Label("Remove bounced readers").
		RequiresConfirmation().
		ModalDescription("The readers whose address bounced leave the mailing list for good.")
}

// Authorize admits the staff who manage subscribers.
func (RemoveBouncedReaders) Authorize(ctx context.Context, user *models.User) error {
	return policies.ManageSubscribers()(ctx, user)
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
	if removed == 1 {
		return action.Success("One bounced reader was removed."), nil
	}

	return action.Success(strconv.FormatInt(removed, 10) + " bounced readers were removed."), nil
}
