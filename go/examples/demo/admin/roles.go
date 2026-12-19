package admin

import (
	"context"
	"fmt"
	"maps"
	"slices"
	"strconv"
	"strings"

	permissions "github.com/halogenhq/halogen-permissions/go"
	spatie "github.com/spatie/laravel-permission-go"
	laravel "go.laravel.com"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"

	"demo/models"
)

// EditorInChief is the role of the magazine's editor-in-chief, who holds
// every ability, keeps the roles and gives them.
const EditorInChief = "editor-in-chief"

// staffRoles is the Roles page at the Administration desk, beside the staff.
func staffRoles() *permissions.Plugin[models.User] {
	return permissions.New[models.User]().SuperAdmin(EditorInChief).NavigationGroup(deskAdministration)
}

// The plugin's own abilities, which the editor-in-chief alone holds.
var pluginOwners = []string{"RolePolicy", "AssignRoles", "AssignRolesInBulk"}

// Personas keeps each staff member's role of the Roles page, the one named
// after their Role, in every title: the policies read the Role, and a role
// only narrows what they allow. A persona's role starts with every ability
// that the admin panel lists but the plugin's own, so that the editor-in-chief
// takes from it what the persona's colleagues shouldn't do.
type Personas struct {
	panel *halogen.Panel[models.User]
}

// NewPersonas returns the personas' roles of panel, the admin panel.
func NewPersonas(panel *halogen.Panel[models.User]) *Personas {
	return &Personas{panel: panel}
}

// PersonasOf returns the personas' roles of ctx's application.
func PersonasOf(ctx context.Context) *Personas {
	return laravel.ServicesOf[*Personas](ctx)
}

// Register keeps the roles in step with the staff and the titles: a new
// member gets their persona's role in every title, a member whose Role
// changes swaps it, a member who leaves loses theirs, and a new title gives
// every member their persona's role and every editor-in-chief theirs.
func (p *Personas) Register(app *laravel.Registrar) error {
	app.Services(p)
	app.Listeners(
		laravel.ListenAtDispatch(func(ctx context.Context, e model.Created[models.User]) error {
			return p.Give(ctx, &e.Model)
		}),
		laravel.ListenAtDispatch(p.reassign),
		laravel.ListenAtDispatch(func(ctx context.Context, e model.Deleted[models.User]) error {
			return p.forget(ctx, &e.Model)
		}),
		laravel.ListenAtDispatch(p.launch),
	)

	return nil
}

// Give gives member their persona's role in every title.
func (p *Personas) Give(ctx context.Context, member *models.User) error {
	return p.assign(ctx, member, string(member.Role))
}

// Appoint makes member the editor-in-chief in every title.
func (p *Personas) Appoint(ctx context.Context, member *models.User) error {
	return p.assign(ctx, member, EditorInChief)
}

// Narrow takes abilities, by their names, from role's persona, as the
// editor-in-chief does on the Roles page.
func (p *Personas) Narrow(ctx context.Context, role models.Role, abilities ...string) error {
	roles, err := p.roleKeys(ctx)
	if err != nil {
		return err
	}
	taken := make([]spatie.Ref, len(abilities))
	for i, name := range abilities {
		taken[i] = spatie.Name(name)
	}

	return spatie.From(ctx).RevokePermissionFromRole(ctx, spatie.ID(roles[string(role)]), p.panel.ID(), taken...)
}

func (p *Personas) assign(ctx context.Context, member *models.User, role string) error {
	roles, err := p.roleKeys(ctx)
	if err != nil {
		return err
	}
	held, err := spatie.From(ctx).For(member, p.panel.ID())
	if err != nil {
		return err
	}
	teams, err := titles(ctx)
	if err != nil {
		return err
	}
	for _, team := range teams {
		if err := held.AssignRole(spatie.WithTeam(ctx, team), spatie.ID(roles[role])); err != nil {
			return err
		}
	}

	return nil
}

func (p *Personas) reassign(ctx context.Context, e model.Updated[models.User]) error {
	change, ok := e.Changed("role")
	if !ok {
		return nil
	}
	roles, err := p.roleKeys(ctx)
	if err != nil {
		return err
	}
	held, err := spatie.From(ctx).For(&e.Model, p.panel.ID())
	if err != nil {
		return err
	}
	teams, err := titles(ctx)
	if err != nil {
		return err
	}
	for _, team := range teams {
		if err := held.RemoveRole(spatie.WithTeam(ctx, team), spatie.ID(roles[fmt.Sprint(change.Old)])); err != nil {
			return err
		}
	}

	return p.Give(ctx, &e.Model)
}

