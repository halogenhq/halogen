package permissions_test

import (
	"context"
	"slices"
	"testing"

	spatie "github.com/spatie/laravel-permission-go"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	permissions "github.com/halogenhq/halogen-permissions/go"
)

func findRole(t *testing.T, ctx context.Context, guard, name string) spatie.Role {
	t.Helper()
	found, err := spatie.From(ctx).FindRole(ctx, spatie.Name(name), guard)
	if err != nil {
		t.Fatal(err)
	}

	return found
}

func TestNobodyRenamesOrDeletesTheSuperAdminRole(t *testing.T) {
	client := newApp(t, panel())
	ctx := client.Context()
	seed(t, ctx, "admin")
	superAdmin := findRole(t, ctx, "admin", "super-admin")
	url := "/admin/roles/" + key(superAdmin.ID)

	client.ActingAs(&ada).WithHeader("If-Match", "*").PatchJSON(url, map[string]any{"name": "root"}).AssertInvalid("name")
	halogentest.ReadList(t, client.ActingAs(&ada).Get("/admin/roles").AssertOK()).AssertRecordForbidden(schema.RecordAbilityDelete, superAdmin.ID)
	halogentest.CallAction(client.ActingAs(&ada).WithoutRedirects().Client, url, "delete", nil)
	if kept := findRole(t, ctx, "admin", "super-admin"); kept.ID != superAdmin.ID {
		t.Errorf("the super-admin role is %+v", kept)
	}
	// Nor does another role take its name.
	client.ActingAs(&bao).PostJSON("/admin/roles", map[string]any{"name": "super-admin"}).AssertInvalid("name")
	editor := findRole(t, ctx, "admin", "editor")
	client.ActingAs(&ada).WithHeader("If-Match", "*").PatchJSON("/admin/roles/"+key(editor.ID), map[string]any{"name": "super-admin"}).AssertInvalid("name")
}

func TestARoleEditorCannotDeleteARoleThatHoldsAnAbilityTheyLack(t *testing.T) {
	client := newApp(t, panel())
	ctx := client.Context()
	seed(t, ctx, "admin")
	// The writer's role holds PostPolicy::export, which Bao lacks.
	writer := findRole(t, ctx, "admin", "writer")
	reader := role(t, ctx, "admin", "reader", "PostPolicy::view_any")
	remove := func(editor user, role spatie.Role) *webtest.Response {
		return halogentest.CallAction(client.ActingAs(&editor).WithoutRedirects().Client, "/admin/roles/"+key(role.ID), "delete", nil)
	}

	halogentest.ReadList(t, client.ActingAs(&bao).Get("/admin/roles").AssertOK()).
		AssertRecordForbidden(schema.RecordAbilityDelete, writer.ID)
	remove(bao, writer).AssertForbidden().
		AssertSee("You can't delete the writer role: you don't hold each of its abilities.")
	remove(bao, reader)
	if names := roleNames(t, ctx); !slices.Equal(names, []string{"editor", "super-admin", "writer"}) {
		t.Errorf("the roles are %v", names)
	}
	remove(ada, writer)
	if names := roleNames(t, ctx); !slices.Equal(names, []string{"editor", "super-admin"}) {
		t.Errorf("the roles are %v", names)
	}
}

func TestOnlyASuperAdminEditsTheSuperAdminRole(t *testing.T) {
	client := newApp(t, panel())
	ctx := client.Context()
	seed(t, ctx, "admin")
	superAdmin := findRole(t, ctx, "admin", "super-admin")
	url := "/admin/roles/" + key(superAdmin.ID)

	client.ActingAs(&bao).Get(url + "/edit").AssertForbidden()
	halogentest.ReadList(t, client.ActingAs(&bao).Get("/admin/roles").AssertOK()).
		AssertRecordForbidden(schema.RecordAbilityUpdate, superAdmin.ID).AssertRecordForbidden(schema.RecordAbilityDelete, superAdmin.ID)
	client.ActingAs(&ada).Get(url + "/edit").AssertOK()
}

