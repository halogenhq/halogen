// Package savedviews keeps the views that users save of a panel's lists, in
// a table of the application's database that halogen:install
// --saved-views writes.
package savedviews

import (
	"context"
	"slices"

	"go.laravel.com/db"
	"go.laravel.com/str"

	"halogenhq.dev/halogen/internal/dialect"
	"halogenhq.dev/halogen/schema"
)

// Views keeps users' views of the lists in a table of the application's
// database, which a panel takes with SavedViews.
type Views struct {
	table string
}

// New returns the views kept in table, such as "saved_views", whose columns
// are id (a ULID), user_id, panel, resource, name, state (JSON), shared,
// is_default, created_at and updated_at.
func New(table string) *Views {
	return &Views{table: table}
}

// View is a view that a user saves of a list.
type View struct {
	// Name is the view's name in the Views menu.
	Name string
	// State is the list's query and layout that the view applies.
	State schema.TableState
	// Shared shares the view with every user of the list.
	Shared bool
	// IsDefault applies the view when the user opens the list without a
	// query, in place of their other default view of it.
	IsDefault bool
}

// Changes are what an update changes of a view: each field that isn't nil.
type Changes struct {
	Name      *string
	State     *schema.TableState
	Shared    *bool
	IsDefault *bool
}

// Listed is a view with the slug of the resource whose list it is of.
type Listed struct {
	Resource string
	View     schema.SavedView
}

type row struct {
	ID        string
	UserID    string
	Resource  string
	Name      string
	State     db.JSON[schema.TableState]
	Shared    bool
	IsDefault bool
}

func (v *Views) list(scope, resource string) *db.Query {
	return db.Table(v.table).WhereEq("panel", scope).WhereEq("resource", resource)
}

func (v *Views) mine(user, scope, resource string) *db.Query {
	return v.list(scope, resource).WhereEq("user_id", user)
}

// ForgetUser deletes user's views in every panel, and returns how many.
func (v *Views) ForgetUser(ctx context.Context, user string) (int64, error) {
	return db.Table(v.table).WhereEq("user_id", user).Delete(ctx)
}

// HasTable reports whether the database on ctx has the table that keeps the
// views.
func (v *Views) HasTable(ctx context.Context) (bool, error) {
	return db.From(ctx).Schema().HasTable(ctx, v.table)
}

// List returns user's views of the list and those that others share, the
// user's first, each by name.
func (v *Views) List(ctx context.Context, user, scope, resource string) ([]schema.SavedView, error) {
	listed, err := seen(ctx, v.list(scope, resource), user)
	if err != nil {
		return nil, err
	}
	views := make([]schema.SavedView, len(listed))
	for i, view := range listed {
		views[i] = view.View
	}

	return views, nil
}

// ListAll returns user's views of every list of scope and those that others
// share, the user's first, each by name.
func (v *Views) ListAll(ctx context.Context, user, scope string) ([]Listed, error) {
	return seen(ctx, db.Table(v.table).WhereEq("panel", scope), user)
}

func seen(ctx context.Context, views *db.Query, user string) ([]Listed, error) {
	rows, err := views.
		WhereGroup(func(q *db.Query) *db.Query { return q.WhereEq("user_id", user).OrWhereEq("shared", true) }).
		OrderBy("name").
		OrderBy("id").
		Get[row](ctx)
	if err != nil {
		return nil, err
	}
	listed := make([]Listed, len(rows))
	for i, r := range rows {
		listed[i] = Listed{Resource: r.Resource, View: r.view(user)}
	}
	slices.SortStableFunc(listed, func(a, b Listed) int {
		switch {
		case a.View.IsOwn == b.View.IsOwn:
			return 0
		case a.View.IsOwn:
			return -1
		default:
			return 1
		}
	})

	return listed, nil
}

// Default returns user's default view of the list, and false when they have
// none.
func (v *Views) Default(ctx context.Context, user, scope, resource string) (schema.SavedView, bool, error) {
	rows, err := v.mine(user, scope, resource).WhereEq("is_default", true).Limit(1).Get[row](ctx)
	if err != nil || len(rows) == 0 {
		return schema.SavedView{}, false, err
	}

	return rows[0].view(user), true, nil
}

// Create saves view as user's view of the list, and returns its ID.
func (v *Views) Create(ctx context.Context, user, scope, resource string, view View) (string, error) {
	if view.IsDefault {
		if err := v.clearDefault(ctx, user, scope, resource); err != nil {
			return "", err
		}
	}
	id, now := str.ULID(), dialect.Now(ctx)
	err := db.Table(v.table).Insert(ctx, db.Values{
		"id":         id,
		"user_id":    user,
		"panel":      scope,
		"resource":   resource,
		"name":       view.Name,
		"state":      db.NewJSON(view.State),
		"shared":     view.Shared,
		"is_default": view.IsDefault,
		"created_at": now,
		"updated_at": now,
	})

	return id, err
}

// Update changes user's view id of the list, and reports whether they have
// it: another user's view, shared or not, is theirs alone to change.
func (v *Views) Update(ctx context.Context, user, scope, resource, id string, changes Changes) (bool, error) {
	exists, err := v.mine(user, scope, resource).WhereEq("id", id).Exists(ctx)
	if err != nil || !exists {
		return false, err
	}
	if changes.IsDefault != nil && *changes.IsDefault {
		if err := v.clearDefault(ctx, user, scope, resource); err != nil {
			return false, err
		}
	}
	values := db.Values{"updated_at": dialect.Now(ctx)}
	if changes.Name != nil {
		values["name"] = *changes.Name
	}
	if changes.State != nil {
		values["state"] = db.NewJSON(*changes.State)
	}
	if changes.Shared != nil {
		values["shared"] = *changes.Shared
	}
	if changes.IsDefault != nil {
		values["is_default"] = *changes.IsDefault
	}
	_, err = v.mine(user, scope, resource).WhereEq("id", id).Update(ctx, values)

	return true, err
}

// Delete removes user's view id of the list, and reports whether they had
// it.
func (v *Views) Delete(ctx context.Context, user, scope, resource, id string) (bool, error) {
	rows, err := v.mine(user, scope, resource).WhereEq("id", id).Delete(ctx)

	return rows > 0, err
}

func (v *Views) clearDefault(ctx context.Context, user, scope, resource string) error {
	_, err := v.mine(user, scope, resource).WhereEq("is_default", true).Update(ctx, db.Values{"is_default": false})

	return err
}

func (r row) view(user string) schema.SavedView {
	return schema.SavedView{
		ID:        r.ID,
		IsDefault: r.IsDefault,
		IsOwn:     r.UserID == user,
		Name:      r.Name,
		Shared:    r.Shared,
		State:     r.State.V,
	}
}
