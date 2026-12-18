package permissions

import (
	"context"
	"fmt"
	"maps"
	"net/http"
	"reflect"
	"slices"
	"strconv"
	"strings"

	spatie "github.com/spatie/laravel-permission-go"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/str"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
)

// The most roles that a search finds at once.
const found = 50

// addToUsers gives the users resource, the one whose model is the panel's
// user type, the Roles actions, a column of each user's roles and a filter
// of the users by role.
func (p *Plugin[U]) addToUsers(resource halogen.PanelResource[U], additions *halogen.ResourceAdditions[U]) *halogen.ResourceAdditions[U] {
	users, ok := resource.(*halogen.Resource[U, U])
	if !ok {
		return additions
	}

	return additions.
		AddRecordAction(action.NewPanelRecordAction(AssignRoles[U]{plugin: p, users: users}).
			Label(Catalog.Label(textAssignLabel)).Icon(schema.IconShieldCheck).
			ModalHeading(Catalog.Label(textAssignHeading)).ModalDescription(Catalog.Label(textAssignDescription))).
		AddBulkAction(action.NewPanelBulkAction(AssignRolesInBulk[U]{plugin: p, users: users}).
			Label(Catalog.Label(textAssignLabel)).Icon(schema.IconShieldCheck).
			ModalHeading(Catalog.Label(textAssignHeading)).ModalDescription(Catalog.Label(textAssignDescription))).
		AddColumn(halogen.NewPanelColumn("roles", func(ctx context.Context, _ string, keys []string, _ *U) (map[string]any, error) {
			return p.roleNames(ctx, users, keys)
		}).Label(Catalog.Label(textUsersColumn))).
		AddFilter(halogen.NewPanelFilter("roles", func(ctx context.Context, _ string, roles []string, _ *U) *db.Query {
			return p.holdersOf(ctx, roles)
		}).Label(Catalog.Label(textUsersFilter)).Multiple().SearchResultsFunc(p.search).OptionLabelsFunc(p.labels))
}

// RolesInput is what the Roles actions' modal collects: the keys of the
// roles to give, and of those to take.
type RolesInput struct {
	Give []int64 `json:"give"`
	Take []int64 `json:"take"`
}

// AssignRoles gives a user roles and takes others, on each row of the users
// resource: only the roles whose abilities the editor holds each, and the
// super-admin role for a super admin alone, whose last holder keeps it. The
// activity log says who gave whom which role.
type AssignRoles[U auth.Authenticatable] struct {
	plugin *Plugin[U]
	users  *halogen.Resource[U, U]
}

// Definition sets the modal, whose selects find the roles of the panel's
// guard and the request's tenant.
func (a AssignRoles[U]) Definition(d *action.Definition[struct{}, RolesInput]) *action.Definition[struct{}, RolesInput] {
	return d.Schema(a.plugin.rolesModal)
}

// Handle gives and takes the roles of the user whose route key is key, and
// refuses the input's field of a role that the editor can't give.
func (a AssignRoles[U]) Handle(ctx context.Context, editor *U, _, key string, input RolesInput) (*action.Result, error) {
	refusal, err := a.plugin.assign(ctx, editor, a.users, key, input)
	switch {
	case err != nil:
		return nil, err
	case refusal != nil:
		var invalid validation.Errors
		invalid.Add(refusal.field, refusal.message)
		return nil, &web.InputError{Fields: invalid}
	}

	return action.Success(Catalog.Message(ctx, textAssignSaved)), nil
}

// AssignRolesInBulk gives the selected users roles and takes others, as
// AssignRoles does for each.
type AssignRolesInBulk[U auth.Authenticatable] struct {
	plugin *Plugin[U]
	users  *halogen.Resource[U, U]
}

// Definition sets the modal, as AssignRoles does.
func (a AssignRolesInBulk[U]) Definition(d *action.Definition[struct{}, RolesInput]) *action.Definition[struct{}, RolesInput] {
	return d.Schema(a.plugin.rolesModal)
}

// Handle gives and takes the roles of the user whose route key is key, and
// skips them with the reason when the editor can't.
func (a AssignRolesInBulk[U]) Handle(ctx context.Context, editor *U, _, key string, input RolesInput) error {
	refusal, err := a.plugin.assign(ctx, editor, a.users, key, input)
	if refusal != nil {
		return action.Skip(refusal.message)
	}

	return err
}

func (p *Plugin[U]) rolesModal(in *RolesInput) []form.Component {
	return []form.Component{
		form.NewSelect(&in.Give).Label(Catalog.Label(textAssignGive)).Multiple().SearchResultsFunc(p.search).OptionLabelsFunc(p.labels),
		form.NewSelect(&in.Take).Label(Catalog.Label(textAssignTake)).Multiple().SearchResultsFunc(p.search).OptionLabelsFunc(p.labels),
	}
}

type refusal struct {
	field, message string
}

