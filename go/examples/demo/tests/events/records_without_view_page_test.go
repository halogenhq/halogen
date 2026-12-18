package events

import (
	"context"
	"slices"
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
// meetups online are kept from everyone.
func programmes() *halogen.Panel[models.User] {
	titles := func(a *models.AgendaItem) *table.Table { return table.New(table.NewTextColumn(&a.Title)) }
	slots := panels.NewRelationManager(func(m *models.Meetup) *[]models.AgendaItem { return &m.AgendaItems }).Table(titles)
	meetups := panels.NewResource[models.Meetup]().WithoutCreatePage().WithoutViewPage().WithoutTenantScope().
		RecordTitleAttribute(func(m *models.Meetup) *string { return &m.Title }).
		Policy(Policy[models.Meetup]{
			ViewAny: policies.Meetups.ViewAny, Create: policies.Meetups.Create, Update: policies.Meetups.Update, Delete: policies.Meetups.Delete,
			View: func(m *models.Meetup) auth.Ability[models.User] {
				return func(context.Context, *models.User) error { return auth.Allow(!m.Online) }
			},
		}).
		Form(func(m *models.Meetup) *form.Form { return form.New(form.NewTextInput(&m.Title).Required()) }).
		Table(func(m *models.Meetup) *table.Table { return table.New(table.NewTextColumn(&m.Title)) })
	agenda := panels.NewResource[models.AgendaItem]().WithoutCreatePage().WithoutTenantScope().
		ParentResource(meetups, func(a *models.AgendaItem) **models.Meetup { return &a.Meetup }).
		Policy(Policy[models.AgendaItem]{
			ViewAny: policies.AgendaItems.ViewAny, Create: policies.AgendaItems.Create, Update: policies.AgendaItems.Update, Delete: policies.AgendaItems.Delete,
		}).
		Form(func(a *models.AgendaItem) *form.Form { return form.New(form.NewTextInput(&a.Title).Required()) }).
		Table(titles)
	meetups.RecordSubNavigation(panels.NewSubNavigation[models.Meetup]().Edit().Relation(slots).Resource(agenda))

	return halogen.NewPanel("programmes", policies.Admin.ViewPanel).Renderer(react.New()).
		Tenant[models.Publication]().
		Resources(meetups, agenda)
}

func TestAMeetupsProgrammeOpensWithoutItsViewPage(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, programmes())
	}))
	inTown := models.Meetup{Title: "In town", StartsAt: time.Now().Add(7 * 24 * time.Hour)}
	online := models.Meetup{Title: "From home", StartsAt: inTown.StartsAt, Online: true}
	for _, meetup := range []*models.Meetup{&inTown, &online} {
		if err := model.Create(client.Context(), meetup); err != nil {
			t.Fatal(err)
		}
	}
	// An author reads the meetups and changes none.
	author := tests.As(t, client, models.RoleAuthor)
	base := "/programmes/forge/meetups/"

	author.Get(base + itoa(inTown.ID)).AssertNotFound()
	list := author.Get(base + itoa(inTown.ID) + "/agenda-items").AssertOK()
	crumbs := list.Prop[[]schema.Breadcrumb]("resource.breadcrumbs")
	if at := slices.IndexFunc(crumbs, func(crumb schema.Breadcrumb) bool { return crumb.Title == "In town" }); at < 0 || crumbs[at].URL != nil {
		t.Errorf("the programme's breadcrumbs are %+v, want the meetup's without a link", crumbs)
	}
	pages := list.Prop[[]schema.SubNavigationItem]("subNavigation")
	if len(pages) != 2 {
		t.Fatalf("the author sees %+v, want the meetup's two pages of its programme", pages)
	}
	for _, page := range pages {
		author.Get(page.URL).AssertOK()
	}
	author.Get(base + itoa(online.ID) + "/agenda-items").AssertForbidden()
}