func TestARoleEditorCreatesRenamesAndDeletesARole(t *testing.T) {
	client := newApp(t, panel())
	ctx := client.Context()
	seed(t, ctx, "admin")

	client.ActingAs(&bao).WithoutRedirects().PostJSON("/admin/roles", map[string]any{"name": "reviewer"}).AssertFound()
	reviewer := findRole(t, ctx, "admin", "reviewer")
	if reviewer.GuardName != "admin" || reviewer.TeamID != "" {
		t.Errorf("the role is %+v", reviewer)
	}
	client.ActingAs(&bao).PostJSON("/admin/roles", map[string]any{"name": "writer"}).AssertInvalid("name")

	url := "/admin/roles/" + key(reviewer.ID)
	client.ActingAs(&bao).WithoutRedirects().WithHeader("If-Match", "*").PatchJSON(url, map[string]any{"name": "copy editor"}).AssertFound()
	findRole(t, ctx, "admin", "copy editor")
	halogentest.CallAction(client.ActingAs(&bao).WithoutRedirects().Client, url, "delete", nil).AssertFound()
	if _, err := spatie.From(ctx).FindRole(ctx, spatie.ID(reviewer.ID), "admin"); err == nil {
		t.Error("the deleted role stays")
	}
}

func TestTheRolesPageListsHowManyAbilitiesAndUsersEachRoleHas(t *testing.T) {
	client := newApp(t, panel())
	ctx := client.Context()
	seed(t, ctx, "admin")
	editor, writer := findRole(t, ctx, "admin", "editor"), findRole(t, ctx, "admin", "writer")
	give(t, ctx, "admin", dan, writer)

	list := client.ActingAs(&ada).Get("/admin/roles").AssertOK()
	halogentest.ReadList(t, list).AssertCountTableRecords(3)
	loaded := list.ReloadOnly("lazyStates").Prop[map[string]struct {
		Abilities int64 `json:"abilities"`
		Users     int64 `json:"users"`
	}]("lazyStates")
	for id, counts := range map[int64][2]int64{editor.ID: {11, 1}, writer.ID: {4, 2}} {
		if row := loaded[key(id)]; row.Abilities != counts[0] || row.Users != counts[1] {
			t.Errorf("role %d grants %d abilities to %d users", id, row.Abilities, row.Users)
		}
	}
}

func TestEachPanelKeepsItsRolesUnderItsOwnGuard(t *testing.T) {
	client := newApp(t, panel(), panelOf("studio", permissions.New[user]()))
	ctx := client.Context()
	seed(t, ctx, "admin")
	seed(t, ctx, "studio")
	studioWriter := findRole(t, ctx, "studio", "writer")
	give(t, ctx, "studio", dan, studioWriter)

	halogentest.ReadList(t, client.ActingAs(&ada).Get("/admin/roles").AssertOK()).AssertCountTableRecords(3).AssertCanNotSeeTableRecords(studioWriter.ID)
	client.ActingAs(&ada).Get("/admin/roles/" + key(studioWriter.ID) + "/edit").AssertNotFound()
	// Dan writes in the studio alone.
	client.ActingAs(&dan).Get("/studio/posts").AssertOK()
	client.ActingAs(&dan).Get("/admin/posts").AssertForbidden()
}

func TestARoleBelongsToItsTenant(t *testing.T) {
	client := newApp(t, panelWithTenants())
	ctx := client.Context()
	forge, anvil := publication{Slug: "forge", Name: "The Forge"}, publication{Slug: "anvil", Name: "The Anvil"}
	for _, held := range []*publication{&forge, &anvil} {
		if err := model.Create(ctx, held); err != nil {
			t.Fatal(err)
		}
	}
	superAdmin, err := spatie.From(ctx).CreateGlobalRole(ctx, "super-admin", "admin")
	if err != nil {
		t.Fatal(err)
	}
	inForge := spatie.WithTeam(ctx, key(forge.ID))
	give(t, inForge, "admin", ada, superAdmin)
	give(t, inForge, "admin", cam, role(t, inForge, "admin", "writer", "PostPolicy::view_any"))

	client.ActingAs(&ada).WithoutRedirects().PostJSON("/admin/forge/roles", map[string]any{"name": "editor"}).AssertFound()
	editor := findRole(t, inForge, "admin", "editor")
	if editor.TeamID != key(forge.ID) {
		t.Errorf("The Forge's role belongs to %q", editor.TeamID)
	}
	halogentest.ReadList(t, client.ActingAs(&ada).Get("/admin/forge/roles").AssertOK()).AssertCanSeeTableRecords(editor.ID)
	// Ada is a super admin in The Forge alone, and The Anvil sees none of its roles.
	inAnvil := spatie.WithTeam(ctx, key(anvil.ID))
	give(t, inAnvil, "admin", ada, superAdmin)
	halogentest.ReadList(t, client.ActingAs(&ada).Get("/admin/anvil/roles").AssertOK()).
		AssertCountTableRecords(1).AssertCanNotSeeTableRecords(editor.ID)
	client.ActingAs(&cam).Get("/admin/forge/posts").AssertOK()
	client.ActingAs(&cam).Get("/admin/anvil/posts").AssertForbidden()
}

