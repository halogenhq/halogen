package admin

import (
	"context"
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
	"demo/resources"
)

type newsroomKey string

const (
	newsroomDays         newsroomKey = "dashboard.days"
	newsroomArchive      newsroomKey = "posts.archived"
	newsroomCommentTitle newsroomKey = "comments.title"
)

// The keys of the Rust edition's that the Go edition's pages show.
var newsroomCatalog = i18n.NewCatalog("newsroom", "desks.newsroom", "desks.events", "desks.audience", "desks.administration", "desks.website", "desks.operations", "desks.overview", "desks.new_post", "desks.analytics", newsroomDays, "posts.subheading", newsroomArchive, "posts.archived_subheading", "search.author", "search.category", "search.uncategorized", "search.venue", "search.online", "search.date", "search.meetup", "posts.model", "posts.plural", "posts.navigation", "posts.tab_all", "posts.tab_needs_review", "posts.tab_scheduled", "posts.search", "posts.sync_feed", "comments.model", "comments.plural", "comments.navigation", "comments.tab_pending", "comments.tab_approved", "comments.tab_spam", "categories.model", "categories.plural", "categories.navigation", "media.model", "media.plural", "media.navigation", "meetups.model", "meetups.plural", "meetups.navigation", "venues.model", "venues.plural", "venues.navigation", "subscribers.model", "subscribers.plural", "subscribers.navigation", "issues.model", "issues.plural", "issues.navigation", "staff.model", "staff.plural", "staff.navigation", "dashboard.section", "dashboard.every_section", "calendar.title", "settings.rebuild_search_index", "subscribers.remind_pending_readers", newsroomCommentTitle, "publications.current").Messages("en", resources.NewsroomEn).Messages("vi", resources.NewsroomVi)

func days(f *widgets.DashboardFilters) *form.DateRangePicker {
	return form.NewDateRangePicker(&f.From, &f.To).Label(newsroomCatalog.Label(newsroomDays))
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
					Label(newsroomCatalog.Label("dashboard.section")).
					Placeholder(newsroomCatalog.Label("dashboard.every_section")).
					VisibleFor(policies.ViewAnyCategories),
			).Columns(2)
		}).
		Widgets(
			halogenwidgets.New(widgets.AudienceOverview{Queue: func(ctx context.Context) (string, error) {
				return halogenwidgets.NewListURL(comments).Tab("pending").URL(ctx)
			}}).Eager().ColumnSpanFull().Live[models.Comment](),
			halogenwidgets.New(widgets.WriterFees{}).VisibleFor(policies.ViewFee),
			halogenwidgets.New(widgets.NewSubscribers{}).VisibleFor(policies.ManageSubscribers).Cache(10*time.Minute, time.Hour),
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
		NavigationLabel(newsroomCatalog.Label("desks.overview")).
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
