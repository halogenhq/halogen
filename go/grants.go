package permissions

import (
	"context"
	"fmt"
	"strconv"

	spatie "github.com/spatie/laravel-permission-go"
	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/tenancy"
)

// team is Spatie's team of ctx: the key of the request's tenant, or else the
// team that spatie.WithTeam set, as in a seeder.
func team(ctx context.Context) string {
	key, ok := tenancy.Key[any](ctx)
	if !ok {
		return spatie.TeamID(ctx)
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
	permissions, err := user.PermissionsViaRoles(ctx)
	if err != nil {
		return nil, err
	}
	for _, permission := range permissions {
		found.names[permission.Name] = true
	}

	return found, nil
})

// The super-admin role is the application's, so a tenant's role of its name
// grants nothing more.
func isSuperAdmin(role spatie.Role, name string) bool {
	return role.Name == name && role.TeamID == ""
}

func (p *Plugin[U]) grantsOf(ctx context.Context, user *U) (*grants, error) {
	return held(ctx, holder{subject: p.subjectOf((*user).AuthIdentifier()), team: team(ctx), superAdmin: p.superAdmin})
}

// answer allows a super admin's checks, as Laravel's Gate::before does, and
// denies an ability that none of the user's roles holds, including one that a
// release adds, until an admin grants it. Whatever a role holds, the ability
// still decides, so a granted update still meets its policy's owner rule.
// RolePolicy's rules of a record hold for a super admin too, as nobody
// deletes the super-admin role.
func (p *Plugin[U]) answer(ctx context.Context, user *U, ability halogen.PolicyAbility) (*bool, error) {
	found, err := p.grantsOf(ctx, user)
	switch {
	case err != nil:
		return nil, err
	case found.superAdmin && ability.Name != abilityUpdateRole && ability.Name != abilityDeleteRole:
		return new(true), nil
	case !found.holds(ability.Name):
		return new(false), nil
	}

	return nil, nil
}

// allows reports whether the user on ctx holds every one of names.
func (p *Plugin[U]) allows(ctx context.Context, names ...string) (bool, error) {
	found, err := p.grantsOf(ctx, auth.User[U](ctx))
	if err != nil {
		return false, err
	}
	for _, name := range names {
		if !found.holds(name) {
			return false, nil
		}
	}

	return true, nil
}
