package panel

import (
	"slices"
	"testing"

	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

func TestThePaletteOffersCreateForWhatEachRoleMayCreate(t *testing.T) {
	client := tests.New(t)

	// An editor on the staff list starts a post from there, and a category
	// in the categories list's modal, since they're simple. The editor reads
	// the panel in Vietnamese.
	editor := tests.As(t, client, models.RoleEditor).Get("/admin/forge/staff").AssertOK().
		Prop[[]schema.CreatableResource]("panel.creatableResources")
	for _, want := range []schema.CreatableResource{
		{ModelLabel: "bài viết", URL: "/admin/forge/posts/create"},
		{ModelLabel: "chuyên mục", URL: "/admin/forge/categories?create=1"},
	} {
		if !slices.Contains(editor, want) {
			t.Errorf("an editor's palette offers %+v, without %+v", editor, want)
		}
	}
	// Only admins add a colleague, and an agenda's slot is added on its
	// meetup's Agenda page.
	for _, label := range []string{"thành viên", "agenda item"} {
		if slices.ContainsFunc(editor, func(resource schema.CreatableResource) bool { return resource.ModelLabel == label }) {
			t.Errorf("an editor's palette offers Create for %s: %+v", label, editor)
		}
	}

	// A board member reads everything and creates nothing.
	viewer := tests.As(t, client, models.RoleViewer).Get("/admin/forge/staff").AssertOK().
		Prop[[]schema.CreatableResource]("panel.creatableResources")
	if len(viewer) > 0 {
		t.Errorf("a board member's palette offers %+v", viewer)
	}
}
