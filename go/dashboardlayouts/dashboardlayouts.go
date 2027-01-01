// Package dashboardlayouts keeps how each user arranges a panel's
// dashboards, in a table of the application's database that halogen:install
// --dashboard-layouts writes.
package dashboardlayouts

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"

	"go.laravel.com/db"
	"go.laravel.com/str"

	"halogenhq.dev/halogen/internal/dialect"
	"halogenhq.dev/halogen/schema"
)

// Layouts keeps the users' dashboard layouts in a table of the
// application's database, which a panel takes with DashboardLayouts.
type Layouts struct {
	table string
}

// New returns the layouts kept in table, such as "dashboard_layouts", whose
// columns are id (a ULID), user_id, panel, dashboard, widgets (JSON),
// created_at and updated_at, with a unique index over user_id, panel and
// dashboard.
func New(table string) *Layouts {
	return &Layouts{table: table}
}

// Widget is a widget as a layout keeps it.
type Widget struct {
	// Name is the widget's name.
	Name string `json:"name"`
	// ColumnSpan is the width that the user chose, or nil for the widget's
	// own.
	ColumnSpan *schema.ColumnSpan `json:"columnSpan,omitzero"`
	// Hidden is whether the user removed the widget.
	Hidden bool `json:"hidden,omitzero"`
}

type row struct {
	Widgets db.JSON[jsontext.Value]
}

// HasTable reports whether the database on ctx has the table that keeps the
// layouts.
func (l *Layouts) HasTable(ctx context.Context) (bool, error) {
	return db.From(ctx).Schema().HasTable(ctx, l.table)
}

// Get returns user's layout of the dashboard at path below the panel, "" for
// its home, and false when they have none.
func (l *Layouts) Get(ctx context.Context, user, scope, path string) ([]Widget, bool, error) {
	rows, err := l.own(user, scope, path).Limit(1).Get[row](ctx)
	if err != nil || len(rows) == 0 {
		return nil, false, err
	}

	return read(rows[0].Widgets.V), true, nil
}

// Put stores widgets as user's layout of the dashboard.
func (l *Layouts) Put(ctx context.Context, user, scope, path string, widgets []Widget) error {
	now := dialect.Now(ctx)
	_, err := db.Table(l.table).Upsert(ctx, []db.Values{{
		"id":         str.ULID(),
		"user_id":    user,
		"panel":      scope,
		"dashboard":  path,
		"widgets":    db.NewJSON(widgets),
		"created_at": now,
		"updated_at": now,
	}}, []string{"user_id", "panel", "dashboard"}, []string{"widgets", "updated_at"})

	return err
}

// Delete drops user's layout of the dashboard.
func (l *Layouts) Delete(ctx context.Context, user, scope, path string) error {
	_, err := l.own(user, scope, path).Delete(ctx)

	return err
}

// ForgetUser deletes user's layouts, and returns how many.
func (l *Layouts) ForgetUser(ctx context.Context, user string) (int64, error) {
	return db.Table(l.table).WhereEq("user_id", user).Delete(ctx)
}

func (l *Layouts) own(user, scope, path string) *db.Query {
	return db.Table(l.table).WhereEq("user_id", user).WhereEq("panel", scope).WhereEq("dashboard", path)
}

// An entry that no layout has is dropped, rather than failing its dashboard.
func read(stored jsontext.Value) []Widget {
	var entries []jsontext.Value
	if err := json.Unmarshal(stored, &entries); err != nil {
		return nil
	}
	widgets := make([]Widget, 0, len(entries))
	for _, entry := range entries {
		var kept struct {
			Name       *string        `json:"name"`
			ColumnSpan jsontext.Value `json:"columnSpan"`
			Hidden     jsontext.Value `json:"hidden"`
		}
		if err := json.Unmarshal(entry, &kept); err != nil || kept.Name == nil {
			continue
		}
		widget := Widget{Name: *kept.Name, Hidden: string(kept.Hidden) == "true"}
		var span schema.ColumnSpan
		if kept.ColumnSpan.Kind() != jsontext.KindNull && json.Unmarshal(kept.ColumnSpan, &span) == nil {
			widget.ColumnSpan = &span
		}
		widgets = append(widgets, widget)
	}

	return widgets
}
