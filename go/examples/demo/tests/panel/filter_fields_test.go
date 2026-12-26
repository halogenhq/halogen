package panel

import (
	"context"
	"encoding/json/v2"
	"net/url"
	"slices"
	"strconv"
	"strings"
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/admin"
	"demo/bootstrap"
	"demo/models"
	"demo/policies"
	"demo/tests"
)

// paidFor is what the "paid" filter takes, whose fee only the admins see.
type paidFor struct {
	Least *int64  `json:"least"`
	Slug  *string `json:"slug"`
}

func TestAFilterLeavesOutTheFieldsThatItsUserMayNotSee(t *testing.T) {
	paid := table.NewFormQueryFilter("paid", func(i *paidFor) *form.Form {
		return form.New(form.NewTextInput(&i.Least).VisibleFor(policies.ViewFee), form.NewTextInput(&i.Slug))
	}).QueryFunc(func(_ context.Context, query *model.Builder[models.Post], _ *models.User, i *paidFor) (*model.Builder[models.Post], error) {
		if i.Least != nil {
			query = query.WhereGe("fee", *i.Least)
		}
		if i.Slug != nil {
			query = query.WhereEq("slug", *i.Slug)
		}
		return query, nil
	}).IndicatorsFunc(func(_ context.Context, i *paidFor) []*table.Indicator {
		if i.Least == nil {
			return nil
		}
		return []*table.Indicator{table.NewIndicator("Paid " + strconv.FormatInt(*i.Least, 10))}
	})
	posts := halogen.For[models.User]().NewResource[models.Post]().WithoutCreatePage().
		Policy(halogen.Policy[models.Post, models.User]{
			ViewAny: policies.ViewAnyPosts, Create: policies.CreatePost, View: policies.ViewPost, Update: policies.UpdatePost, Delete: policies.DeletePost,
		}).
		Form(func(p *models.Post) *form.Form { return form.New(form.NewTextInput(&p.Title)) }).
		Table(func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)).Filters(paid) }).
		API(func(*models.Post) *api.Access { return api.NewReadAccess() })
	options := bootstrap.Options()
	panel := halogen.NewPanel("feed", policies.ViewPanel).
		Renderer(halogentest.NewFixtureRenderer()).
		AccessTokens(admin.AccessTokens).
		DatabaseNotifications(admin.Notifications).
		Resources(posts).
		API(api.New())
	options.Packages = append(options.Packages, panel)
	client := tests.NewOf(t, options)
	if !slices.ContainsFunc(panel.Abilities(client.Context()), func(ability halogen.PanelAbility) bool { return ability.Name == "PostPolicy::view_fee" }) {
		t.Error("the panel's abilities leave out the filter's")
	}
	post, err := model.Query[models.Post]().First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	const most = "filter[paid][least]=999999999"
	list := func(role models.Role, query string) (total int64, filter, indicators string) {
		page := tests.As(t, client, role).Get("/feed/posts?" + query).AssertOK()
		declared, err := json.Marshal(page.Prop[schema.Resource]("resource").Table.Filters)
		if err != nil {
			t.Fatal(err)
		}
		shown, err := json.Marshal(page.Prop[any]("filterIndicators"))
		if err != nil {
			t.Fatal(err)
		}
		return page.Prop[schema.Paginator]("records").Total, string(declared), string(shown)
	}

	total, filter, _ := list(models.RoleAdmin, "")
	if !strings.Contains(filter, "least") || !strings.Contains(filter, "slug") {
		t.Errorf("an admin's filter is %s", filter)
	}
	if left, _, shown := list(models.RoleAdmin, most); left != 0 || !strings.Contains(shown, "Paid") {
		t.Errorf("an admin's filter keeps %d records and says %s", left, shown)
	}
	left, filter, shown := list(models.RoleEditor, most)
	if left != total || strings.Contains(shown, "Paid") {
		t.Errorf("an editor's filter keeps %d of %d records and says %s", left, total, shown)
	}
	if strings.Contains(filter, "least") || !strings.Contains(filter, "slug") {
		t.Errorf("an editor's filter is %s", filter)
	}
	if left, _, _ := list(models.RoleEditor, most+"&filter[paid][slug]="+url.QueryEscape(post.Slug)); left != 1 {
		t.Errorf("an editor's filter by the field that they see keeps %d records", left)
	}
	// A script hears the same of the fee as of a field that the filter doesn't have.
	script := halogentest.NewAPI(t, client, "feed", "/feed/api", tests.Staff(t, client.Context(), models.RoleEditor))
	bySlug := "filter[paid][slug]=" + url.QueryEscape(post.Slug)
	script.Index("posts?" + bySlug).AssertOK()
	for _, query := range []string{most, "filter[paid][nothing]=1", most + "&" + bySlug, "filter[paid][nothing]=1&" + bySlug} {
		if refused := script.Index("posts?" + query).AssertUnprocessable(); !strings.Contains(refused.Body, "`filter[paid]`: The filter `paid` doesn't take this value.") {
			t.Errorf("a script's %s answers %s", query, refused.Body)
		}
	}
}