func (p *Personas) forget(ctx context.Context, member *models.User) error {
	held, err := spatie.From(ctx).For(member, p.panel.ID())
	if err != nil {
		return err
	}
	teams, err := held.TeamIDs(ctx)
	if err != nil {
		return err
	}
	for _, team := range teams {
		if err := held.SyncRoles(spatie.WithTeam(ctx, team)); err != nil {
			return err
		}
		if err := held.SyncPermissions(spatie.WithTeam(ctx, team)); err != nil {
			return err
		}
	}

	return nil
}

func (p *Personas) launch(ctx context.Context, e model.Created[models.Publication]) error {
	roles, err := p.roleKeys(ctx)
	if err != nil {
		return err
	}
	registrar, guard, users := spatie.From(ctx), p.panel.ID(), model.MorphName[models.User]()
	launched := spatie.WithTeam(ctx, strconv.FormatInt(e.Model.ID, 10))
	staff, err := model.Query[models.User]().OrderBy("id").Get(ctx)
	if err != nil {
		return err
	}
	personas := map[string][]string{}
	for _, member := range staff {
		personas[string(member.Role)] = append(personas[string(member.Role)], member.AuthIdentifier())
	}
	teams, err := titles(ctx)
	if err != nil {
		return err
	}
	for _, team := range teams {
		editors, err := registrar.AssignedToRole(spatie.WithTeam(ctx, team), spatie.ID(roles[EditorInChief]), guard, users)
		if err != nil {
			return err
		}
		for _, editor := range editors {
			if !slices.Contains(personas[EditorInChief], editor.ID) {
				personas[EditorInChief] = append(personas[EditorInChief], editor.ID)
			}
		}
	}
	for _, role := range slices.Sorted(maps.Keys(personas)) {
		if err := registrar.AssignRoleToModels(launched, spatie.ID(roles[role]), guard, users, personas[role]...); err != nil {
			return err
		}
	}

	return nil
}

// roleKeys returns the keys of the personas' roles and the editor-in-chief's,
// which are the whole application's, creating them the first time.
func (p *Personas) roleKeys(ctx context.Context) (map[string]int64, error) {
	names := []string{EditorInChief}
	for _, role := range roles {
		names = append(names, string(role))
	}
	found, err := model.Query[spatie.Role]().
		WhereEq("guard_name", p.panel.ID()).WhereEq("team_id", "").WhereIn("name", names).Get(ctx)
	if err != nil {
		return nil, err
	}
	keys := map[string]int64{}
	for _, role := range found {
		keys[role.Name] = role.ID
	}
	if len(keys) == len(names) {
		return keys, nil
	}
	registrar := spatie.From(ctx)
	var granted []spatie.Ref
	for _, ability := range p.panel.Abilities(ctx) {
		owner, _, _ := strings.Cut(ability.Name, "::")
		if slices.Contains(pluginOwners, owner) {
			continue
		}
		if _, err := registrar.FindOrCreatePermission(ctx, ability.Name, p.panel.ID()); err != nil {
			return nil, err
		}
		granted = append(granted, spatie.Name(ability.Name))
	}
	for _, name := range names {
		if _, ok := keys[name]; ok {
			continue
		}
		role, err := registrar.CreateGlobalRole(ctx, name, p.panel.ID())
		if err != nil {
			return nil, err
		}
		keys[name] = role.ID
		if name == EditorInChief {
			continue
		}
		if err := registrar.GivePermissionToRole(ctx, spatie.ID(role.ID), p.panel.ID(), granted...); err != nil {
			return nil, err
		}
	}

	return keys, nil
}

// titles are the teams that a member holds their roles in, each title's. A
// check outside a title, as the panel's own access, is its policy's alone.
func titles(ctx context.Context) ([]string, error) {
	keys, err := model.Query[models.Publication]().OrderBy("id").Pluck[int64](ctx, "id")
	teams := make([]string, len(keys))
	for i, key := range keys {
		teams[i] = strconv.FormatInt(key, 10)
	}

	return teams, err
}
