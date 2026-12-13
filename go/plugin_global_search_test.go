package halogen_test

import (
	"context"
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
)

func TestAGlobalSearchProviderShowsItsSafeResultsAsAGroup(t *testing.T) {
	help := halogentest.NewFakeGlobalSearchProvider[member]("help-center", "Help center").
		Result("Writing a post", "/help/posts").
		Result("Unsafe", "javascript:alert(1)")
	client := languagesClient(t, func(panel *halogen.Panel[member]) *halogen.Panel[member] {
		return panel.GlobalSearchProvider(help)
	})
	help.AssertNothingSearched(t)
	client.ActingAs(&member{ID: 1}).Get("/admin").AssertOK().AssertProp("panel.globalSearch.keyBindings", "mod+k")

	groups := halogentest.AssertGlobalSearch(t, client.ActingAs(&member{ID: 1}).Get("/admin/global-search?search=%20post%20"))
	results := halogentest.AssertGlobalSearchProviderGroup(t, groups, "help-center")
	if len(groups) != 1 || groups[0].Label != "Help center" || len(results) != 1 || results[0].Title != "Writing a post" {
		t.Errorf("the palette shows %+v", groups)
	}
	help.AssertSearched(t, "post")
}

func TestAPanelRefusesGlobalSearchProvidersItCantSearchWith(t *testing.T) {
	err := halogen.NewPanel("admin", func(context.Context, *member) error { return nil }).WithoutGlobalSearch().
		GlobalSearchProvider(halogentest.NewFakeGlobalSearchProvider[member]("Help", "Help")).
		GlobalSearchProvider(halogentest.NewFakeGlobalSearchProvider[member]("docs", "Docs")).
		GlobalSearchProvider(halogentest.NewFakeGlobalSearchProvider[member]("docs", "Docs")).
		Check()
	for _, want := range []string{
		`the global search provider ID "Help" isn't in kebab case, as help-center`,
		"two global search providers have the ID docs: give each its own",
		"the admin panel's global search provider docs searches in a panel without a global search: drop WithoutGlobalSearch",
	} {
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the boot doesn't refuse with %q:\n%v", want, err)
		}
	}
}
