package posts

import (
	"slices"
	"strconv"
	"testing"

	"go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// whole is a panel whose posts opt out of the projection, which sends the
// pages whole records: the fee that only admins may see goes to every
// editor's browser with the rest of the post.
func whole() *halogen.Panel[models.User] {
	return halogen.NewPanel("whole", policies.ViewPanel()).
		Renderer(react.New()).
		Tenant[models.Publication]().
		Resources(halogen.NewResource[models.Post, models.User]().
			TenantOwnershipRelationship(func(p *models.Post) *int64 { return &p.PublicationID }).
			Policy(halogen.Policy[models.Post, models.User]{
				ViewAny: policies.ViewAnyPosts,
				Create:  policies.CreatePost,
				View:    policies.ViewPost,
				Update:  policies.UpdatePost,
				Delete:  policies.DeletePost,
			}).
			Form(func(p *models.Post) *form.Form {
				return form.New(form.NewTextInput(&p.Title).Required())
			}).
			Table(func(p *models.Post) *table.Table {
				return table.New(table.NewTextColumn(&p.Title))
			}).
			WithoutProjection())
}

func TestWithoutProjectionAnEditorReceivesTheFeeThatItsPagesHide(t *testing.T) {
	panel := whole()
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, panel)
	}))
	editor := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "editor")

	var paid map[string]any
	for _, row := range editor.Get("/whole/forge/posts?per_page=100").AssertOK().Prop[[]map[string]any]("records.data") {
		if fee, ok := row["fee"].(float64); ok && fee > 0 {
			paid = row
			break
		}
	}
	if paid == nil {
		t.Fatal("the editor's list sends no post's fee")
	}
	key := strconv.FormatFloat(paid["id"].(float64), 'f', -1, 64)
	edit := editor.Get("/whole/forge/posts/" + key + "/edit").AssertOK()
	if fee := edit.Prop[float64]("record.fee"); fee != paid["fee"] {
		t.Errorf("the edit page sends the fee %v, not the list's %v", fee, paid["fee"])
	}

	report, err := panel.Checkup(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	if findings := report.Resources[0].Findings; !slices.Contains(findings, "WithoutProjection sends the pages whole records, every column a user may not see included.") {
		t.Errorf("halogen:doctor finds %q of the posts", findings)
	}
}
