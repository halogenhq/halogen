package navigation_test

import (
	"context"
	"strings"
	"testing"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/navigation"
)

type user struct{ ID string }

func (u user) AuthIdentifier() string    { return u.ID }
func (u user) AuthPassword() string      { return "" }
func (u user) AuthRememberToken() string { return "" }

func TestACollapsedGroupFoldsAway(t *testing.T) {
	group := navigation.NewGroup("Administration").Icon("settings").Collapsed().Schema()

	if *group.Label != "Administration" || group.Icon != "settings" || !*group.Collapsible || !*group.Collapsed || group.Items == nil {
		t.Fatalf("the group is %+v", group)
	}
}

func TestAnItemLeadsWhereItsURLFuncSendsTheUserAndMatchesItExactly(t *testing.T) {
	item := navigation.NewItem[user]("My drafts").
		URLFunc(func(_ context.Context, u *user) (string, error) { return "/admin/forge/posts?author=" + u.ID, nil }).
		Group("Newsroom").
		Sort(1)

	shown, group, ok, err := item.Resolve(auth.WithUser(context.Background(), &user{ID: "7"}))
	if err != nil || !ok {
		t.Fatal(ok, err)
	}
	if shown.URL != "/admin/forge/posts?author=7" || shown.ActivePattern != shown.URL || group != "Newsroom" || *shown.Sort != 1 || shown.ShouldOpenURLInNewTab != nil {
		t.Fatalf("the item is %+v in %q", shown, group)
	}
}

func TestAnItemThatLeadsNowhereStopsTheBoot(t *testing.T) {
	for _, problem := range []error{
		navigation.NewItem[user]("Analytics").Problem(),
		navigation.NewMenuItem[user]("Style guide").Problem(),
	} {
		if problem == nil || !strings.Contains(problem.Error(), "leads nowhere") {
			t.Errorf("the problem is %v", problem)
		}
	}
}
