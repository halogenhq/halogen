package halogen_test

import (
	"context"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"
)

// The user menu's actions of these tests are fixtures: a tally that a
// staffer resets from the menu, which a guest may not, and actions that the
// menu can't run.

type resetMyTally struct{ count *int }

func (resetMyTally) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Reset my tally").Icon("rotate-ccw").Color(schema.ColorDanger).RequiresConfirmation()
}

func (resetMyTally) Authorize(_ context.Context, u *staffer) error {
	return auth.Allow(u.Email != "guest@example.com")
}

func (r resetMyTally) Handle(context.Context, *staffer, struct{}) (*action.Result, error) {
	*r.count = 0

	return action.Success("Reset."), nil
}

func menuClient(t *testing.T, count *int) func(who staffer) *webtest.Client {
	t.Helper()
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).Renderer(renderer).
		UserMenuItems(navigation.NewMenuItem("Help").URL("https://help.example.com")).
		UserMenuItems(navigation.NewActionMenuItem(action.NewPanelAction(resetMyTally{count})).Icon("eraser"))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})

	return func(who staffer) *webtest.Client {
		return client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &who) })
	}
}

func TestTheUserMenuOffersItsActionToTheUsersItAuthorizes(t *testing.T) {
	count := 4
	as := menuClient(t, &count)

	menu := as(staffer{ID: 1}).Get("/admin").AssertOK().Prop[schema.UserMenu]("panel.userMenu")
	if len(menu.Groups) != 2 || len(menu.Groups[1]) != 1 {
		t.Fatalf("the user menu is %+v", menu.Groups)
	}
	item := menu.Groups[1][0]
	if item.Label != "Reset my tally" || item.Icon != "eraser" || item.Color != schema.ColorDanger || item.URL != nil || item.Action == nil || item.Action.Name != "reset-my-tally" {
		t.Errorf("the menu's action is %+v", item)
	}
	guest := as(staffer{ID: 2, Email: "guest@example.com"}).Get("/admin").AssertOK().Prop[schema.UserMenu]("panel.userMenu")
	if len(guest.Groups) != 1 {
		t.Errorf("a guest's user menu is %+v", guest.Groups)
	}
}

func TestTheUserMenusActionRunsForTheUser(t *testing.T) {
	count := 4
	as := menuClient(t, &count)

	as(staffer{ID: 1}).WithoutRedirects().WithHeader("Referer", "/admin").
		PostJSON("/admin/user-menu/actions/reset-my-tally", map[string]any{}).
		AssertRedirect("/admin")
	if count != 0 {
		t.Errorf("the tally is %d", count)
	}
	count = 4
	as(staffer{ID: 2, Email: "guest@example.com"}).PostJSON("/admin/user-menu/actions/reset-my-tally", map[string]any{}).AssertForbidden()
	as(staffer{ID: 1}).PostJSON("/admin/user-menu/actions/archive", map[string]any{}).AssertNotFound()
	if count != 4 {
		t.Errorf("a refused run left the tally at %d", count)
	}
}

type pickAuthor struct{}

type pickedAuthor struct {
	AuthorID int64 `json:"author_id"`
	Author   *user `json:"author,omitzero" model:"belongs_to"`
}

func (pickAuthor) Definition(d *action.Definition[struct{}, pickedAuthor]) *action.Definition[struct{}, pickedAuthor] {
	return d.Schema(func(in *pickedAuthor) []form.Component {
		return []form.Component{form.NewSelect(&in.AuthorID).Relationship(&in.Author, &in.Author.Email)}
	})
}

func (pickAuthor) Authorize(context.Context, *user) error { return nil }

func (pickAuthor) Handle(context.Context, *user, pickedAuthor) (*action.Result, error) {
	return nil, nil
}

type clearDrafts struct{}

func (clearDrafts) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d
}

func (clearDrafts) Authorize(context.Context, *user) error { return nil }

func (clearDrafts) Handle(context.Context, *user, struct{}) (*action.Result, error) {
	return nil, nil
}

type backUp struct{ clearDrafts }

func (backUp) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Downloads()
}

func TestAUserMenusActionsThatItCantRunStopTheBoot(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone).
		UserMenuItems(
			navigation.NewActionMenuItem(action.NewPanelAction(clearDrafts{})),
			navigation.NewActionMenuItem(action.NewPanelAction(clearDrafts{})),
			navigation.NewActionMenuItem(action.NewPanelAction(clearDrafts{})).URL("/drafts"),
			navigation.NewActionMenuItem(action.NewPanelAction(backUp{})),
		).
		UserMenuItems(navigation.NewActionMenuItem(action.NewPanelAction(pickAuthor{}))))
	for _, problem := range []string{
		"halogen: the admin panel's user menu has the action clear-drafts twice: show it once",
		"halogen: the admin panel's user menu has the action back-up, which downloads a file: only an action of a page does",
		"halogen: the admin panel's user menu: a user menu item runs an action and leads to a URL: give it one of them",
		"halogen: the admin panel's user menu: the pick-author action's author_id field relates to halogen_test.user, which the panel has no resource of: take it out, run `laravel make:halogen-resource user` and put it back beside that resource, whose query scope and policy bound the records it offers",
	} {
		if !strings.Contains(message, problem) {
			t.Errorf("the boot error doesn't say %q:\n%s", problem, message)
		}
	}
}
