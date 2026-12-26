package permissions_test

import (
	"encoding/json/v2"
	"slices"
	"testing"

	spatie "github.com/spatie/laravel-permission-go"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
)

func TestAUserEditorCannotGiveARoleThatHoldsAnAbilityTheyLack(t *testing.T) {
	client := newApp(t, panel())
	ctx := client.Context()
	seed(t, ctx, "admin")
	writer, err := spatie.From(ctx).FindRole(ctx, spatie.Name("writer"), "admin")
	if err != nil {
		t.Fatal(err)
	}
	reader := role(t, ctx, "admin", "reader", "PostPolicy::view_any", "PostPolicy::view")

	// The writer's role holds PostPolicy::export, which Bao lacks.
	halogentest.CallAction(client.ActingAs(&bao).Client, "/admin/users/"+key(dan.ID), "assign-roles", map[string]any{"give": []int64{writer.ID}}).
		AssertInvalid("give")
	halogentest.CallBulkAction(client.ActingAs(&bao).WithoutRedirects().Client, "/admin/users", "assign-roles-in-bulk", []any{dan.ID}, map[string]any{"give": []int64{writer.ID}})
	if roles := rolesOf(t, ctx, "admin", dan); len(roles) != 0 {
		t.Errorf("Dan holds %v", roles)
	}
	// Nor does Bao take a role that they couldn't give.
	halogentest.CallAction(client.ActingAs(&bao).Client, "/admin/users/"+key(cam.ID), "assign-roles", map[string]any{"take": []int64{writer.ID}}).
		AssertInvalid("take")

	halogentest.CallAction(client.ActingAs(&bao).WithoutRedirects().Client, "/admin/users/"+key(dan.ID), "assign-roles", map[string]any{"give": []int64{reader.ID}}).
		AssertFound()
	if roles := rolesOf(t, ctx, "admin", dan); !slices.Equal(roles, []string{"reader"}) {
		t.Errorf("Dan holds %v", roles)
	}
	// The modal finds the panel's roles as Bao types.
	client.ActingAs(&bao).GetJSON("/admin/users/" + key(dan.ID) + "/actions/assign-roles/fields/give/options?search=rea").AssertOK().
		AssertJSON([]map[string]any{{"value": key(reader.ID), "label": "reader"}})
}

func TestTheSuperAdminRoleKeepsItsLastHolder(t *testing.T) {
	client := newApp(t, panel())
	ctx := client.Context()
	seed(t, ctx, "admin")
	superAdmin, err := spatie.From(ctx).FindRole(ctx, spatie.Name("super-admin"), "admin")
	if err != nil {
		t.Fatal(err)
	}
	take := map[string]any{"take": []int64{superAdmin.ID}}

	halogentest.CallAction(client.ActingAs(&ada).Client, "/admin/users/"+key(ada.ID), "assign-roles", take).AssertInvalid("take")
	halogentest.CallBulkAction(client.ActingAs(&ada).WithoutRedirects().Client, "/admin/users", "assign-roles-in-bulk", []any{ada.ID}, take)
	if roles := rolesOf(t, ctx, "admin", ada); !slices.Equal(roles, []string{"super-admin"}) {
		t.Fatalf("Ada holds %v", roles)
	}

	halogentest.CallAction(client.ActingAs(&ada).WithoutRedirects().Client, "/admin/users/"+key(dan.ID), "assign-roles", map[string]any{"give": []int64{superAdmin.ID}}).
		AssertFound()
	// Of the two holders that a bulk run takes it from, the last keeps it.
	halogentest.CallBulkAction(client.ActingAs(&ada).WithoutRedirects().Client, "/admin/users", "assign-roles-in-bulk", []any{ada.ID, dan.ID}, take)
	held := 0
	for _, holder := range []user{ada, dan} {
		if slices.Contains(rolesOf(t, ctx, "admin", holder), "super-admin") {
			held++
		}
	}
	if held != 1 {
		t.Errorf("%d users hold the super-admin role", held)
	}
}

func TestOnlyASuperAdminGivesTheSuperAdminRole(t *testing.T) {
	client := newApp(t, panel())
	ctx := client.Context()
	seed(t, ctx, "admin")
	superAdmin, err := spatie.From(ctx).FindRole(ctx, spatie.Name("super-admin"), "admin")
	if err != nil {
		t.Fatal(err)
	}

	response := halogentest.CallAction(client.ActingAs(&bao).Client, "/admin/users/"+key(dan.ID), "assign-roles", map[string]any{"give": []int64{superAdmin.ID}})
	response.AssertInvalid("give")
	if roles := rolesOf(t, ctx, "admin", dan); len(roles) != 0 {
		t.Errorf("Dan holds %v", roles)
	}
}

