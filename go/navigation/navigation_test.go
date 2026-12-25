package navigation_test

import (
	"context"
	"strings"
	"testing"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/langtest"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"
)

type user struct{ ID string }

// member stands in for a panel's resource or page.
type member string

func (m member) BindResourceItem() bind.NavigationTarget { return bind.NavigationTarget{Member: m} }
func (m member) BindPageItem() bind.NavigationTarget     { return bind.NavigationTarget{Member: m} }

func (u user) AuthIdentifier() string    { return u.ID }
func (u user) AuthPassword() string      { return "" }
func (u user) AuthRememberToken() string { return "" }

func TestAnItemLeadsWhereItsURLFuncSendsTheUserAndMatchesItExactly(t *testing.T) {
	item := navigation.NewItem("My drafts").
		URLFunc(func(_ context.Context, u *user) (string, error) { return "/admin/forge/posts?author=" + u.ID, nil }).
		Group("Newsroom").
		VisibleFor(func() auth.Ability[user] {
			return func(_ context.Context, u *user) error { return auth.Allow(u != nil && u.ID == "7") }
		}).
		Sort(1)

	shown, group, ok, err := item.BindItem().Resolve(auth.WithUser(context.Background(), &user{ID: "7"}))
	if err != nil || !ok {
		t.Fatal(ok, err)
	}
	if shown.URL != "/admin/forge/posts?author=7" || shown.ActivePattern != shown.URL || group.English() != "Newsroom" || *shown.Sort != 1 || shown.OpenURLInNewTab != nil {
		t.Fatalf("the item is %+v in %q", shown, group.English())
	}
	if _, _, ok, err := item.BindItem().Resolve(auth.WithUser(context.Background(), &user{ID: "8"})); err != nil || ok {
		t.Errorf("the item shows to a user whom its ability refuses: %t, %v", ok, err)
	}
}

func TestAGroupAddedTwiceKeepsItsPlaceAndTakesTheItemsOfBoth(t *testing.T) {
	newsroom := navigation.NewGroup("Newsroom")
	drafts := navigation.NewItem("Drafts").URL("/drafts").Group("Elsewhere")
	builder := navigation.NewBuilder().
		Items(navigation.NewItem("Home").URL("/")).
		Group(newsroom, drafts).
		Group(navigation.NewGroup("Shop").Collapsed()).
		Group(navigation.NewGroup("Newsroom").Icon("newspaper").Collapsible(), navigation.NewItem("Ideas").URL("/ideas"))

	var placed []string
	for group, item := range builder.BindItems() {
		placed = append(placed, group.English()+"/"+item.Label)
	}
	if strings.Join(placed, ",") != "/Home,Newsroom/Drafts,Newsroom/Ideas" {
		t.Errorf("the items are %v", placed)
	}
	groups := builder.BindGroups()
	if len(groups) != 2 || groups[0].Label.English() != "Newsroom" || groups[1].Label.English() != "Shop" {
		t.Fatalf("the groups are %+v", groups)
	}
	if merged := groups[0].Schema(context.Background()); merged.Icon != "newspaper" || merged.Collapsible == nil || merged.Collapsed != nil {
		t.Errorf("the merged group is %+v", merged)
	}
	if folded := groups[1].Schema(context.Background()); folded.Collapsible == nil || folded.Collapsed == nil {
		t.Errorf("the folded group is %+v", folded)
	}
	// The host's group stays as it declared it.
	if declared := navigation.NewBuilder().Group(newsroom).BindGroups()[0].Schema(context.Background()); declared.Icon != "" || declared.Collapsible != nil {
		t.Errorf("the declared group became %+v", declared)
	}
}

func TestAGroupOfACatalogsLabelIsOneGroupByItsKey(t *testing.T) {
	desks := langtest.Words{"Newsroom": "Tòa soạn"}
	newsroom := i18n.LabelOf("Newsroom")
	builder := navigation.NewBuilder().
		Group(navigation.NewGroup(newsroom).Icon("newspaper"), navigation.NewItem("Posts").URL("/posts")).
		Group(navigation.NewGroup(newsroom).Collapsible(), navigation.NewItem("Tags").URL("/tags"))
	groups := builder.BindGroups()
	if len(groups) != 1 {
		t.Fatalf("the groups are %+v", groups)
	}
	heading := groups[0].Schema(desks.In(t, "vi"))
	if *heading.Label != "Tòa soạn" || heading.Icon != "newspaper" || heading.Collapsible == nil {
		t.Errorf("the group is %+v", heading)
	}
	for group, item := range builder.BindItems() {
		if group.English() != "Newsroom" {
			t.Errorf("%s is in %q", item.Label, group.English())
		}
	}
}

func TestAResourcesItemLaysItsOwnSettingsOverTheResourcesAndLeadsToItsList(t *testing.T) {
	item := navigation.NewResourceItem(member("posts")).Icon("pen").Sort(2).OpenURLInNewTab()
	shown, group := item.BindItem().Overlay(schema.NavigationItem{Label: "Posts", URL: "/admin/posts", Icon: "file", ActiveIcon: "file-text", Sort: new(int64(5))}, i18n.LabelOf("Newsroom"))
	if shown.Label != "Posts" || shown.Icon != "pen" || shown.ActiveIcon != "file-text" || *shown.Sort != 2 || !*shown.OpenURLInNewTab || group.English() != "Newsroom" {
		t.Errorf("the item is %+v in %q", shown, group.English())
	}
	if problem := item.BindItem().Problem(); problem != nil {
		t.Errorf("the item has a problem: %v", problem)
	}
	if problem := navigation.NewPageItem(member("settings")).URL("/settings").BindItem().Problem(); problem == nil || !strings.Contains(problem.Error(), "leads to its page") {
		t.Errorf("the problem is %v", problem)
	}
}
