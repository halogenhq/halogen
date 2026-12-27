package featureflags

import (
	"context"
	"slices"
	"strconv"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/feature"
	"go.laravel.com/lang"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"
)

// How Laravel stores the whole application, and whoever isn't signed in.
var (
	application = feature.Global{}.FeatureScope()
	guests      = "__laravel_null"
)

// StoredValue is what Laravel stored of a flag for one scope.
type StoredValue struct {
	ID   string `json:"id"`
	Flag string `json:"flag"`
	// Scope is as Laravel stores it, such as "User|42".
	Scope string `json:"scope"`
	// Holder is the title of the record, or the scope where the user may not
	// view the record or none is left.
	Holder    string `json:"holder"`
	HolderURL string `json:"holder_url"`
	State     State  `json:"state"`
	// Value is the JSON of a value that isn't on or off.
	Value        string     `json:"value"`
	IsChangeable bool       `json:"is_changeable"`
	UpdatedAt    *time.Time `json:"updated_at"`
}

type valueRow struct {
	ID                 int64
	Name, Scope, Value string
	UpdatedAt          *time.Time
}

// storedValues lists the values in Laravel's table, of the flags that the
// application still defines.
type storedValues[U User] struct{ plugin *Plugin[U] }

// Capabilities returns the columns that the table sorts and filters by, and
// that it searches whom each value is for.
func (storedValues[U]) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"id", "updated_at"}, Searchable: true, Filterable: []string{"flag", "state"}}
}

// Records returns the page of values that query asks for.
func (s storedValues[U]) Records(ctx context.Context, query halogen.SourceQuery, _ *U) (halogen.SourcePage[StoredValue], error) {
	page := halogen.SourcePage[StoredValue]{Total: new(0)}
	onStore, kept, err := storeOf(ctx)
	if err != nil || !kept.isListed() {
		return page, err
	}
	names := namesOf(feature.Defined(ctx))
	if flag := query.Filters["flag"].Value; flag != "" {
		names = slices.DeleteFunc(names, func(name string) bool { return name != flag })
	}
	counted, err := kept.counts(onStore, names)
	if err != nil {
		return page, err
	}
	state := State(query.Filters["state"].Value)
	rows := db.Table(kept.table).WhereIn("name", names)
	switch state {
	case StateOn:
		rows = rows.WhereEq("value", "true")
	case StateOff:
		rows = rows.WhereEq("value", "false")
	case StateOther:
		rows = rows.WhereNotIn("value", []string{"true", "false"})
	}
	if query.Search == "" {
		for _, of := range counted {
			*page.Total += of.of(state)
		}
	} else {
		var scopes []string
		for _, scope := range s.plugin.scopes {
			found, err := scope.search(ctx, query.Search)
			if err != nil {
				return page, err
			}
			for _, holder := range found {
				scopes = append(scopes, holder.stored)
			}
		}
		rows = rows.WhereGroup(func(q *db.Query) *db.Query {
			return q.WhereContains("scope", query.Search).OrWhereGroup(func(q *db.Query) *db.Query { return q.WhereIn("scope", scopes) })
		})
		if *page.Total, err = rows.Count(onStore); err != nil {
			return page, err
		}
	}
	for _, level := range query.Sort {
		if level.Descending {
			rows = rows.OrderByDesc(level.Name)
		} else {
			rows = rows.OrderBy(level.Name)
		}
	}
	found, err := rows.Offset(query.Offset()).Limit(query.PerPage).Get[valueRow](onStore)
	if err != nil {
		return page, err
	}
	page.Rows, err = s.read(ctx, found, counted)

	return page, err
}

// Find returns the value whose ID is key, or nil.
func (s storedValues[U]) Find(ctx context.Context, key string, _ *U) (*StoredValue, error) {
	onStore, kept, row, err := s.row(ctx, key)
	if err != nil || row == nil {
		return nil, err
	}
	counted, err := kept.counts(onStore, []string{row.Name})
	if err != nil {
		return nil, err
	}
	read, err := s.read(ctx, []valueRow{*row}, counted)
	if err != nil {
		return nil, err
	}

	return &read[0], nil
}

// Exists reports whether a value's ID is key.
func (s storedValues[U]) Exists(ctx context.Context, key string) (bool, error) {
	_, _, row, err := s.row(ctx, key)

	return row != nil, err
}

func (s storedValues[U]) row(ctx context.Context, key string) (context.Context, store, *valueRow, error) {
	onStore, kept, err := storeOf(ctx)
	id, invalid := strconv.ParseInt(key, 10, 64)
	if err != nil || !kept.isListed() || invalid != nil {
		return onStore, kept, nil, err
	}
	rows, err := db.Table(kept.table).WhereEq("id", id).WhereIn("name", namesOf(feature.Defined(ctx))).Limit(1).Get[valueRow](onStore)
	if err != nil || len(rows) == 0 {
		return onStore, kept, nil, err
	}

	return onStore, kept, &rows[0], nil
}

