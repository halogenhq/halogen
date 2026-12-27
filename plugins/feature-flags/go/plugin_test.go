package featureflags_test

import (
	"cmp"
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"maps"
	"net/http"
	"net/url"
	"os"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/eventtest"
	"go.laravel.com/feature"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/schema"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	featureflags "github.com/halogenhq/halogen-feature-flags/go"
)

// user is a member, whom the flags are for. The staff changes the flags, the
// board sees them alone, and the readers see none.
type user struct {
	ID     int64  `json:"id"`
	Name   string `json:"name"`
	Email  string `json:"email"`
	TeamID int64  `json:"team_id"`
}

func (u user) AuthIdentifier() string      { return strconv.FormatInt(u.ID, 10) }
func (user) AuthPassword() string          { return "" }
func (user) AuthRememberToken() string     { return "" }
func (u user) CanViewFeatureFlags() bool   { return !strings.HasSuffix(u.Email, "@reader.example") }
func (u user) CanManageFeatureFlags() bool { return !strings.HasSuffix(u.Email, "@board.example") }
func (u *user) FeatureScope() string       { return feature.KeyOf("User", u.ID) }

func (user) Tenants(ctx context.Context) ([]team, error) {
	return model.Query[team]().OrderBy("id").Get(ctx)
}

func (user) CanAccessTenant(context.Context, *team) (bool, error) { return true, nil }

type team struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
}

func (t team) TenantName() string    { return t.Name }
func (t *team) FeatureScope() string { return feature.KeyOf("Team", t.ID) }

// How often a rule ran.
var checks int

var (
	newEditor = feature.Define("new_editor", func(context.Context, *user) (bool, error) {
		checks++

		return true, nil
	})
	beta     = feature.Define("beta", func(context.Context, *user) (bool, error) { return false, nil }).ForGuests()
	layout   = feature.Define("layout", func(context.Context, *user) (string, error) { return "compact", nil })
	readOnly = feature.Define("read_only", func(context.Context, feature.Global) (bool, error) { return false, nil })
	billing  = feature.Define("team/billing", func(context.Context, *team) (bool, error) { return false, nil })
	flags    = []feature.Definition{newEditor, beta, layout, readOnly, billing}
)

func everyone() auth.Ability[user] {
	return func(context.Context, *user) error { return nil }
}

func members() *halogen.Resource[user, user] {
	return halogen.For[user]().NewResource[user]().
		ModelLabel("member").
		PluralModelLabel("members").
		RecordTitleAttribute(func(u *user) *string { return &u.Name }).
		Policy(halogen.Policy[user, user]{
			ViewAny: everyone,
			View: func(u *user) auth.Ability[user] {
				return func(context.Context, *user) error { return auth.Allow(!strings.HasSuffix(u.Email, "@private.example")) }
			},
			Create: everyone,
			Update: func(*user) auth.Ability[user] {
				return func(context.Context, *user) error { return auth.Allow(false) }
			},
			Delete: func(*user) auth.Ability[user] { return everyone() },
		}).
		Form(func(u *user) *form.Form { return form.New(form.NewTextInput(&u.Name).Required()) }).
		Table(func(u *user) *table.Table { return table.New(table.NewTextColumn(&u.Name)) })
}

func plugin() *featureflags.Plugin[user] {
	return featureflags.New[user]().FeatureScope(func(u *user) *string { return &u.Email })
}

func panel(plugin *featureflags.Plugin[user]) *halogen.Panel[user] {
	return halogen.NewPanel("admin", everyone).Renderer(react.New()).Resources(members()).Plugins(plugin)
}

// A panel for each team.
func desk() *halogen.Panel[user] {
	return halogen.NewPanel("desk", everyone).Renderer(react.New()).Tenant[team]().
		Resources(members().TenantOwnershipRelationship(func(u *user) *int64 { return &u.TeamID })).
		Plugins(plugin())
}

func createTables(ctx context.Context) error {
	return errors.Join(
		schema.Create(ctx, "teams", func(table *schema.Blueprint) {
			table.ID()
			table.String("name")
		}),
		schema.Create(ctx, "users", func(table *schema.Blueprint) {
			table.ID()
			table.String("name")
			table.String("email")
			table.BigInteger("team_id")
		}),
		// feature.CreateTable follows DB_FEATURE_TABLE, which a test points at no
		// table.
		schema.Create(ctx, "features", func(table *schema.Blueprint) {
			table.ID()
			table.String("name")
			table.String("scope")
			table.Text("value")
			table.Timestamps()
			table.Unique("name", "scope")
		}),
	)
}

