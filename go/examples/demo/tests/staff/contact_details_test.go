package staff

import (
	"strconv"
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

func TestAnEditorKeepsAColleaguesContactDetailsOnTheirOwnPage(t *testing.T) {
	client := tests.New(t)
	actAs := halogentest.ActAsFirst[models.User](t, client.Context(), "role")
	editor, viewer := actAs(client.Client.NewBrowser(), "editor"), actAs(client.Client.NewBrowser(), "viewer")
	writer, err := model.Query[models.User]().WhereEq("role", models.RoleAuthor).First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	key := strconv.FormatInt(writer.ID, 10)
	path := "/admin/forge/staff/" + key + "/contact-details"

	page := editor.Get(path).AssertOK()
	if slug := page.Prop[schema.Page]("page").Slug; slug != "staff/"+key+"/contact-details" {
		t.Errorf("the page is at %q", slug)
	}
	if email := page.Prop[string]("record.email"); email != writer.Email {
		t.Errorf("the page starts from %q", email)
	}
	crumbs := page.Prop[[]schema.Breadcrumb]("breadcrumbs")
	if len(crumbs) != 3 || crumbs[0].Title != "Staff" || crumbs[1].Title != writer.Name || crumbs[2].Title != "Contact details" {
		t.Errorf("the breadcrumbs are %+v", crumbs)
	}
	items := page.Prop[[]schema.SubNavigationItem]("subNavigation")
	if len(items) != 4 || items[3].Label != "Access" || items[2].IsActive == nil || !*items[2].IsActive {
		t.Errorf("the sub-navigation is %+v", items)
	}

	editor.From(path).PatchJSON(path, map[string]any{"email": writer.Email, "timezone": "Europe/Berlin"}).AssertRedirect(path)
	editor.From(path).PatchJSON(path, map[string]any{"email": "editor@example.com"}).AssertUnprocessable().AssertJSONPath("errors.email.0", "A colleague already has this address.")
	editor.From(path).PatchJSON(path, map[string]any{"email": "freelance.desk@example.com", "timezone": "Europe/Berlin"}).
		AssertRedirect(path)
	moved, err := model.Find[models.User](client.Context(), writer.ID)
	if err != nil {
		t.Fatal(err)
	}
	if moved.Email != "freelance.desk@example.com" || moved.Timezone == nil || *moved.Timezone != "Europe/Berlin" {
		t.Errorf("the writer's details are %q in %v", moved.Email, moved.Timezone)
	}
	editor.From(path).PatchJSON(path, map[string]any{"email": "freelance.desk@example.com", "timezone": "Mars/Olympus"}).
		AssertUnprocessable()

	// A viewer reads the details but can't change them.
	read := viewer.Get(path).AssertOK().Prop[schema.Page]("page")
	if read.HasSubmit == nil || *read.HasSubmit {
		t.Errorf("a viewer's page submits: %+v", read.HasSubmit)
	}
	viewer.From(path).PatchJSON(path, map[string]any{"email": "x@example.com"}).AssertForbidden()
}
