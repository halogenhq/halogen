package staff

import (
	"context"
	"maps"
	"slices"
	"strconv"
	"strings"
	"testing"

	spatie "github.com/spatie/laravel-permission-go"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

// rolesOf returns the roles that member holds in team, a title's key.
func rolesOf(t *testing.T, ctx context.Context, member *models.User, team string) []string {
	t.Helper()
	held, err := spatie.From(ctx).User(spatie.Subject{Type: model.MorphName[models.User](), ID: member.AuthIdentifier(), Guard: "admin"})
	if err != nil {
		t.Fatal(err)
	}
	names, err := held.RoleNames(spatie.WithTeam(ctx, team))
	if err != nil {
		t.Fatal(err)
	}
	slices.Sort(names)

	return names
}

func roleNamed(t *testing.T, ctx context.Context, name string) spatie.Role {
	t.Helper()
	role, err := spatie.From(ctx).FindRole(ctx, spatie.Name(name), "admin")
	if err != nil {
		t.Fatal(err)
	}

	return role
}

func grantsOf(t *testing.T, ctx context.Context, role spatie.Role) []string {
	t.Helper()
	permissions, err := spatie.From(ctx).RolePermissions(ctx, spatie.ID(role.ID), "admin")
	if err != nil {
		t.Fatal(err)
	}
	names := make([]string, len(permissions))
	for i, permission := range permissions {
		names[i] = permission.Name
	}

	return names
}

// The Forge's and The Anvil's teams.
var teams = []string{"1", "2"}

// The seed gives each member their persona's role in every title, and Linh
// Tran the editor-in-chief's too. A persona's role holds every ability that
// the panel checks but the Roles page's and its actions', and the viewers'
// holds no Activity page.
func TestEachMemberHoldsTheirPersonasRoleInEveryTitle(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	for _, team := range teams {
		if got := rolesOf(t, ctx, tests.Staff(t, ctx, models.RoleAdmin), team); !slices.Equal(got, []string{"admin", admin.EditorInChief}) {
			t.Errorf("Linh holds %v in the team %q", got, team)
		}
		if got := rolesOf(t, ctx, tests.Staff(t, ctx, models.RoleViewer), team); !slices.Equal(got, []string{"viewer"}) {
			t.Errorf("the viewer holds %v in the team %q", got, team)
		}
	}
	author := grantsOf(t, ctx, roleNamed(t, ctx, "author"))
	for _, name := range []string{"AdminPolicy::view_panel", "PostPolicy::export", "UserPolicy::view_access", "RedirectPolicy::view_any"} {
		if !slices.Contains(author, name) {
			t.Errorf("the author's role lacks %s", name)
		}
	}
	for _, name := range author {
		if strings.HasPrefix(name, "RolePolicy::") {
			t.Errorf("the author's role holds %s", name)
		}
	}
	viewer := grantsOf(t, ctx, roleNamed(t, ctx, "viewer"))
	if !slices.Equal(slices.DeleteFunc(slices.Clone(author), func(name string) bool { return name == "AdminPolicy::view_activity" }), viewer) {
		t.Errorf("the viewer's role holds %v", viewer)
	}
	if grants := grantsOf(t, ctx, roleNamed(t, ctx, admin.EditorInChief)); len(grants) != 0 {
		t.Errorf("the editor-in-chief's role holds %v", grants)
	}
}

// The Roles page and the Roles actions are the editor-in-chief's alone.
func TestOnlyTheEditorInChiefOpensTheRoles(t *testing.T) {
	client := tests.New(t)
	tests.As(t, client, models.RoleAdmin).Get("/admin/forge/roles").AssertOK()
	for _, role := range []models.Role{models.RoleEditor, models.RoleAuthor, models.RoleContributor, models.RoleModerator, models.RoleViewer} {
		tests.As(t, client, role).Get("/admin/forge/roles").AssertForbidden()
	}
}

// The editor-in-chief takes an ability from a persona's role, and the
// persona's next request is refused it.
func TestTheEditorInChiefNarrowsAPersonasRoleForTheirNextRequest(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	chief := tests.As(t, client, models.RoleAdmin).WithoutRedirects()
	author := tests.As(t, client, models.RoleAuthor)
	role := roleNamed(t, ctx, "author")
	url := "/admin/forge/roles/" + strconv.FormatInt(role.ID, 10)

	author.Get("/admin/forge/posts/create").AssertOK()
	chief.Get(url + "/edit").AssertOK()
	narrowed := slices.DeleteFunc(grantsOf(t, ctx, role), func(name string) bool { return name == "PostPolicy::create" })
	chief.PatchJSON(url, map[string]any{"name": "author", "abilities": narrowed}).AssertFound()
	author.Get("/admin/forge/posts/create").AssertForbidden()
	if slices.Contains(grantsOf(t, ctx, role), "PostPolicy::create") {
		t.Error("the author's role still holds PostPolicy::create")
	}
}

// Roles, on a member's row, gives and takes a role in the title that the
// editor-in-chief works in, and the editor-in-chief's role keeps its last
// holder.
func TestTheRolesActionGivesAndTakesARole(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	chief := tests.As(t, client, models.RoleAdmin).WithoutRedirects()
	member := tests.Staff(t, ctx, models.RoleAuthor)
	viewer := roleNamed(t, ctx, "viewer").ID
	row := "/admin/forge/staff/" + member.AuthIdentifier()

	halogentest.CallAction(chief, row, "assign-roles", map[string]any{"give": []int64{viewer}}).AssertFound()
	if got := rolesOf(t, ctx, member, "1"); !slices.Equal(got, []string{"author", "viewer"}) {
		t.Errorf("the author holds %v at The Forge", got)
	}
	if got := rolesOf(t, ctx, member, "2"); !slices.Equal(got, []string{"author"}) {
		t.Errorf("the author holds %v at The Anvil", got)
	}
	halogentest.CallAction(chief, row, "assign-roles", map[string]any{"take": []int64{viewer}}).AssertFound()
	if got := rolesOf(t, ctx, member, "1"); !slices.Equal(got, []string{"author"}) {
		t.Errorf("the author holds %v at The Forge", got)
	}

	linh := tests.Staff(t, ctx, models.RoleAdmin)
	halogentest.CallAction(tests.As(t, client, models.RoleAdmin), "/admin/forge/staff/"+linh.AuthIdentifier(), "assign-roles",
		map[string]any{"take": []int64{roleNamed(t, ctx, admin.EditorInChief).ID}}).AssertInvalid("take")
	if got := rolesOf(t, ctx, linh, "1"); !slices.Contains(got, admin.EditorInChief) {
		t.Errorf("Linh holds %v", got)
	}
}

// A role only narrows: each persona's Access page answers as the policies
// alone do, which a member of the editor-in-chief's role gets, but for the
// viewers' Activity page, which the editor-in-chief took from their role, and
// the Roles page's own abilities.
func TestTheRolesLeaveEachPersonasAccessAsThePoliciesAnswer(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	chief := tests.As(t, client, models.RoleAdmin)
	for _, role := range []models.Role{models.RoleEditor, models.RoleAuthor, models.RoleContributor, models.RoleModerator, models.RoleViewer} {
		member := tests.Staff(t, ctx, role)
		access := "/admin/forge/staff/" + member.AuthIdentifier() + "/access"
		held := chief.Get(access).AssertOK().Prop[map[string]string]("record.abilities")
		if err := admin.PersonasOf(ctx).Appoint(ctx, member); err != nil {
			t.Fatal(err)
		}
		policies := chief.Get(access).AssertOK().Prop[map[string]string]("record.abilities")
		if !slices.Equal(slices.Sorted(maps.Keys(held)), slices.Sorted(maps.Keys(policies))) {
			t.Fatalf("the %s's page lists other abilities once they hold every one", role)
		}
		for ability, answer := range held {
			switch {
			case strings.Contains(ability, "RolePolicy::"):
			case role == models.RoleViewer && strings.HasSuffix(ability, "AdminPolicy::view_activity"):
				if answer != "Denied" || policies[ability] != "Allowed" {
					t.Errorf("the viewer's %s is %q, and the policies answer %q", ability, answer, policies[ability])
				}
			case answer != policies[ability]:
				t.Errorf("the %s's %s is %q, and the policies answer %q", role, ability, answer, policies[ability])
			}
		}
	}
}

// A new member holds their persona's role in every title, a member whose
// Role changes swaps it, a new title gives every member theirs, and a member
// who leaves holds none.
func TestTheRolesFollowTheStaffAndTheTitles(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	hired := tests.Hire(t, ctx, models.RoleAuthor, "lan@example.test")
	for _, team := range teams {
		if got := rolesOf(t, ctx, hired, team); !slices.Equal(got, []string{"author"}) {
			t.Errorf("the new author holds %v in the team %q", got, team)
		}
	}
	tests.AsUser(client, hired).Get("/admin/forge/posts").AssertOK()

	if err := model.Update(ctx, hired, db.Values{"role": models.RoleModerator}); err != nil {
		t.Fatal(err)
	}
	for _, team := range teams {
		if got := rolesOf(t, ctx, hired, team); !slices.Equal(got, []string{"moderator"}) {
			t.Errorf("the new moderator holds %v in the team %q", got, team)
		}
	}

	title := models.Publication{Name: "The Bellows", Slug: "bellows"}
	if err := model.Create(ctx, &title); err != nil {
		t.Fatal(err)
	}
	team := strconv.FormatInt(title.ID, 10)
	if got := rolesOf(t, ctx, tests.Staff(t, ctx, models.RoleAdmin), team); !slices.Equal(got, []string{"admin", admin.EditorInChief}) {
		t.Errorf("Linh holds %v at the new title", got)
	}
	if got := rolesOf(t, ctx, hired, team); !slices.Equal(got, []string{"moderator"}) {
		t.Errorf("the moderator holds %v at the new title", got)
	}

	if err := model.Delete(ctx, hired); err != nil {
		t.Fatal(err)
	}
	held, err := spatie.From(ctx).For(hired, "admin")
	if err != nil {
		t.Fatal(err)
	}
	if left, err := held.TeamIDs(ctx); err != nil || len(left) != 0 {
		t.Errorf("the departed member holds roles in %v, %v", left, err)
	}
}
