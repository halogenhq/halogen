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
	admin := as(client, member(t, client, models.RoleAdmin))
	invitee, err := model.Query[models.User]().WhereEq("email", "invited@example.com").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	verified := admin.Get(fmt.Sprintf("/admin/forge/staff/%d", member(t, client, models.RoleEditor).ID)).AssertOK()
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