func options(panels ...laravel.Package) laravel.Options {
	return laravel.Options{
		Drivers:    []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver},
		Packages:   panels,
		Features:   flags,
		Migrations: []db.Migration{{Name: "0001_01_01_000001_create_tables", Run: createTables}},
	}
}

// app is the application with the panel, a member of its staff, and two
// readers whom the flags are on or off for.
type app struct {
	*laraveltest.Client
	t                 *testing.T
	staff, ada, linus user
}

func newApp(t *testing.T) *app {
	t.Helper()

	return newAppOf(t, options(panel(plugin()), desk()), nil)
}

// newAppOf returns the application of options with settings, on SQLite in memory
// or on the database that DATABASE_URL names.
func newAppOf(t *testing.T, options laravel.Options, settings map[string]string) *app {
	t.Helper()
	env := map[string]string{"DATABASE_URL": cmp.Or(os.Getenv("DATABASE_URL"), "sqlite::memory:"), "FEATURE_STORE": "database"}
	maps.Copy(env, settings)
	a := &app{Client: laraveltest.New(t, options, laraveltest.Env(env), laraveltest.RefreshDatabase), t: t}
	a.staff = a.member("Grace Staff", "grace@staff.example")
	a.ada = a.member("Ada Lovelace", "ada@reader.example")
	a.linus = a.member("Linus Reader", "linus@reader.example")

	return a
}

func (a *app) member(name, email string) user {
	a.t.Helper()
	member := user{Name: name, Email: email}
	a.must(model.Create(a.Context(), &member))

	return member
}

func (a *app) must(err error) {
	a.t.Helper()
	if err != nil {
		a.t.Fatal(err)
	}
}

// flag and value are the pages of the staff.
func (a *app) flag(id string) string { return "/admin/feature-flags/" + id }

func (a *app) value(id int64) string {
	return "/admin/feature-flag-values/" + strconv.FormatInt(id, 10)
}

func (a *app) run(record, action string, input any) {
	a.t.Helper()
	halogentest.CallAction(a.ActingAs(&a.staff).WithoutRedirects().Client, record, action, input).AssertFound()
}

// stored returns the values of the flag by whom each is for.
func (a *app) stored(flag string) map[string]string {
	a.t.Helper()
	rows, err := db.Table("features").WhereEq("name", flag).Get[struct{ Scope, Value string }](a.Context())
	a.must(err)
	stored := map[string]string{}
	for _, row := range rows {
		stored[row.Scope] = row.Value
	}

	return stored
}

func (a *app) assertStored(flag string, want map[string]string) {
	a.t.Helper()
	if stored := a.stored(flag); !maps.Equal(stored, want) {
		a.t.Errorf("%s has %v, not %v", flag, stored, want)
	}
}

func (a *app) idOf(flag, scope string) int64 {
	a.t.Helper()
	id, err := db.Table("features").WhereEq("name", flag).WhereEq("scope", scope).Value[int64](a.Context(), "id")
	a.must(err)

	return id
}

// options returns what the picker of the page finds, by its value.
func (a *app) options(page, search string) map[string]string {
	a.t.Helper()
	response := a.ActingAs(&a.staff).GetJSON(page + "/actions/turn-on-for/fields/holder/options?search=" + url.QueryEscape(search)).AssertOK()
	var options []struct{ Value, Label string }
	a.must(json.Unmarshal([]byte(response.Body), &options, json.MatchCaseInsensitiveNames(true)))
	found := map[string]string{}
	for _, option := range options {
		found[option.Value] = option.Label
	}

	return found
}

// holders returns whom the rows of a flag's page are for.
func (a *app) holders(page string) []string {
	a.t.Helper()
	data := halogentest.TableWidgetData[featureflags.ValuesOfFlag[user]](a.t, a.ActingAs(&a.staff).Get(page).AssertOK())
	var holders []string
	for _, row := range data.Records.Paginator.Data {
		var holder string
		a.must(json.Unmarshal(row["holder"], &holder))
		holders = append(holders, holder)
	}

	return holders
}