// assign gives the user of users whose route key is key the roles that input
// gives, and takes those that it takes but doesn't give, as editor may, and
// reports the change to the activity log.
func (p *Plugin[U]) assign(ctx context.Context, editor *U, users *halogen.Resource[U, U], key string, input RolesInput) (*refusal, error) {
	grants, err := p.grantsOf(ctx, editor)
	if err != nil {
		return nil, err
	}
	roles, err := p.inScope(ctx).WhereIn("id", slices.Concat(input.Give, input.Take)).Get(ctx)
	if err != nil {
		return nil, err
	}
	byKey := map[int64]Role{}
	for _, role := range roles {
		byKey[role.ID] = role
	}
	for _, chosen := range []struct {
		field string
		keys  []int64
	}{{"give", input.Give}, {"take", input.Take}} {
		for _, key := range chosen.keys {
			role, ok := byKey[key]
			if !ok {
				return &refusal{chosen.field, Catalog.Message(ctx, textUnknownRole)}, nil
			}
			message, err := p.refusal(ctx, &role, grants)
			if err != nil {
				return nil, err
			}
			if message != "" {
				return &refusal{chosen.field, message}, nil
			}
		}
	}
	ids, err := userKeys(ctx, users, []string{key})
	if err != nil {
		return nil, err
	}
	id, ok := ids[key]
	if !ok {
		return nil, web.Errorf(http.StatusNotFound, "the user %s isn't there", key)
	}
	user, err := spatie.From(ctx).User(p.subjectOf(id))
	if err != nil {
		return nil, err
	}
	before, err := user.RoleNames(ctx)
	if err != nil {
		return nil, err
	}
	var give, take []spatie.Ref
	for _, key := range input.Give {
		give = append(give, spatie.ID(byKey[key].ID))
	}
	for _, key := range input.Take {
		role := byKey[key]
		if slices.Contains(input.Give, key) || !slices.Contains(before, role.Name) {
			continue
		}
		if p.isSuperAdminRole(&role) {
			last, err := p.isLastHolder(ctx, role)
			if err != nil {
				return nil, err
			}
			if last {
				return &refusal{"take", Catalog.MessageWith(ctx, textLastSuperAdmin, map[string]string{"role": role.Name})}, nil
			}
		}
		take = append(take, spatie.ID(role.ID))
	}
	if len(give) > 0 {
		if err := user.AssignRole(ctx, give...); err != nil {
			return nil, err
		}
	}
	if len(take) > 0 {
		if err := user.RemoveRole(ctx, take...); err != nil {
			return nil, err
		}
	}
	after, err := user.RoleNames(ctx)
	if err != nil {
		return nil, err
	}
	slices.Sort(before)
	slices.Sort(after)
	if slices.Equal(before, after) {
		return nil, nil
	}

	return nil, action.Changed(ctx, action.NewChange("roles", Catalog.Label(textChangesRoles), before, after))
}

// refusal says why the editor whose grants are grants can't give or take
// role: only a super admin gives the super-admin role, and an editor gives a
// role only when they hold each of its abilities.
func (p *Plugin[U]) refusal(ctx context.Context, role *Role, grants *grants) (string, error) {
	switch {
	case grants.superAdmin:
		return "", nil
	case p.isSuperAdminRole(role):
		return Catalog.MessageWith(ctx, textSuperAdminOnly, map[string]string{"role": role.Name}), nil
	}
	abilities, err := abilities[U]{p}.granted(ctx, role)
	if err != nil {
		return "", err
	}
	for _, name := range abilities {
		if !grants.holds(name) {
			return Catalog.MessageWith(ctx, textLacksRole, map[string]string{"role": role.Name}), nil
		}
	}

	return "", nil
}

// isLastHolder reports whether one user alone holds role in the panel's
// guard and the request's team, with the role's row locked, so that two
// runs at once can't each take it from one of its last two holders.
func (p *Plugin[U]) isLastHolder(ctx context.Context, role Role) (bool, error) {
	if _, err := model.Query[Role]().WhereEq("id", role.ID).LockForUpdate().First(ctx); err != nil {
		return false, err
	}
	holders, err := spatie.From(ctx).AssignedToRole(ctx, spatie.ID(role.ID), p.panel.ID(), model.MorphName[U]())

	return len(holders) <= 1, err
}

// inScope returns the roles of the panel's guard that ctx sees.
func (p *Plugin[U]) inScope(ctx context.Context) *model.Builder[Role] {
	return model.Query[Role]().WhereEq("guard_name", p.panel.ID()).WhereIn("team_id", teams(ctx))
}

// search finds the first roles of the panel's guard that ctx sees whose name
// holds text, by name.
func (p *Plugin[U]) search(ctx context.Context, text string) ([]schema.SelectOption, error) {
	roles, err := p.inScope(ctx).WhereContains("name", text).OrderBy("name").Limit(found).Get(ctx)

	return optionsOf(roles), err
}