func TestATeamThatTheApplicationSetsWinsOverTheRequestsTenant(t *testing.T) {
	var writer spatie.Role
	var anvil publication
	// Each post that a publication creates makes its author a writer of The Anvil too.
	giveAnvilsWriter := func(ctx context.Context, p *post) error {
		author, err := spatie.From(ctx).User(spatie.Subject{Type: model.MorphName[user](), ID: key(p.UserID), Guard: "admin"})
		if err != nil {
			return err
		}
		return author.AssignRole(spatie.WithTeam(ctx, key(anvil.ID)), spatie.ID(writer.ID))
	}
	client := newApp(t, halogen.NewPanel("admin", enterNewsroom).Renderer(react.New()).
		Plugins(permissions.New[user]()).
		Resources(usersResource(), postsResource().AfterCreate(giveAnvilsWriter)).
		Tenant[publication]())
	ctx := client.Context()
	forge := publication{Slug: "forge", Name: "The Forge"}
	anvil = publication{Slug: "anvil", Name: "The Anvil"}
	for _, held := range []*publication{&forge, &anvil} {
		if err := model.Create(ctx, held); err != nil {
			t.Fatal(err)
		}
	}
	superAdmin, err := spatie.From(ctx).CreateGlobalRole(ctx, "super-admin", "admin")
	if err != nil {
		t.Fatal(err)
	}
	inForge, inAnvil := spatie.WithTeam(ctx, key(forge.ID)), spatie.WithTeam(ctx, key(anvil.ID))
	give(t, inForge, "admin", ada, superAdmin)
	writer = role(t, inAnvil, "admin", "writer", "PostPolicy::view_any")

	client.ActingAs(&ada).WithoutRedirects().PostJSON("/admin/forge/posts", map[string]any{"title": "Launch"}).AssertFound()
	if roles := rolesOf(t, inAnvil, "admin", ada); !slices.Equal(roles, []string{"writer"}) {
		t.Errorf("Ada holds %v in The Anvil", roles)
	}
	if roles := rolesOf(t, inForge, "admin", ada); !slices.Equal(roles, []string{"super-admin"}) {
		t.Errorf("Ada holds %v in The Forge", roles)
	}
}

func TestAGlobalRoleIsReadOnlyToATenantsAdmin(t *testing.T) {
	client := newApp(t, panelWithTenants())
	ctx := client.Context()
	forge := publication{Slug: "forge", Name: "The Forge"}
	if err := model.Create(ctx, &forge); err != nil {
		t.Fatal(err)
	}
	superAdmin, err := spatie.From(ctx).CreateGlobalRole(ctx, "super-admin", "admin")
	if err != nil {
		t.Fatal(err)
	}
	staff, err := spatie.From(ctx).CreateGlobalRole(ctx, "staff", "admin")
	if err != nil {
		t.Fatal(err)
	}
	inForge := spatie.WithTeam(ctx, key(forge.ID))
	give(t, inForge, "admin", ada, superAdmin)
	give(t, inForge, "admin", bao, role(t, inForge, "admin", "editor",
		"RolePolicy::view_any", "RolePolicy::view", "RolePolicy::create", "RolePolicy::update", "RolePolicy::delete"))
	url := "/admin/forge/roles/" + key(staff.ID)

	halogentest.ReadList(t, client.ActingAs(&bao).Get("/admin/forge/roles").AssertOK()).
		AssertCanSeeTableRecords(staff.ID).AssertRecordForbidden(schema.RecordAbilityUpdate, staff.ID).AssertRecordForbidden(schema.RecordAbilityDelete, staff.ID)
	client.ActingAs(&bao).Get(url + "/edit").AssertForbidden()
	client.ActingAs(&bao).WithoutRedirects().WithHeader("If-Match", "*").PatchJSON(url, map[string]any{"name": "everyone"})
	halogentest.CallAction(client.ActingAs(&bao).WithoutRedirects().Client, url, "delete", nil)
	if names := roleNames(t, ctx); !slices.Equal(names, []string{"editor", "staff", "super-admin"}) {
		t.Errorf("the roles are %v", names)
	}
	client.ActingAs(&ada).WithoutRedirects().WithHeader("If-Match", "*").PatchJSON(url, map[string]any{"name": "everyone"}).AssertFound()
	if names := roleNames(t, ctx); !slices.Contains(names, "everyone") {
		t.Errorf("the roles are %v", names)
	}
}

func roleNames(t *testing.T, ctx context.Context) []string {
	t.Helper()
	names, err := model.Query[permissions.Role]().OrderBy("name").Pluck[string](ctx, "name")
	if err != nil {
		t.Fatal(err)
	}

	return names
}
