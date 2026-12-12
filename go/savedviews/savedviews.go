// Package savedviews keeps the views that users save of a panel's lists, in
// a table of the application's database that halogen:install
// --saved-views writes.
package savedviews

import (
	"context"
	"slices"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/str"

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

// row is a view as the table keeps it.
type row struct {
	ID        string
	UserID    string
	Name      string
	State     db.JSON[schema.TableState]
	Shared    bool
	IsDefault bool
}

// list is the query of the views of the list resource in scope, a panel's
// path, with its tenant's key under a tenant.
func (v *Views) list(scope, resource string) *db.Query {
	return db.Table(v.table).WhereEq("panel", scope).WhereEq("resource", resource)
}

// mine is the query of user's own views of the list.
func (v *Views) mine(user, scope, resource string) *db.Query {
	return v.list(scope, resource).WhereEq("user_id", user)
}

// HasTable reports whether the database on ctx has the table that keeps the
// views.
func (v *Views) HasTable(ctx context.Context) (bool, error) {
	return db.From(ctx).Schema().HasTable(ctx, v.table)
}

// List returns user's views of the list and those that others share, the
// user's first, each by name.
func (v *Views) List(ctx context.Context, user, scope, resource string) ([]schema.SavedView, error) {
	rows, err := v.list(scope, resource).
		WhereGroup(func(q *db.Query) *db.Query { return q.WhereEq("user_id", user).OrWhereEq("shared", true) }).
		OrderBy("name").
		OrderBy("id").
		Get[row](ctx)
	if err != nil {
		return nil, err
	}
	views := make([]schema.SavedView, len(rows))
	for i, r := range rows {
		views[i] = r.view(user)
	}
	slices.SortStableFunc(views, func(a, b schema.SavedView) int {
		switch {
		case a.IsOwn == b.IsOwn:
			return 0
		case a.IsOwn:
			return -1
		default:
			return 1
		}
	})

	return views, nil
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
	id, now := str.ULID(), v.now(ctx)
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
	values := db.Values{"updated_at": v.now(ctx)}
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

// clearDefault takes the default off user's views of the list, which a view
// that becomes their default takes the place of.
func (v *Views) clearDefault(ctx context.Context, user, scope, resource string) error {
	_, err := v.mine(user, scope, resource).WhereEq("is_default", true).Update(ctx, db.Values{"is_default": false})

	return err
}

// now is the time that a write stamps, to the connection's precision.
func (v *Views) now(ctx context.Context) time.Time {
	return date.Now(ctx).UTC().Truncate(db.From(ctx).TimePrecision())
}

// view returns r as user sees it.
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