func TestThePluginConforms(t *testing.T) {
	schemas := os.DirFS(t.TempDir())
	halogentest.AssertPluginConforms(t, panel(plugin()), "feature-flags", schemas)
	halogentest.AssertPluginConforms(t, desk(), "feature-flags", schemas)
	halogentest.AssertPluginConforms(t, panel(plugin().NavigationGroup("Administration")), "feature-flags", schemas)
	halogentest.AssertPluginConforms(t, panel(plugin().Cluster(halogen.NewCluster("Support"))), "feature-flags", schemas)
	checked := halogen.NewPanel("admin", func() auth.Ability[featureflags.CheckUser] {
		return func(context.Context, *featureflags.CheckUser) error { return nil }
	}).Renderer(react.New()).Plugins(featureflags.New[featureflags.CheckUser]())
	halogentest.AssertPluginConforms(t, checked, "feature-flags", schemas)
}

func TestTheStoresConform(t *testing.T) {
	a := newApp(t)
	a.FreezeSecond()
	for _, member := range []*user{&a.ada, &a.linus} {
		a.must(feature.For(member).Activate(a.Context(), beta))
	}
	a.Travel(time.Hour)
	a.must(feature.For(&a.staff).Activate(a.Context(), beta))
	ids, err := db.Table("features").OrderBy("id").Pluck[int64](a.Context(), "id")
	a.must(err)
	keys := make([]string, len(ids))
	for i, id := range ids {
		keys[i] = strconv.FormatInt(id, 10)
	}
	bound := plugin()
	laraveltest.New(t, options(panel(bound)))

	halogentest.AssertStoreConforms(t, a.Context(), featureflags.FlagsOf(bound),
		halogentest.NewStoreFixtures(&a.staff, func(f *featureflags.Flag) *string { return &f.ID }, "beta", "layout", "new_editor", "read_only", "team~2Fbilling").
			Search("LAY", "layout").Outside("purged"))
	halogentest.AssertStoreConforms(t, a.Context(), featureflags.StoredValuesOf(bound),
		halogentest.NewStoreFixtures(&a.staff, func(v *featureflags.StoredValue) *string { return &v.ID }, keys...).
			Search(a.ada.FeatureScope(), keys[0]).Sort(func(v *featureflags.StoredValue) **time.Time { return &v.UpdatedAt }).Outside("999999"))
}

func TestTheListTellsWhomEachFlagIsOnForAndChecksNone(t *testing.T) {
	a := newApp(t)
	ctx := a.Context()
	a.must(feature.For(&a.ada).Activate(ctx, newEditor))
	a.must(feature.For(&a.linus).Deactivate(ctx, newEditor))
	a.must(feature.Activate(ctx, readOnly))
	checks = 0

	page := a.ActingAs(&a.staff).Get("/admin/feature-flags").AssertOK()
	halogentest.ReadList(t, page).AssertCountTableRecords(5)
	for at, want := range []struct {
		id, state string
		scopes    []any
		on        any
	}{
		{"beta", "unchecked", []any{"Member"}, 0},
		{"layout", "other", []any{"Member"}, nil},
		{"new_editor", "mixed", []any{"Member"}, 1},
		{"read_only", "on", []any{"The whole application"}, 1},
		{"team~2Fbilling", "unchecked", []any{}, 0},
	} {
		row := "records.data." + strconv.Itoa(at)
		page.AssertProp(row+".id", want.id).AssertProp(row+".state", want.state).AssertProp(row+".scopes", want.scopes).AssertProp(row+".on", want.on)
	}
	a.ActingAs(&a.staff).Get(a.flag("new_editor")).AssertOK()
	a.ActingAs(&a.staff).Get("/admin/feature-flags/purged").AssertNotFound()

	if checks != 0 {
		t.Errorf("the rule ran %d times", checks)
	}
	a.AssertDatabaseCount("features", 3)
}

