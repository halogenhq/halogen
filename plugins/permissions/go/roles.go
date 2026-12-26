package permissions

import (
	"context"
	"errors"

	spatie "github.com/spatie/laravel-permission-go"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/lang"
	"go.laravel.com/model"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// Role is one of Spatie's roles, in the guard named for its panel, with the
// names of the abilities that it grants.
type Role struct {
	ID        int64  `json:"id"`
	Name      string `json:"name"`
	GuardName string `json:"guard_name"`
	// TeamID is the key of the tenant that owns the role, "" for a role of
	// the whole application.
	TeamID    string   `json:"team_id"`
	Abilities []string `json:"abilities" db:"-"`
}

// TableName returns Spatie's table of roles.
func (Role) TableName() string { return "roles" }

// roles is the panel's Roles page: its roles, each with how many abilities it
// grants and how many users hold it, under a tenant the tenant's own and the
// application's.
func (p *Plugin[U]) roles() *halogen.Resource[Role, U] {
	return halogen.For[U]().NewResource[Role]().
		Slug("roles").
		ModelLabel("role").
		PluralModelLabel("roles").
		NavigationLabel("Roles").
		NavigationIcon(schema.IconShieldCheck).
		Placement(&p.placement).
		WithoutTenantScope().
		Policy(p.policy()).
		QueryFunc(func(ctx context.Context, query *model.Builder[Role], _ *U) (*model.Builder[Role], error) {
			return query.WhereEq("guard_name", p.panel.ID()).WhereIn("team_id", teams(ctx)), nil
		}).
		RecordTitleAttribute(func(r *Role) *string { return &r.Name }).
		Form(func(r *Role) *form.Form {
			return form.New(
				form.NewTextInput(&r.Name).Label("Name").Required().MaxLength(191),
				form.NewRelatedCheckboxList[Role](&r.Abilities, abilities[U]{p}).Label("Abilities").
					Hint("What the policies may allow, not what they will").Searchable().BulkToggleable().Columns(2),
			)
		}).
		RulesFunc(func(r *Role) *string { return &r.Name }, p.nameRules).
		Table(func(r *Role) *table.Table {
			return table.New(
				table.NewTextColumn(&r.Name).Label("Name").Searchable().Sortable().
					DescriptionFunc(func(ctx context.Context, role *Role) string {
						if isTheApplications(ctx, role) {
							return lang.Get(ctx, "Whole application")
						}
						return ""
					}),
				table.NewLoadedTextColumn("abilities", roleKey, granted).Label("Abilities"),
				table.NewLoadedTextColumn("users", roleKey, p.holders).Label("Users"),
			).DefaultSort(&r.Name, table.SortDirectionAsc)
		}).
		RecordActions(action.NewEditAction(), action.NewDeleteAction()).
		CreateRecordFunc(func(ctx context.Context, role *Role) (*Role, error) {
			created, err := spatie.From(ctx).CreateRole(ctx, role.Name, p.panel.ID())
			if errors.Is(err, spatie.ErrAlreadyExists) {
				return nil, nameTaken(ctx, role.Name)
			}
			role.ID, role.GuardName, role.TeamID = created.ID, created.GuardName, created.TeamID
			return role, err
		}).
		DeleteRecordFunc(func(ctx context.Context, role *Role) error {
			return spatie.From(ctx).DeleteRole(ctx, spatie.ID(role.ID), p.panel.ID())
		})
}

// teams are the teams whose roles ctx sees: the application's, and under a
// tenant the tenant's own.
func teams(ctx context.Context) []string {
	if team := team(ctx); team != "" {
		return []string{"", team}
	}

	return []string{""}
}

// isTheApplications reports whether role is the whole application's, under
// a tenant, which a tenant's admin doesn't change.
func isTheApplications(ctx context.Context, role *Role) bool {
	_, inTenant := tenantKey(ctx)

	return inTenant && role.TeamID == ""
}

func (p *Plugin[U]) isSuperAdminRole(role *Role) bool {
	return isSuperAdmin(spatie.Role{Name: role.Name, TeamID: role.TeamID}, p.superAdmin)
}

// The roles page is open to whom the panel's roles grant RolePolicy's
// abilities, which only a super admin holds at first. The super-admin role
// and, under a tenant, the application's roles are a super admin's alone, and
// nobody deletes the super-admin role. An editor deletes a role only when they
// hold each of its abilities, as they give and take one.
func (p *Plugin[U]) policy() halogen.Policy[Role, U] {
	return halogen.Policy[Role, U]{
		Owner:   "RolePolicy",
		ViewAny: anyone[U],
		View:    func(*Role) auth.Ability[U] { return anyone[U]() },
		Create:  anyone[U],
		Update: func(role *Role) auth.Ability[U] {
			return func(ctx context.Context, user *U) error {
				return p.superAdminChanges(ctx, user, role)
			}
		},
		Delete: func(role *Role) auth.Ability[U] {
			return func(ctx context.Context, user *U) error {
				if p.isSuperAdminRole(role) {
					return auth.Deny(lang.Get(ctx, "The :role role can't be deleted.", "role", role.Name))
				}
				if err := p.superAdminChanges(ctx, user, role); err != nil {
					return err
				}
				if holds, err := p.holdsEachOf(ctx, user, role); err != nil || holds {
					return err
				}
				return auth.Deny(lang.Get(ctx, "You can't delete the :role role: you don't hold each of its abilities.", "role", role.Name))
			}
		},
	}
}

func anyone[U auth.Authenticatable]() auth.Ability[U] {
	return func(context.Context, *U) error { return nil }
}

// superAdminChanges lets a super admin alone change the super-admin role and,
// under a tenant, the application's roles.
func (p *Plugin[U]) superAdminChanges(ctx context.Context, user *U, role *Role) error {
	if !p.isSuperAdminRole(role) && !isTheApplications(ctx, role) {
		return nil
	}
	found, err := p.grantsOf(ctx, user)
	switch {
	case err != nil:
		return err
	case found.superAdmin:
		return nil
	case p.isSuperAdminRole(role):
		return auth.Deny(lang.Get(ctx, "Only a super admin gives or changes the :role role.", "role", role.Name))
	}

	return auth.Deny(lang.Get(ctx, "This role is the whole application's, which only a super admin changes."))
}

// nameRules keep a role's name its own among the roles that ctx sees, and the
// super-admin role's name for that role alone, which keeps it.
func (p *Plugin[U]) nameRules(ctx context.Context, role *Role) ([]validation.Rule, error) {
	others := model.Query[Role]().WhereEq("guard_name", p.panel.ID()).WhereIn("team_id", teams(ctx))
	if role != nil {
		others = others.WhereNe("id", role.ID)
	}
	taken, err := others.Pluck[string](ctx, "name")
	if err != nil {
		return nil, err
	}
	name := roleName{taken: map[string]bool{}}
	for _, other := range taken {
		name.taken[other] = true
	}
	if role != nil && p.isSuperAdminRole(role) {
		name.kept = role.Name
	} else {
		name.taken[p.superAdmin] = true
	}

	return []validation.Rule{name}, nil
}

type roleName struct {
	taken map[string]bool
	kept  string
}

func (n roleName) Validate(ctx context.Context, field validation.Field) error {
	name, _ := field.Value.(string)
	switch {
	case n.kept != "" && name != n.kept:
		return &validation.Failure{Rule: "kept", Message: lang.Get(ctx, "The :role role keeps its name.", "role", n.kept)}
	case n.taken[name]:
		return &validation.Failure{Rule: "unique", Message: lang.Get(ctx, "Another role is named :name.", "name", name)}
	}

	return nil
}

// nameTaken is the refusal of a name that another role took as the save ran.
func nameTaken(ctx context.Context, name string) error {
	var invalid validation.Errors
	invalid.Add("name", lang.Get(ctx, "Another role is named :name.", "name", name))

	return &web.InputError{Fields: invalid}
}

func roleKey(role *Role) int64 { return role.ID }

type counted struct {
	Role  int64 `db:"role_id"`
	Count int64 `db:"count"`
}

func countsOf(found []counted) map[int64]int64 {
	counts := make(map[int64]int64, len(found))
	for _, c := range found {
		counts[c.Role] = c.Count
	}

	return counts
}

// granted counts the abilities that each of the roles whose keys are ids
// grants.
func granted(ctx context.Context, ids []int64) (map[int64]int64, error) {
	found, err := db.Table("role_has_permissions").Select("role_id", "count(*) as count").
		WhereIn("role_id", ids).GroupBy("role_id").Get[counted](ctx)

	return countsOf(found), err
}

// holders counts the users who hold each of the roles whose keys are ids, in
// the panel's guard and under the request's tenant.
func (p *Plugin[U]) holders(ctx context.Context, ids []int64) (map[int64]int64, error) {
	found, err := p.assignments(ctx).Select("model_has_roles.role_id", "count(*) as count").
		WhereIn("model_has_roles.role_id", ids).GroupBy("model_has_roles.role_id").Get[counted](ctx)

	return countsOf(found), err
}

// assignments are the roles that Spatie gave the panel's users in its guard
// and the request's team.
func (p *Plugin[U]) assignments(ctx context.Context) *db.Query {
	return db.Table("model_has_roles").
		WhereEq("model_has_roles.model_type", model.MorphName[U]()).
		WhereEq("model_has_roles.guard_name", p.panel.ID()).
		WhereEq("model_has_roles.team_id", team(ctx))
}
