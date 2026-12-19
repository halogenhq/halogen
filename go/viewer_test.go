package halogen

import (
	"context"
	"encoding/json/jsontext"
	"slices"
	"strconv"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/internal/accountflows"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/tenant"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/schema"
)

type deskUser struct {
	ID   int64  `json:"id"`
	Desk string `json:"-"`
}

func (u deskUser) AuthIdentifier() string  { return strconv.FormatInt(u.ID, 10) }
func (deskUser) AuthPassword() string      { return "" }
func (deskUser) AuthRememberToken() string { return "" }

// A feeTable is a resource whose fee only the editors' desk sees. It counts how often a request asks.
type feeTable struct {
	*resource
	asked int
}

func newFeeTable() *feeTable {
	fees := &feeTable{resource: &resource{users: users.Of[deskUser](), labels: labelsOf("Story")}}
	fees.resolved.list.VisibleFor = map[string]*bind.Ability{"fee": {Allows: func(ctx context.Context) (bool, error) {
		fees.asked++
		return auth.User[deskUser](ctx).Desk == "editors", nil
	}}}

	return fees
}

func (f *feeTable) assertShows(t *testing.T, ctx context.Context, shows bool) {
	t.Helper()
	seen, err := f.tableFor(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if hides := slices.Contains(seen.hidden, "fee"); hides == shows {
		t.Errorf("the table hides the fee: %v, want %v", hides, !shows)
	}
}

func (f *feeTable) assertAsked(t *testing.T, times int) {
	t.Helper()
	if f.asked != times {
		t.Errorf("the request asks who sees the fee %d times, want %d", f.asked, times)
	}
}

func applicationContext(t *testing.T) context.Context {
	t.Helper()

	return laraveltest.New(t, laravel.Options{}).Context()
}

func TestTheCopiesOfAUserShareATable(t *testing.T) {
	ctx, fees := applicationContext(t), newFeeTable()
	for range 2 {
		user := auth.WithUser(ctx, &deskUser{ID: 1, Desk: "editors"})
		fees.assertShows(t, user, true)
		fees.assertShows(t, user, true)
	}
	fees.assertAsked(t, 1)
}

func TestAUserWhoseAttributesChangedInTheRequestGetsAnotherTable(t *testing.T) {
	user, fees := &deskUser{ID: 1, Desk: "editors"}, newFeeTable()
	ctx := auth.WithUser(applicationContext(t), user)
	fees.assertShows(t, ctx, true)
	user.Desk = "writers"
	fees.assertShows(t, ctx, false)
	fees.assertShows(t, ctx, false)
	fees.assertAsked(t, 2)
}

func TestAnImpersonatedUserGetsATableOfTheirOwn(t *testing.T) {
	ctx, fees := applicationContext(t), newFeeTable()
	for range 2 {
		fees.assertShows(t, auth.WithUser(ctx, &deskUser{ID: 1, Desk: "editors"}), true)
		fees.assertShows(t, auth.WithUser(ctx, &deskUser{ID: 2, Desk: "editors"}), true)
	}
	fees.assertAsked(t, 2)
}

func TestEachTenantPanelAndDevelopmentCallGetsATableOfItsOwn(t *testing.T) {
	forge := tenant.Current{Model: "Publication", Segment: "forge", Key: int64(1)}
	anvil := tenant.Current{Model: "Publication", Segment: "anvil", Key: int64(2)}
	for name, places := range map[string][2]func(context.Context) context.Context{
		"tenants": {
			func(ctx context.Context) context.Context { return tenant.With(ctx, forge, tenant.Routing{}) },
			func(ctx context.Context) context.Context { return tenant.With(ctx, anvil, tenant.Routing{}) },
		},
		"panels":            {withValue(panelKey{}, &panel{id: "admin"}), withValue(panelKey{}, &panel{id: "write"})},
		"development calls": {withValue(developmentCallKey{}, new(bool)), withValue(developmentCallKey{}, new(bool))},
	} {
		t.Run(name, func(t *testing.T) {
			ctx, fees := auth.WithUser(applicationContext(t), &deskUser{ID: 1, Desk: "editors"}), newFeeTable()
			for range 2 {
				fees.assertShows(t, places[0](ctx), true)
				fees.assertShows(t, places[1](ctx), true)
			}
			fees.assertAsked(t, 2)
		})
	}
}

func withValue(key, value any) func(context.Context) context.Context {
	return func(ctx context.Context) context.Context { return context.WithValue(ctx, key, value) }
}

// The readers of a request share one schema, so a change that one of them makes to its own must not reach the next.
func TestWhatAReaderChangesOfASchemaStaysItsOwn(t *testing.T) {
	stories := stories(t, func(map[string]*bind.Input) {})
	stories.users = users.Of[deskUser]()
	named := func(name string) map[string]jsontext.Value {
		return map[string]jsontext.Value{"name": jsontext.Value(strconv.Quote(name)), "action": jsontext.Value(`"open"`)}
	}
	stories.resolved.declared = schema.Resource{
		Slug: "stories",
		Table: schema.Table{
			Columns: []schema.Column{{Component: "TextColumn", Props: named("title")}, {Component: "TextColumn", Props: named("note")}},
			Filters: []schema.Filter{{Component: "TrashedFilter", Name: "trashed"}, {Component: "SelectFilter", Name: "desk", Props: map[string]jsontext.Value{}}},
		},
		Form: schema.Form{Components: []schema.Component{{Component: "TextInput", Props: named("title")}, {Component: "TextInput", Props: named("note")}}},
	}
	ctx := auth.WithUser(applicationContext(t), &deskUser{ID: 1})
	answered := func() *schemaAnswer {
		t.Helper()
		answer, err := stories.schemaAnswer(ctx)
		if err != nil {
			t.Fatal(err)
		}
		return answer
	}
	declared := func() schema.Resource {
		t.Helper()
		shown, err := answered().built()
		if err != nil {
			t.Fatal(err)
		}
		return shown
	}
	encoded := func() string {
		t.Helper()
		text, err := canonical(declared())
		if err != nil {
			t.Fatal(err)
		}
		return string(text)
	}
	if first, second := answered(), answered(); first != second {
		t.Fatal("two readers of a request have two schemas")
	}

	whole := encoded()
	for name, change := range map[string]func(shown *schema.Resource){
		"a relationship select's table": func(shown *schema.Resource) { shown.Table = onlyChoosing(shown.Table) },
		"a table that only reads":       func(shown *schema.Resource) { shown.Table = readOnlyTable(shown.Table) },
		"a table that reloads":          func(shown *schema.Resource) { (&panelBroadcasting{enabled: true}).liveTable(&shown.Table) },
		"a table widget's columns":      func(shown *schema.Resource) { shown.Table.Columns = keepColumns(shown.Table.Columns, []string{"note"}) },
		"a table without a column": func(shown *schema.Resource) {
			shown.Table = bind.Withheld{Columns: []string{"note"}}.Table(shown.Table)
		},
		"a guest's list": func(shown *schema.Resource) { *shown = accountflows.GuestSchema(*shown) },
		"a preloaded filter": func(shown *schema.Resource) {
			withOptions(shown.Table.Filters[1], []schema.SelectOption{{Value: "news", Label: "News"}})
		},
		"a create page that its URL fills": func(shown *schema.Resource) {
			shown.Form = bind.Fill(shown.Form, map[string]jsontext.Value{"title": jsontext.Value(`"Draft"`)})
		},
		"a form without a field": func(shown *schema.Resource) { shown.Form = bind.HidingNames([]string{"note"}).Form(shown.Form) },
		"a locked form": func(shown *schema.Resource) {
			shown.Form = bind.Access{}.LockAll(stories.resolved.inputs).Form(shown.Form)
		},
	} {
		shown := declared()
		change(&shown)
		if again := encoded(); again != whole {
			t.Errorf("after %s, the next reader has the schema %s, not %s", name, again, whole)
		}
	}
}

// A select filter whose function finds its options may have no props of its own, as one over a store's column.
func TestAFilterWithNoPropsOfItsOwnTakesTheOptionsThatAVisitReads(t *testing.T) {
	bare := schema.Filter{Component: "SelectFilter", Name: "note", Label: "Note"}
	options := []schema.SelectOption{{Value: "Citadel", Label: "Citadel"}}

	if got := string(withOptions(bare, options).Props["options"]); got != `{"Citadel":"Citadel"}` {
		t.Errorf("the filter's options are %s", got)
	}
	many := slices.Repeat(options, optionsLimit+1)
	if got := string(withOptions(bare, many).Props["searchable"]); got != "true" {
		t.Errorf("a filter of more options than a page holds is searchable %s", got)
	}
	if bare.Props != nil {
		t.Errorf("the declared filter's props became %v", bare.Props)
	}
}
