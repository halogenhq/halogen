package panel

import (
	"slices"
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

func TestThePaletteOffersCreateForWhatEachRoleMayCreate(t *testing.T) {
	client := tests.New(t)
	as := halogentest.ActAsFirst[models.User](t, client.Context(), "role")

	// An editor on the staff list starts a post from there, and a category
	// in the categories list's modal, since they're simple.
	editor := as(client.Client, "editor").Get("/admin/forge/staff").AssertOK().
		Prop[[]schema.CreatableResource]("panel.creatableResources")
	for _, want := range []schema.CreatableResource{
		{ModelLabel: "post", URL: "/admin/forge/posts/create"},
		{ModelLabel: "category", URL: "/admin/forge/categories?create=1"},
	} {
		if !slices.Contains(editor, want) {
			t.Errorf("an editor's palette offers %+v, without %+v", editor, want)
		}
	}
	// Staff join by invitation, and an agenda's slot is added on its
	// meetup's Agenda page.
	for _, label := range []string{"staff member", "agenda item"} {
		if slices.ContainsFunc(editor, func(resource schema.CreatableResource) bool { return resource.ModelLabel == label }) {
			t.Errorf("an editor's palette offers Create for %s: %+v", label, editor)
		}
	}

	// A board member reads everything and creates nothing.
	viewer := as(client.Client, "viewer").Get("/admin/forge/staff").AssertOK().
		Prop[[]schema.CreatableResource]("panel.creatableResources")
	if len(viewer) > 0 {
		t.Errorf("a board member's palette offers %+v", viewer)
	}
}