func TestThePageOfAFlagListsItsValuesNewestFirst(t *testing.T) {
	a := newApp(t)
	hidden := a.member("Secret Agent", "secret@private.example")
	for _, member := range []*user{&a.ada, &a.linus, &hidden, nil} {
		a.must(feature.For(member).Activate(a.Context(), beta))
		a.Travel(time.Minute)
	}
	a.must(feature.For(&a.ada).Activate(a.Context(), newEditor))

	want := []string{"Guests", hidden.FeatureScope(), "Linus Reader", "Ada Lovelace"}
	if got := a.holders(a.flag("beta")); !slices.Equal(got, want) {
		t.Errorf("the page lists %v, not %v", got, want)
	}
	list := func(query string) *halogentest.ListPage {
		return halogentest.ReadList(t, a.ActingAs(&a.staff).Get("/admin/feature-flag-values"+query).AssertOK())
	}
	ada, secret := a.idOf("beta", a.ada.FeatureScope()), a.idOf("beta", hidden.FeatureScope())
	list("").AssertRecordActionVisible(ada, "turn-value-off").AssertRecordActionHidden(ada, "turn-value-on").
		AssertRecordActionHidden(secret, "turn-value-off").AssertRecordActionHidden(secret, "forget-value")
	list("?search=ada@reader").AssertCountTableRecords(2)
	list("?search=secret@private").AssertCountTableRecords(0)
	list("?filter[flag]=beta&filter[state]=on").AssertCountTableRecords(4)
	list("?filter[flag]=beta&filter[state]=off").AssertCountTableRecords(0)
}

func TestAFlagIsTurnedOnAndOffForTheOnePicked(t *testing.T) {
	a := newApp(t)
	found := a.options(a.flag("beta"), "linus@")
	picked := "0|" + strconv.FormatInt(a.linus.ID, 10)
	if want := map[string]string{picked: "Linus Reader"}; !maps.Equal(found, want) {
		t.Fatalf("the picker finds %v, not %v", found, want)
	}

	a.run(a.flag("beta"), "turn-on-for", map[string]any{"holder": picked})
	a.assertStored("beta", map[string]string{a.linus.FeatureScope(): "true"})
	events := eventtest.New(a)
	a.run(a.flag("beta"), "turn-off-for", map[string]any{"holder": picked})

	a.assertStored("beta", map[string]string{a.linus.FeatureScope(): "false"})
	halogentest.AssertActionEvent(t, events, func(e halogen.ActionRan) bool {
		return e.Resource == "feature-flags" && e.Action == "turn-off-for" && fmt.Sprint(e.Key) == "beta" &&
			hasChange(t, e, "Linus Reader", `"On"`, `"Off"`)
	})
}

func hasChange(t *testing.T, event halogen.ActionRan, label, before, after string) bool {
	t.Helper()
	encoded, err := json.Marshal(event.ActionChanges)
	if err != nil {
		t.Fatal(err)
	}
	for _, part := range []string{label, before, after} {
		if !strings.Contains(string(encoded), part) {
			t.Logf("the changes are %s", encoded)

			return false
		}
	}

	return true
}

func TestThePickerOffersOnlyWhomTheUserMayView(t *testing.T) {
	a := newApp(t)
	hidden := a.member("Secret Agent", "secret@private.example")

	if found := a.options(a.flag("beta"), "secret@"); len(found) > 0 {
		t.Errorf("the picker finds %v", found)
	}
	for _, forged := range []string{"0|" + strconv.FormatInt(hidden.ID, 10), "0|abc", "7|1", "-1|1", "nobody", "0|999999"} {
		halogentest.CallAction(a.ActingAs(&a.staff).From(a.flag("beta")).WithoutRedirects().Client, a.flag("beta"), "turn-on-for", map[string]any{"holder": forged}).
			AssertInvalid("holder")
	}
	a.AssertDatabaseCount("features", 0)
}

func TestAFlagTakesTheRecordsOfItsOwnModelAlone(t *testing.T) {
	teams := halogen.For[user]().NewResource[team]().
		RecordTitleAttribute(func(t *team) *string { return &t.Name }).
		Policy(halogen.Policy[team, user]{
			ViewAny: everyone, Create: everyone,
			Update: func(*team) auth.Ability[user] { return everyone() }, Delete: func(*team) auth.Ability[user] { return everyone() },
		}).
		Form(func(t *team) *form.Form { return form.New(form.NewTextInput(&t.Name).Required()) }).
		Table(func(t *team) *table.Table { return table.New(table.NewTextColumn(&t.Name)) })
	a := newAppOf(t, options(panel(plugin().FeatureScope(func(t *team) *string { return &t.Name })).Resources(teams)), nil)
	north := team{Name: "Ada's team"}
	a.must(model.Create(a.Context(), &north))
	picked := "1|" + strconv.FormatInt(north.ID, 10)

	if found := a.options(a.flag("beta"), "ada"); found[picked] != "Ada's team (team)" || len(found) != 2 {
		t.Errorf("the picker finds %v", found)
	}
	halogentest.CallAction(a.ActingAs(&a.staff).From(a.flag("beta")).WithoutRedirects().Client, a.flag("beta"), "turn-on-for", map[string]any{"holder": picked}).
		AssertInvalidMessage("holder", "The flag is for: Member.")
	a.run(a.flag("team~2Fbilling"), "turn-on-for", map[string]any{"holder": picked})
	a.assertStored("team/billing", map[string]string{north.FeatureScope(): "true"})
}