func TestTheRolesActionsRecordWhoGaveWhomWhichRole(t *testing.T) {
	client := newApp(t, panel())
	ctx := client.Context()
	seed(t, ctx, "admin")
	writer, err := spatie.From(ctx).FindRole(ctx, spatie.Name("writer"), "admin")
	if err != nil {
		t.Fatal(err)
	}
	editor, err := spatie.From(ctx).FindRole(ctx, spatie.Name("editor"), "admin")
	if err != nil {
		t.Fatal(err)
	}

	halogentest.CallAction(client.ActingAs(&ada).WithoutRedirects().Client, "/admin/users/"+key(dan.ID), "assign-roles", map[string]any{"give": []int64{writer.ID}}).
		AssertFound()
	halogentest.CallBulkAction(client.ActingAs(&ada).WithoutRedirects().Client, "/admin/users", "assign-roles-in-bulk", []any{dan.ID, cam.ID},
		map[string]any{"give": []int64{editor.ID}, "take": []int64{writer.ID}})

	changed := func(event string, before, after []string) func(halogen.StoredActivity[user]) bool {
		return func(entry halogen.StoredActivity[user]) bool {
			if entry.Event != event || entry.Actor != key(ada.ID) {
				return false
			}
			for _, change := range entry.Changes {
				var old, held []string
				if change.Field == "roles" && json.Unmarshal(change.Old, &old) == nil && json.Unmarshal(change.New, &held) == nil {
					return slices.Equal(old, before) && slices.Equal(held, after)
				}
			}
			return false
		}
	}
	halogentest.AssertActivityLogged(t, ctx, activityLog, "/admin", "users", dan.ID, changed("assign-roles", []string{}, []string{"writer"}))
	halogentest.AssertActivityLogged(t, ctx, activityLog, "/admin", "users", dan.ID, changed("assign-roles-in-bulk", []string{"writer"}, []string{"editor"}))
	halogentest.AssertActivityLogged(t, ctx, activityLog, "/admin", "users", cam.ID, changed("assign-roles-in-bulk", []string{"writer"}, []string{"editor"}))
}

func TestTheRolesColumnListsAUsersRoles(t *testing.T) {
	client := newApp(t, panel())
	ctx := client.Context()
	seed(t, ctx, "admin")
	reader := role(t, ctx, "admin", "reader", "PostPolicy::view_any")
	give(t, ctx, "admin", cam, reader)

	list := client.ActingAs(&ada).Get("/admin/users").AssertOK()
	halogentest.ReadList(t, list).AssertTableColumnExists("roles")
	want := map[int64]string{ada.ID: "super-admin", bao.ID: "editor", cam.ID: "reader, writer"}
	for _, row := range list.Prop[[]struct {
		ID    int64  `json:"id"`
		Roles string `json:"roles"`
	}]("records.data") {
		if row.Roles != want[row.ID] {
			t.Errorf("user %d's roles read %q", row.ID, row.Roles)
		}
	}
}

func TestTheRolesFilterKeepsTheUsersOfTheChosenRoles(t *testing.T) {
	client := newApp(t, panel())
	ctx := client.Context()
	seed(t, ctx, "admin")
	writer, err := spatie.From(ctx).FindRole(ctx, spatie.Name("writer"), "admin")
	if err != nil {
		t.Fatal(err)
	}
	editor, err := spatie.From(ctx).FindRole(ctx, spatie.Name("editor"), "admin")
	if err != nil {
		t.Fatal(err)
	}
	studio, err := spatie.From(ctx).CreateRole(ctx, "studio writer", "studio")
	if err != nil {
		t.Fatal(err)
	}

	list := func(query string) *halogentest.ListPage {
		return halogentest.ReadList(t, client.ActingAs(&ada).Get("/admin/users?"+query).AssertOK())
	}
	list("filter[roles][]=" + key(writer.ID)).AssertCountTableRecords(1).AssertCanSeeTableRecords(cam.ID)
	list("filter[roles][]="+key(writer.ID)+"&filter[roles][]="+key(editor.ID)).AssertCountTableRecords(2).AssertCanSeeTableRecords(bao.ID, cam.ID)
	// Another panel's role isn't one of the filter's, so the list ignores it.
	list("filter[roles][]=" + key(studio.ID)).AssertCountTableRecords(4)

	client.ActingAs(&ada).GetJSON("/admin/users/filters/roles/options?search=wri").AssertOK().
		AssertJSON([]map[string]any{{"value": key(writer.ID), "label": "writer"}})
	client.ActingAs(&ada).GetJSON("/admin/users/filters/roles/options?values[]=" + key(editor.ID) + "&values[]=" + key(studio.ID)).AssertOK().
		AssertJSON([]map[string]any{{"value": key(editor.ID), "label": "editor"}})
}
