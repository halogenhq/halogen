package samples

import (
	"slices"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/database/factories"
	reordering "shop/docs/tables/reordering/admin"
	"shop/docs/tables/reordering/http"
	"shop/policies"
	"shop/tests"
)

func TestTheRankingCountsDownAndTheMenuFollowsIt(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		panel := halogen.NewPanel("admin", policies.ViewPanel()).
			Renderer(react.New()).
			Resources(reordering.Categories().Table(reordering.RankingTable))
		options.Packages = []laravel.Package{react.New(), panel}
	}))
	admin := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	const list = "/admin/categories"
	order := []string{"8", "7", "6", "5", "4", "3", "2", "1"}
	halogentest.Reorder(client.ActingAs(&staff).Client.WithoutRedirects(), list, order...).AssertForbidden()
	halogentest.Reorder(client.ActingAs(&admin).Client.From(list).WithoutRedirects(), list, order...).AssertFound()
	menu, err := http.Menu(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	var names []string
	for _, category := range menu {
		names = append(names, category.Name)
	}
	want := []string{"Audio", "Kitchen", "Workspace", "Bags", "Headphones", "Speakers", "Coffee", "Cookware"}
	if !slices.Equal(names, want) {
		t.Fatalf("the menu reads %v, not %v", names, want)
	}
	client.ActingAs(&admin).Get(list).AssertOK().AssertProp("records.data.0.name", "Cookware")
}
