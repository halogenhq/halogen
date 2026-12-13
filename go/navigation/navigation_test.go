package navigation_test

import (
	"context"
	"strings"
	"testing"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"
)

type user struct{ ID string }

func (u user) AuthIdentifier() string    { return u.ID }
func (u user) AuthPassword() string      { return "" }
func (u user) AuthRememberToken() string { return "" }

func TestACollapsedGroupFoldsAway(t *testing.T) {
	group := navigation.NewGroup("Administration").Icon("settings").Collapsed().Schema(context.Background())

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

func TestAGroupAddedTwiceKeepsItsPlaceAndTakesTheItemsOfBoth(t *testing.T) {
	newsroom := navigation.NewGroup("Newsroom")
	drafts := navigation.NewItem[user]("Drafts").URL("/drafts").Group("Elsewhere")
	builder := navigation.NewBuilder[user]().
		Items(navigation.NewItem[user]("Home").URL("/")).
		Group(newsroom, drafts).
		Group(navigation.NewGroup("Shop").Collapsed()).
		Group(navigation.NewGroup("Newsroom").Icon("newspaper").Collapsible(), navigation.NewItem[user]("Ideas").URL("/ideas"))

	var placed []string
	for group, item := range builder.All() {
		placed = append(placed, group+"/"+item.Label())
	}
	if strings.Join(placed, ",") != "/Home,Newsroom/Drafts,Newsroom/Ideas" {
		t.Errorf("the items are %v", placed)
	}
	groups := builder.Groups()
	if len(groups) != 2 || groups[0].Label() != "Newsroom" || groups[1].Label() != "Shop" {
		t.Fatalf("the groups are %+v", groups)
	}
	if merged := groups[0].Schema(context.Background()); merged.Icon != "newspaper" || merged.Collapsible == nil || merged.Collapsed != nil {
		t.Errorf("the merged group is %+v", merged)
	}
	// The host's group stays as it declared it.
	if declared := newsroom.Schema(context.Background()); declared.Icon != "" || declared.Collapsible != nil {
		t.Errorf("the declared group became %+v", declared)
	}
}

func TestAResourcesItemLaysItsOwnSettingsOverTheResourcesAndLeadsToItsList(t *testing.T) {
	item := navigation.NewResourceItem[user]("posts").Icon("pen").Sort(2).OpenURLInNewTab()
	sort := int64(5)
	shown, group := item.Overlay(schema.NavigationItem{Label: "Posts", URL: "/admin/posts", Icon: "file", ActiveIcon: "file-text", Sort: &sort}, "Newsroom")
	if shown.Label != "Posts" || shown.Icon != "pen" || shown.ActiveIcon != "file-text" || *shown.Sort != 2 || !*shown.ShouldOpenURLInNewTab || group != "Newsroom" {
		t.Errorf("the item is %+v in %q", shown, group)
	}
	if problem := item.Problem(); problem != nil {
		t.Errorf("the item has a problem: %v", problem)
	}
	if problem := navigation.NewPageItem[user]("settings").URL("/settings").Problem(); problem == nil || !strings.Contains(problem.Error(), "leads to its page") {
		t.Errorf("the problem is %v", problem)
	}
}