func TestAllStoredValuesChangeAndWhoeverHasNoneKeepsTheRule(t *testing.T) {
	a := newApp(t)
	a.must(feature.For(&a.ada).Deactivate(a.Context(), newEditor))
	a.must(feature.For(&a.ada).Activate(a.Context(), beta))
	ada := a.ada.FeatureScope()

	a.run(a.flag("new_editor"), "turn-on-stored", nil)
	a.assertStored("new_editor", map[string]string{ada: "true"})
	events := eventtest.New(a)
	a.run(a.flag("new_editor"), "turn-off-stored", nil)
	a.assertStored("new_editor", map[string]string{ada: "false"})
	halogentest.AssertActionEvent(t, events, func(e halogen.ActionRan) bool {
		return e.Action == "turn-off-stored" && len(e.ActionChanges) == 2 && hasChange(t, e, `"on"`, "1", "0")
	})
	active, err := feature.For(&a.linus).Active(a.Context(), newEditor)
	a.must(err)
	if !active {
		t.Error("whoever hadn't been checked doesn't get the rule")
	}
	a.run(a.flag("new_editor"), "forget-stored", nil)

	a.assertStored("new_editor", map[string]string{})
	a.assertStored("beta", map[string]string{ada: "true"})
}

func TestAFlagOfTheWholeApplicationNeedsNoPicker(t *testing.T) {
	a := newApp(t)
	page := a.ActingAs(&a.staff).Get(a.flag("read_only")).AssertOK()
	halogentest.AssertRecordActionVisible(t, page, "turn-on")
	for _, hidden := range []string{"turn-on-for", "turn-on-stored", "forget"} {
		halogentest.AssertRecordActionHidden(t, page, hidden)
	}
	global := feature.Global{}.FeatureScope()

	a.run(a.flag("read_only"), "turn-on", nil)
	a.assertStored("read_only", map[string]string{global: "true"})
	a.run(a.flag("read_only"), "turn-off", nil)
	a.assertStored("read_only", map[string]string{global: "false"})
	a.run(a.value(a.idOf("read_only", global)), "turn-value-on", nil)
	a.assertStored("read_only", map[string]string{global: "true"})
	a.run(a.flag("read_only"), "forget", nil)
	a.AssertDatabaseCount("features", 0)
}

func TestAStoredValueIsChangedAndForgottenFromItsRow(t *testing.T) {
	a := newApp(t)
	for _, member := range []*user{&a.ada, &a.linus} {
		a.must(feature.For(member).Activate(a.Context(), beta))
	}
	value := a.value(a.idOf("beta", a.ada.FeatureScope()))

	a.run(value, "turn-value-off", nil)
	a.assertStored("beta", map[string]string{a.ada.FeatureScope(): "false", a.linus.FeatureScope(): "true"})
	events := eventtest.New(a)
	a.run(value, "forget-value", nil)

	a.assertStored("beta", map[string]string{a.linus.FeatureScope(): "true"})
	halogentest.AssertActionEvent(t, events, func(e halogen.ActionRan) bool {
		return e.Title == "Ada Lovelace" && hasChange(t, e, `"beta"`, `"Off"`, "null")
	})
	halogentest.CallAction(a.ActingAs(&a.staff).Client, value, "forget-value", nil).AssertNotFound()
}

func TestWhatThePanelCannotChangeIsShownAlone(t *testing.T) {
	a := newApp(t)
	a.must(feature.For(&a.ada).ActivateWith(a.Context(), layout, "wide"))
	a.must(feature.For(&team{ID: 7}).Activate(a.Context(), billing))

	for id, notice := range map[string]string{"layout": "aren't on or off", "team~2Fbilling": "told whom it"} {
		page := a.ActingAs(&a.staff).Get(a.flag(id)).AssertOK().AssertSee(notice)
		for _, action := range []string{"turn-on-for", "turn-on-stored", "forget-stored", "turn-on"} {
			halogentest.AssertRecordActionHidden(t, page, action)
		}
		halogentest.CallAction(a.ActingAs(&a.staff).Client, a.flag(id), "forget-stored", nil).AssertForbidden()
	}
	a.ActingAs(&a.staff).Get("/admin/feature-flag-values?filter[flag]=layout&filter[state]=other").AssertOK().
		AssertProp("records.total", 1).AssertSee("wide")
	halogentest.CallAction(a.ActingAs(&a.staff).Client, a.value(a.idOf("layout", a.ada.FeatureScope())), "forget-value", nil).AssertForbidden()
	a.AssertDatabaseCount("features", 2)
}

