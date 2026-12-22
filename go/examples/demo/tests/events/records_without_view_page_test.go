package events

import (
	"context"
	"slices"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// A fixture panel whose meetups have no View page: their programme is a page of theirs, and nests under them too. The
// meetups online are kept from everyone, and a social has no programme of its own page.
func programmes() *halogen.Panel[models.User] {
	titles := func(a *models.AgendaItem) *table.Table { return table.New(table.NewTextColumn(&a.Title)) }
	slots := panels.NewRelationManager(func(m *models.Meetup) *[]models.AgendaItem { return &m.AgendaItems }).Table(titles).
		VisibleFunc(func(m *models.Meetup) bool { return m.Kind != models.MeetupKindSocial })
	meetups := panels.NewResource[models.Meetup]().WithoutCreatePage().WithoutViewPage().WithoutTenantScope().
		RecordTitleAttribute(func(m *models.Meetup) *string { return &m.Title }).
		Policy(Policy[models.Meetup]{
			ViewAny: policies.ViewAnyMeetups, Create: policies.CreateMeetup, Update: policies.UpdateMeetup, Delete: policies.DeleteMeetup,
			View: func(m *models.Meetup) auth.Ability[models.User] {
				return func(context.Context, *models.User) error { return auth.Allow(!m.Online) }
			},
		}).
		Form(func(m *models.Meetup) *form.Form { return form.New(form.NewTextInput(&m.Title).Required()) }).
		Table(func(m *models.Meetup) *table.Table { return table.New(table.NewTextColumn(&m.Title)) })
	agenda := panels.NewResource[models.AgendaItem]().Slug("slots").WithoutCreatePage().WithoutTenantScope().
		ParentResource(meetups, func(a *models.AgendaItem) **models.Meetup { return &a.Meetup }).
		Policy(Policy[models.AgendaItem]{
			ViewAny: policies.ViewAnyAgendaItems, Create: policies.CreateAgendaItem, Update: policies.UpdateAgendaItem, Delete: policies.DeleteAgendaItem,
		}).
		Form(func(a *models.AgendaItem) *form.Form { return form.New(form.NewTextInput(&a.Title).Required()) }).
		Table(titles)
	meetups.RecordSubNavigation(panels.NewSubNavigation[models.Meetup]().Edit().Relation(slots).Resource(agenda))

	return halogen.NewPanel("programmes", policies.ViewPanel).Renderer(react.New()).
		Tenant[models.Publication]().
		Resources(meetups, agenda)
}

func TestAMeetupsProgrammeOpensWithoutItsViewPage(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, programmes())
	}))
	inTown := models.Meetup{Title: "In town", StartsAt: time.Now().Add(7 * 24 * time.Hour)}
	social := models.Meetup{Title: "Drinks", StartsAt: inTown.StartsAt, Kind: models.MeetupKindSocial}
	online := models.Meetup{Title: "From home", StartsAt: inTown.StartsAt, Online: true}
	for _, meetup := range []*models.Meetup{&inTown, &social, &online} {
		if err := model.Create(client.Context(), meetup); err != nil {
			t.Fatal(err)
		}
	}
	// An author reads the meetups and changes none.
	author := tests.As(t, client, models.RoleAuthor)
	base := "/programmes/forge/meetups/"

	author.Get(base + itoa(inTown.ID)).AssertNotFound()
	list := author.Get(base + itoa(inTown.ID) + "/slots").AssertOK()
	crumbs := list.Prop[[]schema.Breadcrumb]("resource.breadcrumbs")
	if at := slices.IndexFunc(crumbs, func(crumb schema.Breadcrumb) bool { return crumb.Title == "In town" }); at < 0 || crumbs[at].URL != nil {
		t.Errorf("the programme's breadcrumbs are %+v, want the meetup's without a link", crumbs)
	}
	pages := list.Prop[[]schema.SubNavigationItem]("subNavigation")
	if len(pages) != 2 {
		t.Fatalf("the author sees %+v, want the meetup's two pages of its programme", pages)
	}
	for i, slug := range []string{"agenda-items", "slots"} {
		if want := base + itoa(inTown.ID) + "/" + slug; !strings.HasSuffix(pages[i].URL, want) {
			t.Errorf("a page of the programme is at %q, want %q", pages[i].URL, want)
		}
		author.Get(pages[i].URL).AssertOK()
	}
	if pages := author.Get(base + itoa(social.ID) + "/slots").AssertOK().Prop[[]schema.SubNavigationItem]("subNavigation"); len(pages) != 1 {
		t.Errorf("the social shows %+v, want its nested programme alone", pages)
	}
	author.Get(base + itoa(social.ID) + "/agenda-items").AssertNotFound()
	author.Get(base + itoa(online.ID) + "/slots").AssertForbidden()
}
