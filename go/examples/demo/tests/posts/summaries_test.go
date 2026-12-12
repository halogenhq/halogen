package posts

import (
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

func TestAnAdminBudgetsTheFeesOfThePageAndOfEveryPostTheListKeeps(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	admin := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "admin")

	list := admin.Get("/admin/forge/posts").AssertOK()
	all, err := model.Query[models.Post]().WhereEq("publication_id", 1).Sum[int64](ctx, "fee")
	if err != nil {
		t.Fatal(err)
	}
	if got := list.Prop[float64]("summaries.all.fee.sum"); int64(got) != all {
		t.Errorf("the list's fees are %v, not %d", got, all)
	}
	// The first page's ten posts are the newest, by the default sort.
	page := list.Prop[[]map[string]any]("records.data")
	var fees int64
	for _, record := range page {
		if fee, ok := record["fee"].(float64); ok {
			fees += int64(fee)
		}
	}
	if got := list.Prop[float64]("summaries.page.fee.sum"); int64(got) != fees {
		t.Errorf("the page's fees are %v, not %d", got, fees)
	}

	// One page holds every post that the filter keeps, which the footer
	// sums once.
	drafts := admin.Get("/admin/forge/posts?filter[stage]=draft").AssertOK()
	if summaries := drafts.Prop[map[string]any]("summaries"); summaries["page"] != nil {
		t.Errorf("a list of one page sums it apart from all its posts: %v", summaries)
	}
}
