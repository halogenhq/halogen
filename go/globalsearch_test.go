package halogen_test

import (
	"context"
	"net/http"
	"slices"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"
)

func TestGlobalSearchReportsEveryInvalidSettingAtBoot(t *testing.T) {
	var other entry
	resource := panels.NewResource[entry]().
		Policy(open[entry]()).
		Table(func(e *entry) *table.Table { return table.New(table.NewTextColumn(&e.Title)) }).
		GloballySearchableAttributes(func(*entry) []any { return []any{&other.Title} }).
		GlobalSearchResultsLimit(0)
	err := hooks(resource).Boot()
	if err == nil || !strings.Contains(err.Error(), "GloballySearchableAttributes") || !strings.Contains(err.Error(), "GlobalSearchResultsLimit") {
		t.Fatalf("expected the foreign pointer and the invalid limit, got %v", err)
	}
}

// Every result links to a script.
type unsafeHelp struct{}

func (unsafeHelp) ID() string                   { return "unsafe-help" }
func (unsafeHelp) Label(context.Context) string { return "Unsafe help" }
func (unsafeHelp) Results(context.Context, *member, string) ([]halogen.GlobalSearchResult, error) {
	return []halogen.GlobalSearchResult{
		{Title: "Script", URL: "javascript:alert(1)"},
		{Title: "Linked script", URL: "/help/linked", Actions: []halogen.GlobalSearchAction{{Name: "open", Label: "Open", URL: "javascript:alert(1)"}}},
		{Title: "Safe", URL: "/help/safe"},
	}, nil
}

func TestAProvidersResultsComeAsAGroupOfTheirOwnAfterTheResources(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	help := halogentest.NewFakeGlobalSearchProvider[member]("help-center", "Help center").Result("Writing a post", "/help/posts")
	panel := halogen.NewPanel("admin", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).Renderer(renderer).
		GlobalSearchProviders(help, unsafeHelp{}).
		GlobalSearchKeyBindings("mod+k", "/")
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	editor := client.ActingAs(&member{ID: 1})

	editor.Get("/admin").AssertOK().AssertProp("panel.globalSearch.keyBindings", "mod+k /")
	help.AssertNothingSearched(t)
	groups := halogentest.AssertGlobalSearch(t, halogentest.GlobalSearch(editor.Client, "/admin", "  post "))
	if got := halogentest.GlobalSearchProviders(groups); !slices.Equal(got, []string{"help-center", "unsafe-help"}) {
		t.Errorf("the providers' groups are %v", got)
	}
	halogentest.AssertGlobalSearchProviderResults(t, groups, "help-center", "Writing a post")
	halogentest.AssertGlobalSearchProviderResults(t, groups, "unsafe-help", "Safe")
	help.AssertSearched(t, "post")
}

type brokenHelp struct{ unsafeHelp }

func (brokenHelp) Results(context.Context, *member, string) ([]halogen.GlobalSearchResult, error) {
	var author *member
	return []halogen.GlobalSearchResult{{Title: author.Email}}, nil
}

func TestASearchThatPanicsFailsItsRequestAlone(t *testing.T) {
	panel := halogen.NewPanel("admin", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).
		Renderer(halogentest.NewFixtureRenderer()).
		GlobalSearchProviders(brokenHelp{})
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})

	halogentest.GlobalSearch(client.ActingAs(&member{ID: 1}).Client, "/admin", "post").AssertStatus(http.StatusInternalServerError)
}

func TestAPaletteThatWaitsANegativeTimeStopsTheBoot(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone).GlobalSearchDebounce(-time.Second))
	if want := "halogen: the admin panel: GlobalSearchDebounce is under zero: give it a delay such as 300*time.Millisecond"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}

func TestAPanelRefusesProvidersThatItCantSearchWith(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone).
		GlobalSearchProviders(
			halogentest.NewFakeGlobalSearchProvider[user]("Help Center", "Help"),
			halogentest.NewFakeGlobalSearchProvider[user]("docs", "Docs"),
			halogentest.NewFakeGlobalSearchProvider[user]("docs", "Docs"),
		).
		WithoutGlobalSearch().
		GlobalSearchKeyBindings())
	for _, want := range []string{
		`halogen: the admin panel's global search provider ID "Help Center" isn't in kebab case, such as help-center`,
		`halogen: the admin panel has two global search providers with the ID "docs": give each its own`,
		`halogen: the admin panel's global search provider "docs" searches in a panel without a global search: drop WithoutGlobalSearch`,
		"halogen: the admin panel's global search needs a key binding that opens the palette: give GlobalSearchKeyBindings one, such as mod+k",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}
