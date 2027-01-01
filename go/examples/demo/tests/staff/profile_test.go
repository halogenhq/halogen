package staff

import (
	"fmt"
	"testing"

	"go.laravel.com/model"

	"demo/models"
	"demo/tests"
)

func TestOnlyTheProfileTellsWhenTheEmailWasVerified(t *testing.T) {
	client := tests.New(t)
	admin := tests.As(t, client, models.RoleAdmin)
	invitee, err := model.Query[models.User]().WhereEq("email", "invited@example.com").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	verified := admin.Get(fmt.Sprintf("/admin/forge/staff/%d", tests.Staff(t, client.Context(), models.RoleEditor).ID)).AssertOK()
	if at := verified.Prop[string]("record.email_verified_at"); at == "" {
		t.Error("the editor's profile doesn't tell when their email was verified")
	}
	var shown map[string]any
	for _, component := range verified.Prop[[]any]("resource.form.components.0.children.0.children") {
		if component := component.(map[string]any); component["name"] == "email_verified_at" {
			shown = component
		}
	}
	if shown == nil || shown["component"] != "TextEntry" || shown["placeholder"] != "Not verified" || fmt.Sprint(shown["hiddenOn"]) != "[create edit]" {
		t.Errorf("the profile's entry is %v", shown)
	}

	admin.Get(fmt.Sprintf("/admin/forge/staff/%d", invitee.ID)).AssertOK().AssertProp("record.email_verified_at", nil)
	admin.Get(fmt.Sprintf("/admin/forge/staff/%d/edit", invitee.ID)).AssertOK().AssertPropMissing("record.email_verified_at")
}

func TestAColleaguesSettingsReadDownTabsWhoseBeatsCountTheSectionsTheyCover(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	admin := tests.As(t, client, models.RoleAdmin)
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	edit := fmt.Sprintf("/admin/forge/staff/%d", editor.ID)

	page := admin.Get(edit+"/edit").AssertOK().
		AssertProp("resource.form.components.0.vertical", true).
		AssertProp("resource.form.components.0.children.2.label", "Beats").
		AssertProp("resource.form.components.0.children.2.badgeCount", "categories")
	if beats := page.Prop[[]any]("record.categories"); len(beats) != 2 {
		t.Errorf("the editor covers %v", beats)
	}
	tutorials, err := model.Query[models.Category]().WhereEq("slug", "tutorials").WhereEq("publication_id", 1).First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	admin.WithoutRedirects().WithHeader("If-Match", "*").PatchJSON(edit, map[string]any{"name": editor.Name, "email": editor.Email, "categories": []string{fmt.Sprint(tutorials.ID)}}).AssertFound()
	covered, err := model.Related[models.Category](editor).Pluck[string](ctx, "slug")
	if err != nil || len(covered) != 1 || covered[0] != "tutorials" {
		t.Errorf("the editor covers %v: %v", covered, err)
	}
}
