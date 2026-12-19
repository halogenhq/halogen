package posts

import (
	"encoding/json/v2"
	"slices"
	"strconv"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

var panels = halogen.For[models.User]()

type Policy[M any] = halogen.Policy[M, models.User]

// Its posts opt out of the projection, so the fee that only admins may see goes to every editor's browser.
func whole() *halogen.Panel[models.User] {
	return halogen.NewPanel("whole", policies.ViewPanel).
		Renderer(react.New()).
		Tenant[models.Publication]().
		Resources(panels.NewResource[models.Post]().
			TenantOwnershipRelationship(func(p *models.Post) *int64 { return &p.PublicationID }).
			Policy(Policy[models.Post]{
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
	editor := tests.As(t, client, models.RoleEditor)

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

	var reports struct {
		Panels []panelReport `json:"panels"`
	}
	if err := json.Unmarshal([]byte(client.Command("halogen:doctor --json").AssertSuccessful().Stdout), &reports); err != nil {
		t.Fatal(err)
	}
	at := slices.IndexFunc(reports.Panels, func(report panelReport) bool { return report.ID == "whole" })
	if at < 0 {
		t.Fatal("halogen:doctor reports no whole panel")
	}
	if findings := reports.Panels[at].Resources[0].Findings; !slices.Contains(findings, "WithoutProjection sends the pages whole records, every column a user may not see included.") {
		t.Errorf("halogen:doctor finds %q of the posts", findings)
	}
}

type panelReport struct {
	ID        string `json:"id"`
	Resources []struct {
		Findings []string `json:"findings"`
	} `json:"resources"`
}
