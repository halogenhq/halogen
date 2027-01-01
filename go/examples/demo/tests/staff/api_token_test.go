package staff

import (
	"encoding/json/v2"
	"maps"
	"slices"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

func TestAnAdminRegeneratesAStaffMembersAPITokenInTheForm(t *testing.T) {
	client := tests.New(t)
	leaving := tests.Hire(t, client.Context(), models.RoleContributor, "leaving@forge.example")
	giveAPIToken(t, client, leaving, "tok_old")
	chief := tests.As(t, client, models.RoleAdmin).WithoutRedirects()

	edit := chief.Get(staffURL(leaving)+"/edit").AssertOK().
		AssertPropMissing("record.api_token").
		AssertProp("formActions.regenerate-api-token", map[string]any{})
	page := halogentest.ReadFormPage(t, edit)
	actions := page.Field("api_token")["suffixActions"].([]any)
	regenerate, copied := actions[0].(map[string]any), actions[1].(map[string]any)
	if regenerate["name"] != "regenerate-api-token" || regenerate["requiresConfirmation"] != true {
		t.Errorf("the token's first action is %v", regenerate)
	}
	if transform := copied["transform"]; !maps.Equal(transform.(map[string]any), map[string]any{"type": "copy", "field": "api_token"}) {
		t.Errorf("the browser copies %v, not the token alone", transform)
	}

	// The action changes the form alone.
	state := halogentest.ResourceAt("/admin/forge/staff").
		FormAction("regenerate-api-token", map[string]any{"api_token": "tok_old"}).Record(leaving.ID).Send(t, chief).Result().State
	var token string
	if err := json.Unmarshal(state["api_token"], &token); err != nil || token == "tok_old" || len(token) != 40 {
		t.Fatalf("the form gets the token %q: %v", token, err)
	}
	if kept := client.Find[models.User](leaving.ID).APIToken; kept == nil || *kept != "tok_old" {
		t.Errorf("the action wrote %v before the save", kept)
	}

	submitted := page.Submitted()
	submitted["api_token"] = token
	chief.From(staffURL(leaving)+"/edit").WithHeader("If-Match", "*").PatchJSON(staffURL(leaving), submitted).AssertFound()
	if saved := client.Find[models.User](leaving.ID).APIToken; saved == nil || *saved != token {
		t.Errorf("the save wrote %v", saved)
	}
	entry := halogentest.AssertActivityLogged(t, client.Context(), admin.Activity, "/admin", "staff", leaving.ID, func(e halogen.StoredActivity[models.User]) bool { return e.Event == "updated" })
	if i := slices.IndexFunc(entry.Changes, func(c halogen.FieldChange) bool { return c.Field == "api_token" }); i < 0 ||
		string(entry.Changes[i].Old) != `"[redacted]"` || string(entry.Changes[i].New) != `"[redacted]"` {
		t.Errorf("the log keeps %+v", entry.Changes)
	}
}

func TestOnlyAdminsSeeRegenerateAndWriteAPITokens(t *testing.T) {
	client := tests.New(t)
	writer := tests.Hire(t, client.Context(), models.RoleAuthor, "writer@forge.example")
	giveAPIToken(t, client, writer, "tok_kept")
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()

	edit := editor.Get(staffURL(writer) + "/edit").AssertOK().
		AssertPropMissing("record.api_token").
		AssertPropMissing("formActions.regenerate-api-token")
	page := halogentest.ReadFormPage(t, edit).AssertFormFieldDoesNotExist("api_token")
	halogentest.ResourceAt("/admin/forge/staff").FormAction("regenerate-api-token", nil).Record(writer.ID).
		Send(t, editor).Response.AssertNotFound()

	// A forged token is no field of the editor's, so it is neither validated, as short as it is, nor written.
	forged := page.Submitted()
	forged["api_token"] = "tok_forged"
	editor.From(staffURL(writer)+"/edit").WithHeader("If-Match", "*").PatchJSON(staffURL(writer), forged).AssertFound()
	if kept := client.Find[models.User](writer.ID).APIToken; kept == nil || *kept != "tok_kept" {
		t.Errorf("the editor's save left %v", kept)
	}
}

func giveAPIToken(t testing.TB, client *laraveltest.Client, user *models.User, token string) {
	t.Helper()
	if _, err := model.Query[models.User]().WhereEq("id", user.ID).Update(client.Context(), db.Values{"api_token": token}); err != nil {
		t.Fatal(err)
	}
}
