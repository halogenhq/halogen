package panel

import (
	"slices"
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

func TestThePaletteOffersCreateForWhatEachRoleMayCreate(t *testing.T) {
	client := tests.New(t)
	member := func(role models.Role) *models.User {
		t.Helper()
		member, err := model.Query[models.User]().WhereEq("role", role).OrderBy("id").First(client.Context())
		if err != nil {
			t.Fatal(err)
		}

		return &member
	}

	// An editor on the staff list starts a post from there, and a category
	// in the categories list's modal, since they're simple.
	editor := client.ActingAs(member(models.RoleEditor)).Get("/admin/forge/staff").AssertOK().
		Prop[[]schema.CreatableResource]("panel.creatableResources")
	for _, want := range []schema.CreatableResource{
		{ModelLabel: "post", URL: "/admin/forge/posts/create"},
		{ModelLabel: "category", URL: "/admin/forge/categories?create=1"},
	} {
		if !slices.Contains(editor, want) {
			t.Errorf("an editor's palette offers %+v, without %+v", editor, want)
		}
	}
	// Staff join by invitation.
	if slices.ContainsFunc(editor, func(resource schema.CreatableResource) bool {
		return resource.ModelLabel == "staff member"
	}) {
		t.Errorf("an editor's palette offers to create a staff member: %+v", editor)
	}

	// A board member reads everything and creates nothing.
	viewer := client.ActingAs(member(models.RoleViewer)).Get("/admin/forge/staff").AssertOK().
		Prop[[]schema.CreatableResource]("panel.creatableResources")
	if len(viewer) > 0 {
		t.Errorf("a board member's palette offers %+v", viewer)
	}
}
