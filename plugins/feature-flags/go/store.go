package featureflags

import (
	"cmp"
	"context"

	"go.laravel.com/config"
	"go.laravel.com/db"
	"go.laravel.com/lang"
	"go.laravel.com/schema"
)

// store is where the application's configuration says that Laravel keeps the
// values. Only a table of the database can be listed.
type store struct {
	table string
	// notice says why the page lists no values, or can't change any.
	notice string
	// isKept is whether a value outlives the process, so that a change means
	// something.
	isKept bool
}

// storeOf returns the store and the context of its connection.
func storeOf(ctx context.Context) (context.Context, store, error) {
	features := config.From(ctx).Features
	switch features.Store {
	case "", "database":
	case "memory":
		return ctx, store{notice: lang.Get(ctx, "The flags' values are in memory, so there's nothing to change here.")}, nil
	default:
		return ctx, store{isKept: true, notice: lang.Get(ctx, "The application's store can't list who has a flag. You can still turn it on or off.")}, nil
	}
	if features.Connection != "" {
		ctx = db.Connection(ctx, features.Connection)
	}
	kept := store{isKept: true, table: cmp.Or(features.Table, "features")}
	exists, err := schema.HasTable(ctx, kept.table)
	if err == nil && !exists {
		kept.notice = lang.Get(ctx, "The database has no [:table] table. Run the migration that creates it.", "table", kept.table)
	}

	return ctx, kept, err
}

func (s store) isListed() bool { return s.notice == "" }

// counts are how many of a flag's stored values are on, off or something else.
type counts struct{ on, off, other int }

func (c counts) of(state State) int {
	switch state {
	case StateOn:
		return c.on
	case StateOff:
		return c.off
	case StateOther:
		return c.other
	}

	return c.on + c.off + c.other
}

func (c counts) state() State {
	switch {
	case c.other > 0:
		return StateOther
	case c.on > 0 && c.off > 0:
		return StateMixed
	case c.on > 0:
		return StateOn
	case c.off > 0:
		return StateOff
	}

	return StateUnchecked
}

// counts reads those of the flags in one pass over the table, which has no
// index on what is stored. A flag without values has none.
func (s store) counts(ctx context.Context, flags []string) (map[string]counts, error) {
	rows, err := db.Table(s.table).WhereIn("name", flags).GroupBy("name").
		SelectRaw("name, count(*) as stored, sum(case when value = 'true' then 1 else 0 end) as is_on, sum(case when value = 'false' then 1 else 0 end) as is_off").
		Get[struct {
		Name                string
		Stored, IsOn, IsOff int
	}](ctx)
	if err != nil {
		return nil, err
	}
	counted := make(map[string]counts, len(rows))
	for _, row := range rows {
		counted[row.Name] = counts{on: row.IsOn, off: row.IsOff, other: row.Stored - row.IsOn - row.IsOff}
	}

	return counted, nil
}

// stateFor returns what is stored of the flag for scope, or "" for nothing.
func stateFor(ctx context.Context, flag, scope string) (State, error) {
	ctx, kept, err := storeOf(ctx)
	if err != nil || !kept.isListed() {
		return "", err
	}
	values, err := db.Table(kept.table).WhereEq("name", flag).WhereEq("scope", scope).Limit(1).Pluck[string](ctx, "value")
	if err != nil || len(values) == 0 {
		return "", err
	}

	return stateOf(values[0]), nil
}