func TestAPanelWithTenantsNamesOnlyTheTenantsOwnAndChangesEveryTenantsValues(t *testing.T) {
	a := newApp(t)
	north, south := team{Name: "North"}, team{Name: "South"}
	a.must(model.Create(a.Context(), &north))
	a.must(model.Create(a.Context(), &south))
	here := user{Name: "Mira North", Email: "mira@reader.example", TeamID: north.ID}
	elsewhere := user{Name: "Jonas South", Email: "jonas@reader.example", TeamID: south.ID}
	a.must(model.Create(a.Context(), &here))
	a.must(model.Create(a.Context(), &elsewhere))
	a.must(feature.For(&here).Activate(a.Context(), beta))
	a.must(feature.For(&elsewhere).Activate(a.Context(), beta))
	page := "/desk/" + strconv.FormatInt(north.ID, 10) + "/feature-flags/beta"

	named := a.holders(page)
	slices.Sort(named)
	if want := []string{"Mira North", elsewhere.FeatureScope()}; !slices.Equal(named, want) {
		t.Errorf("the page names %v, not %v", named, want)
	}
	if found := a.options(page, "jonas"); len(found) > 0 {
		t.Errorf("the picker finds %v", found)
	}
	halogentest.CallAction(a.ActingAs(&a.staff).From(page).WithoutRedirects().Client, page, "turn-off-for", map[string]any{"holder": "0|" + strconv.FormatInt(elsewhere.ID, 10)}).
		AssertInvalid("holder")
	a.run(page, "turn-off-stored", nil)
	a.assertStored("beta", map[string]string{here.FeatureScope(): "false", elsewhere.FeatureScope(): "false"})
}

func TestTheBootRefusesAScopeThatNobodyCouldFind(t *testing.T) {
	_, err := laravel.New(options(panel(plugin().FeatureScope(func(t *team) *string { return &t.Name }))))
	if err == nil || !strings.Contains(err.Error(), "names team, which no resource of the admin panel lists") {
		t.Errorf("a scope without a resource boots with %v", err)
	}
	_, err = laravel.New(options(panel(featureflags.New[user]().FeatureScope(func(*user) *string { return new("") }))))
	if err == nil || !strings.Contains(err.Error(), "finds a user by no column") {
		t.Errorf("a scope without a column boots with %v", err)
	}
}

// remoteStore keeps the values where nothing lists them.
type remoteStore struct{ *feature.MemoryStore }

func (r remoteStore) Register(app *laravel.Registrar) error {
	app.FeatureStore("remote", r)

	return nil
}

func TestAStoreThatListsNoValuesStillTurnsAFlagOn(t *testing.T) {
	remote := remoteStore{feature.NewMemoryStore()}
	a := newAppOf(t, options(panel(plugin()), remote), map[string]string{"FEATURE_STORE": "remote"})
	kept := func() string {
		values, err := remote.Get(a.Context(), []string{"beta"}, []string{a.ada.FeatureScope()})
		a.must(err)

		return string(values[feature.Pair{Feature: "beta", Scope: a.ada.FeatureScope()}])
	}

	a.ActingAs(&a.staff).Get("/admin/feature-flags").AssertOK().
		AssertProp("records.data.0.state", "unknown").AssertProp("records.data.0.on", nil).AssertSee("list who has a flag")
	if rows := a.holders(a.flag("beta")); len(rows) > 0 {
		t.Errorf("the page lists %v", rows)
	}
	a.run(a.flag("beta"), "turn-on-for", map[string]any{"holder": "0|" + strconv.FormatInt(a.ada.ID, 10)})
	if got := kept(); got != "true" {
		t.Errorf("the store has %q", got)
	}
	a.run(a.flag("beta"), "turn-off-stored", nil)
	if got := kept(); got != "false" {
		t.Errorf("the store has %q", got)
	}
}

