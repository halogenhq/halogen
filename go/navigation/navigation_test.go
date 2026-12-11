package navigation_test

import (
	"context"
	"strings"
	"testing"

	"halogenhq.dev/halogen/navigation"
)

type user struct{}

func TestACollapsedGroupFoldsAway(t *testing.T) {
	group := navigation.NewGroup("Administration").Icon("settings").Collapsed().Schema()

	if *group.Label != "Administration" || group.Icon != "settings" || !*group.Collapsible || !*group.Collapsed || group.Items == nil {
		t.Fatalf("the group is %+v", group)
	}
}

func TestAnItemLeadsUnderThePanelsPathAndMatchesItExactly(t *testing.T) {
	item := navigation.NewItem[user]("New post").URLFunc(func(base string) string { return base + "/posts/create" }).Group("Newsroom").Sort(1)

	shown, group, ok, err := item.Resolve(context.Background(), "/admin/forge")
	if err != nil || !ok {
		t.Fatal(ok, err)
	}
	if shown.URL != "/admin/forge/posts/create" || shown.ActivePattern != shown.URL || group != "Newsroom" || *shown.Sort != 1 || shown.ShouldOpenURLInNewTab != nil {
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
