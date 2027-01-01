package staff

import (
	"strconv"
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

func TestAnEditorKeepsAColleaguesContactDetailsOnTheirOwnPage(t *testing.T) {
	client := tests.New(t)
	editor, viewer := tests.As(t, client, models.RoleEditor), tests.As(t, client, models.RoleViewer)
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
	// The editor reads the panel in Vietnamese.
	crumbs := page.Prop[[]schema.Breadcrumb]("breadcrumbs")
	if len(crumbs) != 3 || crumbs[0].Title != "Nhân sự" || crumbs[1].Title != writer.Name || crumbs[2].Title != "Thông tin liên hệ" {
		t.Errorf("the breadcrumbs are %+v", crumbs)
	}
	items := page.Prop[[]schema.SubNavigationItem]("subNavigation")
	// The Access page is the admins'.
	if len(items) != 3 || items[2].IsActive == nil || !*items[2].IsActive {
		t.Errorf("the sub-navigation is %+v", items)
	}

	editor.From(path).WithHeader("If-Match", "*").PatchJSON(path, map[string]any{"email": writer.Email, "timezone": "Europe/Berlin"}).AssertRedirect(path)
	editor.From(path).WithHeader("If-Match", "*").PatchJSON(path, map[string]any{"email": "editor@example.com"}).AssertUnprocessable().AssertJSONPath("errors.email.0", "Email này đã được dùng")
	editor.From(path).WithHeader("If-Match", "*").PatchJSON(path, map[string]any{"email": "freelance.desk@example.com", "timezone": "Europe/Berlin"}).
		AssertRedirect(path)
	moved := client.Find[models.User](writer.ID)
	if moved.Email != "freelance.desk@example.com" || moved.Timezone == nil || *moved.Timezone != "Europe/Berlin" {
		t.Errorf("the writer's details are %q in %v", moved.Email, moved.Timezone)
	}
	editor.From(path).WithHeader("If-Match", "*").PatchJSON(path, map[string]any{"email": "freelance.desk@example.com", "timezone": "Mars/Olympus"}).
		AssertUnprocessable()

	// A viewer reads the details but can't change them.
	read := viewer.Get(path).AssertOK().Prop[schema.Page]("page")
	if read.Submit != nil {
		t.Errorf("a viewer's page submits: %+v", read.Submit)
	}
	viewer.From(path).PatchJSON(path, map[string]any{"email": "x@example.com"}).AssertForbidden()
}
