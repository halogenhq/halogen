package featureflags

import (
	"context"
	"fmt"
	"slices"
	"strings"

	"go.laravel.com/feature"
	"go.laravel.com/lang"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"
)

// Flag is a flag that the application defines, with how many stored values are
// on and off.
type Flag struct {
	// ID is the name as a URL holds it.
	ID   string `json:"id"`
	Name string `json:"name"`
	// Scopes is what the flag can be on for.
	Scopes []string `json:"scopes"`
	State  State    `json:"state"`
	// On and Off are nil where the store lists no values, or the flag has
	// others.
	On  *int `json:"on"`
	Off *int `json:"off"`
	// HasHolders is whether the flag can be on for a record that the user
	// picks.
	HasHolders   bool `json:"has_holders"`
	IsChangeable bool `json:"is_changeable"`
}

// stored returns how many values are stored, or false where nothing tells.
func (f *Flag) stored() (int, bool) {
	if f.On == nil || f.Off == nil {
		return 0, false
	}

	return *f.On + *f.Off, true
}

// idOf leaves a name such as new-editor as it is, and escapes what a URL's
// segment can't hold.
func idOf(name string) string {
	var id strings.Builder
	for _, b := range []byte(name) {
		if b == '-' || b == '_' || '0' <= b && b <= '9' || 'A' <= b && b <= 'Z' || 'a' <= b && b <= 'z' {
			id.WriteByte(b)
		} else {
			fmt.Fprintf(&id, "~%02X", b)
		}
	}

	return id.String()
}

func flagOf(ctx context.Context, id string) (feature.Definition, bool) {
	flags := feature.Defined(ctx)
	at := slices.IndexFunc(flags, func(flag feature.Definition) bool { return idOf(flag.Name()) == id })
	if at < 0 {
		return nil, false
	}

	return flags[at], true
}

func namesOf(flags []feature.Definition) []string {
	names := make([]string, len(flags))
	for i, flag := range flags {
		names[i] = flag.Name()
	}

	return names
}

// flags lists the flags that the application defines, by name. It checks none,
// which would store a value.
type flags[U User] struct{ plugin *Plugin[U] }

// Capabilities returns the column that the list sorts by, and that it searches
// the names.
func (flags[U]) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"id"}, Searchable: true}
}

// Records returns the page of flags that query asks for.
func (s flags[U]) Records(ctx context.Context, query halogen.SourceQuery, _ *U) (halogen.SourcePage[Flag], error) {
	defined := slices.DeleteFunc(slices.Clone(feature.Defined(ctx)), func(flag feature.Definition) bool {
		return !strings.Contains(strings.ToLower(flag.Name()), strings.ToLower(query.Search))
	})
	slices.SortFunc(defined, func(a, b feature.Definition) int { return strings.Compare(idOf(a.Name()), idOf(b.Name())) })
	if len(query.Sort) > 0 && query.Sort[0].Descending {
		slices.Reverse(defined)
	}
	from := min(query.Offset(), len(defined))
	rows, err := s.read(ctx, defined[from:min(from+query.PerPage, len(defined))])

	return halogen.SourcePage[Flag]{Rows: rows, Total: new(len(defined))}, err
}

// Find returns the flag whose ID is key, or nil.
func (s flags[U]) Find(ctx context.Context, key string, _ *U) (*Flag, error) {
	flag, ok := flagOf(ctx, key)
	if !ok {
		return nil, nil
	}
	found, err := s.read(ctx, []feature.Definition{flag})
	if err != nil {
		return nil, err
	}

	return &found[0], nil
}

// Exists reports whether the application defines a flag whose ID is key.
func (flags[U]) Exists(ctx context.Context, key string) (bool, error) {
	_, ok := flagOf(ctx, key)

	return ok, nil
}

func (s flags[U]) read(ctx context.Context, defined []feature.Definition) ([]Flag, error) {
	onStore, kept, err := storeOf(ctx)
	if err != nil {
		return nil, err
	}
	var counted map[string]counts
	if kept.isListed() {
		if counted, err = kept.counts(onStore, namesOf(defined)); err != nil {
			return nil, err
		}
	}
	read := make([]Flag, len(defined))
	for i, definition := range defined {
		flag := Flag{ID: idOf(definition.Name()), Name: definition.Name(), Scopes: []string{}, State: StateUnknown}
		if at := s.plugin.scopeAt(definition); at >= 0 {
			flag.Scopes, flag.HasHolders = append(flag.Scopes, s.plugin.scopes[at].label(ctx)), true
		} else if definition.IsGlobal() {
			flag.Scopes = append(flag.Scopes, lang.Get(ctx, "The whole application"))
		}
		of := counted[flag.Name]
		if kept.isListed() {
			flag.State = of.state()
		}
		if _, isOnOrOff := takenBy(definition); !isOnOrOff {
			flag.State = StateOther
		}
		if kept.isListed() && flag.State != StateOther {
			flag.On, flag.Off = &of.on, &of.off
		}
		flag.IsChangeable = kept.isKept && flag.State != StateOther && len(flag.Scopes) > 0
		read[i] = flag
	}

	return read, nil
}