func (s storedValues[U]) read(ctx context.Context, rows []valueRow, counted map[string]counts) ([]StoredValue, error) {
	scopes := make([]string, len(rows))
	for i, row := range rows {
		scopes[i] = row.Scope
	}
	named, err := s.plugin.named(ctx, scopes)
	if err != nil {
		return nil, err
	}
	read := make([]StoredValue, len(rows))
	for i, row := range rows {
		value := StoredValue{
			ID: strconv.FormatInt(row.ID, 10), Flag: row.Name, Scope: row.Scope, Holder: row.Scope, State: stateOf(row.Value), UpdatedAt: row.UpdatedAt,
		}
		if value.State == StateOther {
			value.Value = row.Value
		}
		flag, _ := feature.Find(ctx, row.Name)
		taken, isOnOrOff := takenBy(flag)
		canChange := false
		if holder, ok := named[row.Scope]; ok {
			value.Holder, value.HolderURL = holder.link.Title, holder.link.URL
			canChange = holder.takes == taken
		} else if row.Scope == application {
			value.Holder, canChange = lang.Get(ctx, "The whole application"), flag.IsGlobal()
		} else if row.Scope == guests {
			value.Holder = lang.Get(ctx, "Guests")
		}
		value.IsChangeable = canChange && isOnOrOff && counted[row.Name].other == 0
		read[i] = value
	}

	return read, nil
}

// The table of a flag's page, which has no place in the sidebar.
func (p *Plugin[U]) valuesResource() *halogen.StoreResource[StoredValue, U] {
	return halogen.NewStoreResource(storedValues[U]{p}, func(v *StoredValue) *string { return &v.ID }).
		Slug("feature-flag-values").
		Policy(policy[StoredValue](p.viewAny)).
		ModelLabel("stored value").
		PluralModelLabel("stored values").
		RecordTitleAttribute(func(v *StoredValue) *string { return &v.Holder }).
		WithoutNavigation().
		WithoutCreatePage().
		WithoutEditPage().
		WithoutViewPage().
		Table(func(v *StoredValue) *table.Table {
			return table.New(
				table.NewTextColumn(&v.Holder).Label("For").Searchable().
					URLFunc(func(_ context.Context, v *StoredValue) (string, error) { return v.HolderURL, nil }),
				table.NewTextColumn(&v.Flag).Label("Flag"),
				table.NewTextColumn(&v.State).Label("State").Badge().Labels(stateLabels()...).Colors(stateColors...).
					DescriptionFunc(func(_ context.Context, v *StoredValue) string { return v.Value }),
				table.NewTextColumn(&v.UpdatedAt).Label("Changed").Since().Sortable(),
			).
				DefaultSort(&v.UpdatedAt, table.SortDirectionDesc).
				Filters(
					table.NewSelectFilter(&v.Flag).Label("Flag").OptionsFunc(func(ctx context.Context, _ *U) ([]schema.SelectOption, error) {
						var options []schema.SelectOption
						for _, name := range namesOf(feature.Defined(ctx)) {
							options = append(options, schema.SelectOption{Value: name, Label: name})
						}

						return options, nil
					}),
					table.NewSelectFilter(&v.State).Label("State").EnumOptions(StateOn, StateOff, StateOther),
				).
				EmptyStateHeading("No stored values").
				EmptyStateDescription("The flag's rule decides at the first check, and its answer shows here.").
				EmptyStateIcon(schema.IconFlag).
				Paginated(10, 25, 50)
		}).
		RecordActions(
			action.NewRecordAction(TurnValueOn[U]{switchValue[U]{p, StateOn}}),
			action.NewRecordAction(TurnValueOff[U]{switchValue[U]{p, StateOff}}),
			action.NewRecordAction(ForgetValue[U]{switchValue[U]{p, ""}}),
		)
}

// ValuesOfFlag is the stored values of the page's flag. A store has no query
// that could keep the table to them, so it opens on a filter.
type ValuesOfFlag[U User] struct{}

// Heading titles the table.
func (ValuesOfFlag[U]) Heading(ctx context.Context, _ *widgets.Context[U, struct{}]) string {
	return lang.Get(ctx, "Stored values")
}

// Content filters the table by the page's flag.
func (ValuesOfFlag[U]) Content(ctx context.Context, c *widgets.Context[U, struct{}]) (*widgets.TableWidget[StoredValue], error) {
	values := widgets.NewTableWidget[StoredValue]().RecordActions()
	if flag, ok := flagOf(ctx, c.RecordKey()); ok {
		values = values.Filter("flag", flag.Name())
	}

	return values, nil
}
