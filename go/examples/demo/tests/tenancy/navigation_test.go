package tenancy

import (
	"context"
	"slices"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/tenancy"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// A sidebar whose items follow the title, with a fixture panel, the press
// desk at /press, whose letters open under The Forge alone. Each title has
// the same desks, so the reference app places no such page.

func lettersDesk(opens func(title int64) bool) *halogen.Panel[models.User] {
	letters := func() auth.Ability[models.User] {
		return func(ctx context.Context, _ *models.User) error {
			title, _ := tenancy.Key[int64](ctx)
			return auth.Allow(opens(title))
		}
	}
	blank := func(*masthead) *form.Form { return form.New() }

	return halogen.NewPanel("press", policies.Admin.ViewPanel).Renderer(react.New()).
		Tenant[models.Publication]().
		Pages(
			halogen.NewPage[masthead]("Masthead", policies.Admin.ViewPanel).Form(blank),
			halogen.NewPage[masthead]("Letters", letters).Form(blank),
		)
}

func TestTheSidebarAsksThePoliciesUnderTheTitleOfThePage(t *testing.T) {
	var forge int64
	client := tests.New(t, withPanel(lettersDesk(func(title int64) bool { return title == forge })))
	forge = title(t, client.Context(), "forge").ID
	admin := tests.As(t, client, models.RoleAdmin)
	lists := func(page *webtest.Response, url string) bool {
		return slices.ContainsFunc(page.Prop[[]schema.NavigationGroup]("panel.navigation"), func(group schema.NavigationGroup) bool {
			return slices.ContainsFunc(group.Items, func(item schema.NavigationItem) bool { return item.URL == url })
		})
	}

	if page := admin.Get("/press/forge/masthead").AssertOK(); !lists(page, "/press/forge/letters") {
		t.Error("The Forge's sidebar leaves out its letters")
	}
	if page := admin.Get("/press/forge/gone").AssertNotFound(); !lists(page, "/press/forge/letters") {
		t.Error("the sidebar of The Forge's error page leaves out its letters")
	}
	if page := admin.Get("/press/anvil/masthead").AssertOK(); lists(page, "/press/anvil/letters") {
		t.Error("The Anvil's sidebar lists letters that it doesn't have")
	}
}