func (p *Plugin[U]) flagsResource() *halogen.StoreResource[Flag, U] {
	return halogen.NewStoreResource(flags[U]{p}, func(f *Flag) *string { return &f.ID }).
		Slug("feature-flags").
		Policy(policy[Flag](p.viewAny)).
		ModelLabel("feature flag").
		PluralModelLabel("feature flags").
		NavigationLabel("Feature flags").
		NavigationIcon(schema.IconFlag).
		NavigationSort(6).
		RecordTitleAttribute(func(f *Flag) *string { return &f.Name }).
		WithoutCreatePage().
		WithoutEditPage().
		PageHeadingFunc(func(ctx context.Context, _ halogen.RecordLessPage, _ *U) (schema.PageHeading, error) {
			_, kept, err := storeOf(ctx)

			return subheading(kept.notice), err
		}).
		RecordHeadingFunc(func(ctx context.Context, _ schema.Operation, _ *U, flag *Flag) (schema.PageHeading, error) {
			switch {
			case flag.State == StateOther:
				return subheading(lang.Get(ctx, "Its values aren't on or off, so you can see them here and change them in code.")), nil
			case len(flag.Scopes) == 0:
				return subheading(lang.Get(ctx, "You can't change this flag here, because the plugin isn't told whom it's for.")), nil
			}
			_, kept, err := storeOf(ctx)

			return subheading(kept.notice), err
		}).
		Table(func(f *Flag) *table.Table {
			return table.New(
				table.NewTextColumn(&f.Name).Label("Flag").Searchable(),
				table.NewTextColumn(&f.Scopes).Label("For").Placeholder("Unknown"),
				table.NewTextColumn(&f.State).Label("State").Badge().Labels(stateLabels()...).Colors(stateColors...),
				table.NewTextColumn(&f.On).Label("On").Numeric(0).Placeholder("–"),
				table.NewTextColumn(&f.Off).Label("Off").Numeric(0).Placeholder("–"),
			).
				EmptyStateHeading("No feature flags").
				EmptyStateDescription("A flag shows here once the application defines it.").
				EmptyStateIcon(schema.IconFlag).
				Paginated(25, 50, 100)
		}).
		Infolist(func(f *Flag) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&f.State).Label("State").Badge().Labels(stateLabels()...).Colors(stateColors...),
				entries.NewTextEntry(&f.Scopes).Label("For").Placeholder("Unknown"),
				entries.NewTextEntry(&f.On).Label("On").Numeric(0).Placeholder("–"),
				entries.NewTextEntry(&f.Off).Label("Off").Numeric(0).Placeholder("–"),
			)
		}).
		RecordActions(action.NewViewAction()).
		ViewHeaderActions(
			action.NewRecordAction(TurnOnFor[U]{switchOne[U]{p, StateOn}}),
			action.NewRecordAction(TurnOffFor[U]{switchOne[U]{p, StateOff}}),
			action.NewRecordAction(TurnOn[U]{switchApplication[U]{StateOn}}),
			action.NewRecordAction(TurnOff[U]{switchApplication[U]{StateOff}}),
			action.NewRecordAction(Forget[U]{switchApplication[U]{}}),
			action.NewActionGroup(
				action.NewRecordAction(TurnOnStored[U]{switchStored[U]{p, StateOn}}),
				action.NewRecordAction(TurnOffStored[U]{switchStored[U]{p, StateOff}}),
				action.NewRecordAction(ForgetStored[U]{switchStored[U]{p, ""}}),
			),
		).
		FooterWidgets(widgets.New(ValuesOfFlag[U]{}).On(widgets.PageView))
}

func subheading(text string) schema.PageHeading {
	if text == "" {
		return schema.PageHeading{}
	}

	return schema.PageHeading{Subheading: &text}
}