// labels names the roles whose keys are keys, of those that ctx sees.
func (p *Plugin[U]) labels(ctx context.Context, keys []string) ([]schema.SelectOption, error) {
	roles, err := p.inScope(ctx).WhereIn("id", idsOf(keys)).OrderBy("name").Get(ctx)

	return optionsOf(roles), err
}

func optionsOf(roles []Role) []schema.SelectOption {
	options := make([]schema.SelectOption, len(roles))
	for i, role := range roles {
		options[i] = schema.SelectOption{Value: strconv.FormatInt(role.ID, 10), Label: role.Name}
	}

	return options
}

// holdersOf selects the keys of the users who hold any of the roles whose
// keys are roles, in the panel's guard and the request's team. Spatie keeps a
// user's key as text, which PostgreSQL compares with an integer key once
// cast.
func (p *Plugin[U]) holdersOf(ctx context.Context, roles []string) *db.Query {
	holders := p.assignments(ctx).WhereIn("model_has_roles.role_id", idsOf(roles))
	if db.From(ctx).Dialect() == db.Postgres && isInteger(keyType[U]()) {
		return holders.SelectRaw("CAST(model_has_roles.model_id AS BIGINT)")
	}

	return holders.Select("model_has_roles.model_id")
}

func keyType[U any]() reflect.Type {
	field, err := model.KeyField(reflect.TypeFor[U]())
	if err != nil {
		return nil
	}

	return field.Type
}

func isInteger(t reflect.Type) bool {
	return t != nil && t.Kind() >= reflect.Int && t.Kind() <= reflect.Uint64
}

// roleNames returns the names of the roles of each user of a page of the
// users list, joined, by route key, in the panel's guard and the request's
// team.
func (p *Plugin[U]) roleNames(ctx context.Context, users *halogen.Resource[U, U], keys []string) (map[string]any, error) {
	ids, err := userKeys(ctx, users, keys)
	if err != nil {
		return nil, err
	}
	routeKeys := make(map[string]string, len(ids))
	for routeKey, id := range ids {
		routeKeys[id] = routeKey
	}
	type assigned struct {
		User string `db:"model_id"`
		Name string `db:"name"`
	}
	rows, err := p.assignments(ctx).
		Join("roles", "roles.id", "=", "model_has_roles.role_id").
		WhereIn("model_has_roles.model_id", slices.Collect(maps.Keys(routeKeys))).
		WhereIn("roles.team_id", teams(ctx)).
		OrderBy("roles.name").
		Select("model_has_roles.model_id", "roles.name").
		Get[assigned](ctx)
	if err != nil {
		return nil, err
	}
	names := map[string][]string{}
	for _, row := range rows {
		names[routeKeys[row.User]] = append(names[routeKeys[row.User]], row.Name)
	}
	values := make(map[string]any, len(names))
	for key, held := range names {
		values[key] = strings.Join(held, ", ")
	}

	return values, nil
}

// userKeys maps the route keys of users to the users' keys, which Spatie's
// assignments hold, for those that the resource's scope reaches.
func userKeys[U auth.Authenticatable](ctx context.Context, users *halogen.Resource[U, U], routeKeys []string) (map[string]string, error) {
	keys := make(map[string]string, len(routeKeys))
	column, key := routeKeyColumn[U]()
	if column == key {
		for _, routeKey := range routeKeys {
			keys[routeKey] = routeKey
		}
		return keys, nil
	}
	query, err := users.ScopedQuery(ctx)
	if err != nil {
		return nil, err
	}
	found, err := query.WhereIn(column, routeKeys).Get(ctx)
	if err != nil {
		return nil, err
	}
	for _, user := range found {
		routeKey, err := model.RouteKey(&user, "")
		if err != nil {
			return nil, err
		}
		keys[fmt.Sprint(routeKey)] = user.AuthIdentifier()
	}

	return keys, nil
}

// routeKeyColumn returns the column of U's route key, the one that its
// RouteKeyName names or else its key's, and the column of its key.
func routeKeyColumn[U any]() (route, key string) {
	key = "id"
	if field, err := model.KeyField(reflect.TypeFor[U]()); err == nil {
		key = str.Snake(field.Name)
		if column, _, _ := strings.Cut(field.Tag.Get("db"), ","); column != "" && column != "-" {
			key = column
		}
	}
	if named, ok := any(new(U)).(interface{ RouteKeyName() string }); ok {
		return named.RouteKeyName(), key
	}

	return key, key
}

// idsOf returns the role keys among keys, leaving out any that names none.
func idsOf(keys []string) []int64 {
	ids := make([]int64, 0, len(keys))
	for _, key := range keys {
		if id, err := strconv.ParseInt(key, 10, 64); err == nil {
			ids = append(ids, id)
		}
	}

	return ids
}
