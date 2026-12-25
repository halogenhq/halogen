package permissions

import (
	"context"
	"fmt"
	"strconv"

	spatie "github.com/spatie/laravel-permission-go"
	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/lang"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/tenancy"
)

// tenantKey returns the key of the request's tenant, false outside one and
// before the panel identifies it, when the panel's access rule runs.
func tenantKey(ctx context.Context) (any, bool) {
	key, ok := tenancy.Key[any](ctx)

	return key, ok && key != nil
}

// team is Spatie's team of ctx: the team that spatie.WithTeam set, or else
// the key of the request's tenant. A team that the application sets is its
// own choice, as a seeder's, or a hook's that writes the roles of a tenant
// other than the request's, so it wins over the request's tenant.
func team(ctx context.Context) string {
	if chosen := spatie.TeamID(ctx); chosen != "" {
		return chosen
	}
	key, ok := tenantKey(ctx)
	if !ok {
		return ""
	}
	switch key := key.(type) {
	case string:
		return key
	// A job reads its tenant's key from its payload's JSON.
	case float64:
		return strconv.FormatFloat(key, 'f', -1, 64)
	default:
		return fmt.Sprint(key)
	}
}

// subjectOf is the user whose key is id as Spatie names them in the panel's
// guard.
func (p *Plugin[U]) subjectOf(id string) spatie.Subject {
	return spatie.Subject{Type: model.MorphName[U](), ID: id, Guard: p.panel.ID()}
}

// grants are what a user's roles hold in a panel's guard and the request's
// team: every ability, for a holder of the super-admin role, or else the
// names that the roles hold.
type grants struct {
	superAdmin bool
	names      map[string]bool
}

func (g *grants) holds(name string) bool {
	return g.superAdmin || g.names[name]
}

type holder struct {
	subject    spatie.Subject
	team       string
	superAdmin string
}

// held reads a user's grants once per request, whose checks all answer from
// them, since Spatie's port reads each check from the database.
var held = laravel.OnceFor(func(ctx context.Context, key holder) (*grants, error) {
	user, err := spatie.From(ctx).User(key.subject)
	if err != nil {
		return nil, err
	}
	roles, err := user.Roles(ctx)
	if err != nil {
		return nil, err
	}
	for _, role := range roles {
		if isSuperAdmin(role, key.superAdmin) {
			return &grants{superAdmin: true}, nil
		}
	}
	found := &grants{names: map[string]bool{}}
	if len(roles) == 0 {
		return found, nil
	}
	names, err := heldBy(ctx, key.subject.Guard, roles)
	if err != nil {
		return nil, err
	}
	for _, name := range names {
		found.names[name] = true
	}

	return found, nil
})

// heldBy returns the names of the abilities that roles hold in guard. Spatie's
// PermissionsViaRoles would read the user's roles again.
func heldBy(ctx context.Context, guard string, roles []spatie.Role) ([]string, error) {
	ids := make([]any, len(roles))
	for i, role := range roles {
		ids[i] = role.GrantID()
	}
	held := db.Table("role_has_permissions").WhereIn("role_id", ids).Select("permission_id")

	return db.Table("permissions").WhereEq("guard_name", guard).WhereIn("id", held).Pluck[string](ctx, "name")
}

// The super-admin role is the application's, so a tenant's role of its name
// grants nothing more.
func isSuperAdmin(role spatie.Role, name string) bool {
	return role.Name == name && role.TeamID == ""
}

// grantsOf returns what user's roles hold, nothing for a guest.
func (p *Plugin[U]) grantsOf(ctx context.Context, user *U) (*grants, error) {
	if user == nil {
		return &grants{}, nil
	}

	return held(ctx, p.holderOf(ctx, user))
}

func (p *Plugin[U]) holderOf(ctx context.Context, user *U) holder {
	return holder{subject: p.subjectOf((*user).AuthIdentifier()), team: team(ctx), superAdmin: p.superAdmin}
}

// refusal says why editor can't give or take role: only a super admin does so
// with the super-admin role, and any other role takes an editor who holds each
// of its abilities.
func (p *Plugin[U]) refusal(ctx context.Context, editor *U, role *Role) (string, error) {
	grants, err := p.grantsOf(ctx, editor)
	switch {
	case err != nil || grants.superAdmin:
		return "", err
	case p.isSuperAdminRole(role):
		return lang.Get(ctx, "Only a super admin gives or changes the :role role.", "role", role.Name), nil
	}
	if holds, err := p.holdsEachOf(ctx, editor, role); err != nil || holds {
		return "", err
	}

	return lang.Get(ctx, "You can't give the :role role: you don't hold each of its abilities.", "role", role.Name), nil
}

// holdsEachOf reports whether editor holds each ability of role, as a super
// admin does and a guest never.
func (p *Plugin[U]) holdsEachOf(ctx context.Context, editor *U, role *Role) (bool, error) {
	if editor == nil {
		return false, nil
	}
	roles, err := beyond(ctx, p.holderOf(ctx, editor))

	return err == nil && !roles[role.ID], err
}

// beyond reads the keys of the request's roles that hold an ability which a
// user lacks, once per request, since the roles page asks about each of its
// rows.
var beyond = laravel.OnceFor(func(ctx context.Context, key holder) (map[int64]bool, error) {
	grants, err := held(ctx, key)
	if err != nil {
		return nil, err
	}
	type ability struct {
		ID   int64  `db:"id"`
		Name string `db:"name"`
	}
	abilities, err := db.Table("permissions").WhereEq("guard_name", key.subject.Guard).Select("id", "name").Get[ability](ctx)
	if err != nil {
		return nil, err
	}
	lacked := []int64{}
	for _, ability := range abilities {
		if !grants.holds(ability.Name) {
			lacked = append(lacked, ability.ID)
		}
	}
	roles := db.Table("roles").WhereEq("guard_name", key.subject.Guard).WhereIn("team_id", teams(ctx)).Select("id")
	ids, err := db.Table("role_has_permissions").WhereIn("permission_id", lacked).WhereIn("role_id", roles).
		Distinct().Pluck[int64](ctx, "role_id")
	if err != nil {
		return nil, err
	}
	found := make(map[int64]bool, len(ids))
	for _, id := range ids {
		found[id] = true
	}

	return found, nil
})

// answer denies an ability that none of the user's roles holds, including one
// that a release adds, until an admin grants it, and leaves the rest to the
// ability. A super admin holds every ability, and the policy still decides,
// so a granted update still meets its owner and state rules, for a super
// admin too. In a panel with tenants, every role is given under a tenant, so a
// check outside one, such as the panel's access rule, which runs before the
// tenant is known, is the policy's alone.
func (p *Plugin[U]) answer(ctx context.Context, user *U, ability halogen.PolicyAbility) (*bool, error) {
	if _, inTenant := tenantKey(ctx); p.tenants && !inTenant {
		return nil, nil
	}
	found, err := p.grantsOf(ctx, user)
	if err != nil || found.holds(ability.Name) {
		return nil, err
	}

	return new(false), nil
}