func TestValuesInMemoryAreNotChanged(t *testing.T) {
	a := newAppOf(t, options(panel(plugin())), map[string]string{"FEATURE_STORE": "memory"})

	page := a.ActingAs(&a.staff).Get(a.flag("read_only")).AssertOK().AssertSee("are in memory")
	halogentest.AssertRecordActionHidden(t, page, "turn-on")
	halogentest.CallAction(a.ActingAs(&a.staff).Client, a.flag("read_only"), "turn-on", nil).AssertForbidden()
}

func TestAMissingTableIsToldOf(t *testing.T) {
	a := newAppOf(t, options(panel(plugin())), map[string]string{"DB_FEATURE_TABLE": "flags"})

	page := a.ActingAs(&a.staff).Get("/admin/feature-flags").AssertOK().AssertSee("no [flags] table")
	halogentest.ReadList(t, page).AssertCountTableRecords(5)
	if rows := a.holders(a.flag("beta")); len(rows) > 0 {
		t.Errorf("the page lists %v", rows)
	}
}

func TestSeeingTheFlagsAndChangingThemAreAskedApart(t *testing.T) {
	a := newApp(t)
	a.must(feature.For(&a.ada).Activate(a.Context(), beta))
	value := a.value(a.idOf("beta", a.ada.FeatureScope()))
	board := a.member("Board Member", "board@board.example")

	page := a.ActingAs(&board).Get(a.flag("beta")).AssertOK()
	halogentest.AssertRecordActionHidden(t, page, "turn-on-for")
	halogentest.AssertRecordActionHidden(t, page, "turn-off-stored")
	for _, path := range []string{"/admin/feature-flags", a.flag("beta"), "/admin/feature-flag-values"} {
		a.ActingAs(&a.linus).Get(path).AssertForbidden()
	}
	for _, member := range []*user{&board, &a.linus} {
		halogentest.CallAction(a.ActingAs(member).Client, a.flag("beta"), "turn-off-stored", nil).AssertStatus(http.StatusForbidden)
		halogentest.CallAction(a.ActingAs(member).Client, value, "forget-value", nil).AssertStatus(http.StatusForbidden)
	}
	a.assertStored("beta", map[string]string{a.ada.FeatureScope(): "true"})
}

// The texts are what the source gives lang.Get and the setters that take one.
func TestThePluginSpeaksVietnamese(t *testing.T) {
	file, err := os.ReadFile("lang/vi.json")
	if err != nil {
		t.Fatal(err)
	}
	var words map[string]string
	if err := json.Unmarshal(file, &words); err != nil {
		t.Fatal(err)
	}
	said := map[string]bool{}
	for _, name := range []string{"actions.go", "flags.go", "plugin.go", "policy.go", "state.go", "store.go", "values.go"} {
		parsed, err := parser.ParseFile(token.NewFileSet(), name, nil, 0)
		if err != nil {
			t.Fatal(err)
		}
		ast.Inspect(parsed, func(node ast.Node) bool {
			if literal, ok := node.(*ast.BasicLit); ok && literal.Kind == token.STRING {
				text, _ := strconv.Unquote(literal.Value)
				said[text] = true
			}
			call, ok := node.(*ast.CallExpr)
			if !ok {
				return true
			}
			selector, ok := call.Fun.(*ast.SelectorExpr)
			if !ok || !slices.Contains([]string{"Get", "Label", "ModelLabel", "PluralModelLabel", "NavigationLabel", "NavigationGroup", "PastLabel", "ModalDescription", "EmptyStateHeading", "EmptyStateDescription"}, selector.Sel.Name) {
				return true
			}
			for _, argument := range call.Args[:min(2, len(call.Args))] {
				if literal, ok := argument.(*ast.BasicLit); ok && literal.Kind == token.STRING {
					if text, _ := strconv.Unquote(literal.Value); words[text] == "" {
						t.Errorf("lang/vi.json lacks %q", text)
					}
				}
			}

			return true
		})
	}
	for text := range words {
		if !said[text] {
			t.Errorf("nothing says %q", text)
		}
	}
	a := newAppOf(t, options(panel(plugin()).Locale("vi")), nil)
	a.ActingAs(&a.staff).Get("/admin/feature-flags").AssertOK().AssertSee("Chưa được kiểm tra").AssertSee("Toàn ứng dụng")
}
