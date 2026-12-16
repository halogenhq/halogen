package halogen_test

import (
	"context"
	"strings"
	"testing"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/table"
)

func staffersOnly() auth.Ability[staffer] {
	return func(context.Context, *staffer) error { return nil }
}

func staffersURL(context.Context, *staffer) (string, error) { return "/docs", nil }

func TestAnItemOfAnotherUserTypeStopsTheBoot(t *testing.T) {
	posts := panels.NewResource[post]().Policy(open[post]()).
		Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
		IndexHeaderActions(action.NewResourceURLAction("Pending").URLFunc(staffersURL))
	message := boot(t, halogen.NewPanel("admin", everyone).
		Renderer(halogentest.NewFixtureRenderer()).
		Resources(posts).
		NavigationItems(
			navigation.NewItem("Docs").URLFunc(staffersURL),
			navigation.NewResourceItem(posts).VisibleFor(staffersOnly),
		).
		UserMenuItems(
			navigation.NewMenuItem("Billing").URL("/billing").VisibleFor(staffersOnly),
			navigation.NewActionMenuItem(action.NewUserMenuAction(clearDrafts{})).VisibleFor(staffersOnly),
		).
		MultiFactorAuthentication(accounts.NewMultiFactorAuthentication().
			App(accounts.NewAppAuthentication()).
			RequiredFor(func(*staffer) bool { return false })))
	const types = " takes the user type halogen_test.staffer, not the panel's, halogen_test.user: write its functions over *halogen_test.user"
	for _, item := range []string{
		"the admin panel's Docs navigation item",
		"the admin panel's navigation item of the posts resource",
		"the admin panel's user menu: the Billing item",
		"the admin panel's user menu: the clear-drafts item",
		"the admin panel's multi-factor authentication",
		"the pending action",
	} {
		if !strings.Contains(message, item+types) {
			t.Errorf("the boot error doesn't refuse %s:\n%s", item, message)
		}
	}
}

func TestATenantMenusItemOfAnotherUserTypeStopsTheBoot(t *testing.T) {
	refuses(t, magazines().TenantMenuItems(navigation.NewMenuItem("Style guide").URLFunc(staffersURL)),
		"the admin panel's tenant menu: the Style guide item takes the user type halogen_test.staffer, not the panel's, halogen_test.editor")
}

func TestABuiltItemOfAnotherUserTypeFailsTheRequest(t *testing.T) {
	everybody := func() auth.Ability[user] { return everyone() }
	for name, item := range map[string]*navigation.Item{
		"Docs":    navigation.NewItem("Docs").URL("/docs").VisibleFor(everybody),
		"Reports": navigation.NewItem("Reports").URLFunc(func(context.Context, *user) (string, error) { return "/reports", nil }),
	} {
		as := sidebar(t, func(panel *halogen.Panel[staffer], preferences halogen.PanelPage[staffer]) *halogen.Panel[staffer] {
			return panel.Pages(preferences).NavigationFunc(func(*staffer) *navigation.Builder { return navigation.NewBuilder().Items(item) })
		})
		response := as(1).Get("/admin/preferences").AssertInternalServerError()
		want := "the admin panel's " + name + " navigation item takes the user type halogen_test.user, not the panel's, halogen_test.staffer"
		if len(response.Reported) != 1 || !strings.Contains(response.Reported[0].Error(), want) {
			t.Errorf("the request reports %v", response.Reported)
		}
	}
}
