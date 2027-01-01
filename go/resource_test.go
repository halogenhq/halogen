package halogen_test

import (
	"context"
	"errors"
	"net/http"
	"net/http/httptest"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/internal/langtest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// A hostile configuration: keys past the integers that a JavaScript number holds exactly, and a policy that hides the
// records it denies.
type entry struct {
	ID    int64  `json:"id"`
	Title string `json:"title"`
}

func entries(t *testing.T, policy halogen.Policy[entry, user]) *halogen.Resource[entry, user] {
	t.Helper()
	resource := panels.NewResource[entry]().
		Policy(policy).
		Table(func(e *entry) *table.Table { return table.New(table.NewTextColumn(&e.Title)) })
	if err := hooks(resource).Boot(); err != nil {
		t.Fatal(err)
	}

	return resource
}

func TestARecordsKeyPastJavaScriptsIntegersReachesThePageAsItsRouteKey(t *testing.T) {
	resource := entries(t, open[entry]())
	ctx := laraveltest.New(t, laravel.Options{}).Context()
	// Two adjacent keys, which a JavaScript number can't tell apart.
	for _, id := range []int64{9007199254740992, 9007199254740993} {
		record := &entry{ID: id, Title: "Ledger"}
		attributes, err := hooks(resource).Attributes(ctx, record)
		if err != nil {
			t.Fatal(err)
		}
		key, err := hooks(resource).RouteKey(record)
		if err != nil {
			t.Fatal(err)
		}
		if got, want := string(attributes["id"]), strconv.Quote(key); got != want {
			t.Errorf("the record %d's id is %s, not its route key %s", id, got, want)
		}
	}

	attributes, err := hooks(resource).Attributes(ctx, &entry{ID: 42, Title: "Ledger"})
	if err != nil {
		t.Fatal(err)
	}
	if got := string(attributes["id"]); got != "42" {
		t.Errorf("a key within JavaScript's integers is %s, not the number 42", got)
	}
}

func TestAResourceAnswersWithThePolicysOwnDenial(t *testing.T) {
	hidden := func(*entry) auth.Ability[user] {
		return func(context.Context, *user) error { return auth.DenyAsNotFound() }
	}
	policy := open[entry]()
	policy.Update, policy.Delete = hidden, hidden
	resource := entries(t, policy)
	ctx := auth.WithUser(context.Background(), &user{ID: 1})

	// A policy without View lets a user view the records they may update.
	for _, ability := range []schema.RecordAbility{schema.RecordAbilityView, schema.RecordAbilityUpdate, schema.RecordAbilityDelete} {
		var denial *auth.Denial
		err := hooks(resource).Authorize(ctx, ability, &entry{ID: 1})
		if !errors.As(err, &denial) || denial.StatusCode() != http.StatusNotFound {
			t.Errorf("%s answers %v, not the policy's 404", ability, err)
		}
	}
}

// A filter and the tabs keep its stage, and a filter's default its flag.
type draft struct {
	ID       int64  `json:"id"`
	Title    string `json:"title"`
	Stage    string `json:"stage"`
	Featured bool   `json:"featured"`
}

func drafts(t *testing.T) *halogen.Resource[draft, user] {
	t.Helper()
	resource := panels.NewResource[draft]().
		Policy(open[draft]()).
		Table(func(d *draft) *table.Table {
			return table.New(table.NewTextColumn(&d.Title).Sortable()).
				DefaultSort(&d.Stage, table.SortDirectionDesc).
				Filters(
					table.NewSelectFilter(&d.Stage).Options(form.Option("draft", "Draft"), form.Option("ready", "Ready")),
					table.NewTernaryFilter(&d.Featured).Default(true),
				).
				Tabs(table.NewTab("all"), table.NewTab("drafts").Filter(&d.Stage, "draft"))
		})
	if err := hooks(resource).Boot(); err != nil {
		t.Fatal(err)
	}

	return resource
}

func list(resource *halogen.Resource[draft, user], query string) schema.TableQuery {
	read, err := hooks(resource).Query(web.NewRequest(httptest.NewRequest(http.MethodGet, "/admin/drafts?"+query, nil)))
	if err != nil {
		panic(err)
	}

	return read
}

func TestAListWithoutASortTakesItsDefaultSort(t *testing.T) {
	resource := drafts(t)
	if got := list(resource, "").Sort; !slices.Equal(got, []schema.SortLevel{{Name: "stage", Descending: true}}) {
		t.Errorf("a list without a sort sorts by %v, not its default", got)
	}
	if got := list(resource, "sort=title").Sort; !slices.Equal(got, []schema.SortLevel{{Name: "title"}}) {
		t.Errorf("a list sorted by title sorts by %v", got)
	}
	// The default sort's column is the table's to sort by.
	if got := list(resource, "sort=stage").Sort; !slices.Equal(got, []schema.SortLevel{{Name: "stage"}}) {
		t.Errorf("a list sorted by its default sort's column sorts by %v", got)
	}
}

func TestAListTakesItsFiltersDefaultsUntilTheQuerySetsOne(t *testing.T) {
	resource := drafts(t)
	filters := list(resource, "").Filters
	if got := filters["featured"]; got.Value != "1" {
		t.Errorf("a list that sets no filter keeps the featured filter at %+v, not its default", got)
	}
	if got := list(resource, "").Tab; got == nil || *got != "all" {
		t.Errorf("a list that names no tab opens %v, not its first", got)
	}

	query := list(resource, "filter[stage]=draft&tab=drafts&filter[unknown]=1")
	filters = query.Filters
	if _, ok := filters["featured"]; ok {
		t.Errorf("a list that sets a filter keeps the featured filter's default: %+v", filters)
	}
	if got := filters["stage"]; got.Value != "draft" {
		t.Errorf("the stage filter is %+v, not draft", got)
	}
	if got := query.Tab; got == nil || *got != "drafts" {
		t.Errorf("the open tab is %v, not drafts", got)
	}
	if _, ok := filters["unknown"]; ok {
		t.Errorf("a filter that the table doesn't have reaches the query: %+v", filters)
	}

	// The tab alone sets no filter, so the defaults hold.
	if got := list(resource, "tab=nowhere"); got.Filters["featured"].Value != "1" || got.Tab == nil || *got.Tab != "all" {
		t.Errorf("a list on an unknown tab has the filters %+v and the tab %v, not the defaults on the first tab", got.Filters, got.Tab)
	}
	// A list whose filters the user cleared sends an empty filter[], which
	// sets none.
	if got := list(resource, "filter[]="); len(got.Filters) != 0 || got.Tab == nil || *got.Tab != "all" {
		t.Errorf("a list whose filters are cleared has the filters %+v and the tab %v", got.Filters, got.Tab)
	}
}

func TestAResourceRefusesAPolicyThatLeavesOutAnAbility(t *testing.T) {
	policy := open[entry]()
	policy.Create, policy.Delete = nil, nil
	err := hooks(panels.NewResource[entry]().
		Policy(policy).
		Table(func(e *entry) *table.Table { return table.New(table.NewTextColumn(&e.Title)) })).Boot()
	if err == nil || !strings.Contains(err.Error(), "its policy leaves out Create and Delete") {
		t.Errorf("a policy without Create and Delete boots with %v", err)
	}
}

// Misuse: the page, the panel or the form already takes the key bindings of these actions.
type archive struct{ binding action.KeyBinding }

func (a archive) Definition(d *action.Definition[entry, struct{}]) *action.Definition[entry, struct{}] {
	return d.KeyBindings(a.binding)
}

func (archive) Authorize(context.Context, *user, *entry) error { return nil }

func (archive) Handle(context.Context, *entry, *user, struct{}) (*action.Result, error) {
	return action.None(), nil
}

type sweep struct{ binding action.KeyBinding }

func (s sweep) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.KeyBindings(s.binding)
}

func (sweep) Authorize(context.Context, *user) error { return nil }

func (sweep) Handle(context.Context, *user, struct{}) (*action.Result, error) {
	return action.None(), nil
}

func TestAResourceRefusesKeyBindingsThatClashOnAPage(t *testing.T) {
	p := action.NewKeyBinding(action.KeyP)
	err := hooks(panels.NewResource[entry]().
		Policy(open[entry]()).
		Table(func(e *entry) *table.Table { return table.New(table.NewTextColumn(&e.Title)) }).
		RecordActions(action.NewRecordAction(archive{p})).
		IndexHeaderActions(action.NewResourceAction(sweep{p})).
		CreateHeaderActions(action.NewResourceAction(sweep{action.NewKeyBinding(action.KeyS).Primary()})).
		EditHeaderActions(action.NewRecordAction(archive{action.NewKeyBinding(action.KeyEnter)})).
		ViewHeaderActions(action.NewRecordAction(archive{action.NewKeyBinding(action.KeyK).Primary()}))).Boot()
	for _, want := range []string{
		"its list's actions archive and sweep both bind p: give each its own",
		"its create page's sweep action binds mod+s, which saves the form: give it another key",
		"its edit page's archive action binds enter, which also presses the focused button",
		"its View page's archive action binds mod+k, which opens the command palette: give it another key",
	} {
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the resource boots without %q: %v", want, err)
		}
	}
}

func TestAResourceKeepsTheKeysOfItsRecordNavigation(t *testing.T) {
	entries := func() *halogen.Resource[entry, user] {
		return panels.NewResource[entry]().
			Policy(open[entry]()).
			Table(func(e *entry) *table.Table { return table.New(table.NewTextColumn(&e.Title)) }).
			EditHeaderActions(action.NewRecordAction(archive{action.NewKeyBinding(action.KeyJ)})).
			ViewHeaderActions(action.NewRecordAction(archive{action.NewKeyBinding(action.KeyK)}))
	}
	err := hooks(entries()).Boot()
	for _, want := range []string{
		"its edit page's archive action binds j, which opens the next record: give it another key",
		"its View page's archive action binds k, which opens the previous record: give it another key",
	} {
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the resource boots without %q: %v", want, err)
		}
	}
	if err := hooks(entries().WithoutRecordNavigation()).Boot(); err != nil {
		t.Errorf("a resource without record navigation refuses their keys to its actions: %v", err)
	}
}

func TestAResourceRefusesAnActionWhereThePageHasNoRecordForIt(t *testing.T) {
	err := hooks(panels.NewResource[entry]().
		Policy(open[entry]()).
		Table(func(e *entry) *table.Table { return table.New(table.NewTextColumn(&e.Title)) }).
		RecordActions(action.NewResourceAction(sweep{action.NewKeyBinding(action.KeyX)})).
		IndexHeaderActions(action.NewRecordAction(archive{action.NewKeyBinding(action.KeyY)}))).Boot()
	for _, want := range []string{
		"its record actions hold the sweep action, which runs on no record: show it in a page's header actions or in ToolbarActions",
		"its list's header actions hold the archive action, which runs on a record, and the page has none",
	} {
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the resource boots without %q: %v", want, err)
		}
	}
}

type fetchReports struct{}

func (fetchReports) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.WithoutDatabaseTransactions()
}

func (fetchReports) Authorize(context.Context, *user) error { return nil }

func (fetchReports) Handle(context.Context, *user, struct{}) (*action.Result, error) { return nil, nil }

func TestAnActionOnNoRecordHasNoTransactionToLeave(t *testing.T) {
	err := hooks(panels.NewResource[entry]().
		Policy(open[entry]()).
		Table(func(e *entry) *table.Table { return table.New(table.NewTextColumn(&e.Title)) }).
		IndexHeaderActions(action.NewResourceAction(fetchReports{}))).Boot()
	if want := "its list's header actions hold the fetch-reports action, which runs in no transaction already: remove its WithoutDatabaseTransactions"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the resource boots without %q: %v", want, err)
	}
}

func TestAResourceRefusesRulesOfAColumnThatNoFieldWritesAndATitleOutsideTheModel(t *testing.T) {
	outside := ""
	err := hooks(panels.NewResource[entry]().
		Policy(open[entry]()).
		Form(func(e *entry) *form.Form { return form.New(form.NewTextInput(&e.Title)) }).
		Table(func(e *entry) *table.Table { return table.New(table.NewTextColumn(&e.Title)) }).
		RecordTitleAttribute(func(*entry) *string { return &outside }).
		RulesFunc(func(e *entry) *int64 { return &e.ID }, func(context.Context, *entry) ([]validation.Rule, error) { return nil, nil })).Boot()
	for _, want := range []string{
		"its record title attribute: a field of type string isn't a column of entry",
		"its RulesFunc checks the id column, which no field of its form writes",
	} {
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the boot error doesn't say %q:\n%v", want, err)
		}
	}
}

func TestAResourceRefusesAVersionWithoutItsCheckAndASimpleResourcesPageHeaders(t *testing.T) {
	err := hooks(panels.NewResource[entry]().
		Policy(open[entry]()).
		Simple().
		Version(func(e *entry) *int64 { return &e.ID }).
		WithoutVersionCheck().
		Table(func(e *entry) *table.Table { return table.New(table.NewTextColumn(&e.Title)) }).
		CreateHeaderActions().
		EditHeaderActions()).Boot()
	for _, want := range []string{
		"its Version names the column that versions the records, which WithoutVersionCheck doesn't check: remove one of them",
		"a simple resource creates and edits its records in its list's modals, which have no header, so it has no CreateHeaderActions: remove it, or Simple to give the records their own pages",
		"so it has no EditHeaderActions",
	} {
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the boot error doesn't say %q:\n%v", want, err)
		}
	}
}

func TestAResourceRefusesAFieldOfTheColumnThatItsSavesCountUp(t *testing.T) {
	resource := func() *halogen.Resource[entry, user] {
		return panels.NewResource[entry]().
			Policy(open[entry]()).
			Form(func(e *entry) *form.Form { return form.New(form.NewTextInput(&e.ID).Numeric()) }).
			Table(func(e *entry) *table.Table { return table.New(table.NewTextColumn(&e.Title)) })
	}
	refused := "its form has a field for id, the column that its Version names, which each save counts up: remove the field"
	if err := hooks(resource().Version(func(e *entry) *int64 { return &e.ID })).Boot(); err == nil || !strings.Contains(err.Error(), refused) {
		t.Errorf("the boot error doesn't say %q:\n%v", refused, err)
	}
	if err := hooks(resource()).Boot(); err != nil && strings.Contains(err.Error(), refused) {
		t.Errorf("a resource without the counter refuses the field: %v", err)
	}
}

func TestAResourceRefusesAColumnThatRunsAnActionItsRowsLack(t *testing.T) {
	err := hooks(panels.NewResource[entry]().
		Policy(open[entry]()).
		Table(func(e *entry) *table.Table { return table.New(table.NewTextColumn(&e.Title).Action[archive]()) })).Boot()
	if want := "its table's title column runs the archive action on a click, which isn't among its RecordActions"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the boot error doesn't say %q:\n%v", want, err)
	}
}

type pinToBoard struct{}

func (pinToBoard) Definition(d *action.Definition[clipping, struct{}]) *action.Definition[clipping, struct{}] {
	return d.Name("feature")
}

func (pinToBoard) Authorize(context.Context, *staffer, *clipping) error { return nil }

func (pinToBoard) Handle(context.Context, *clipping, *staffer, struct{}) (*action.Result, error) {
	return action.None(), nil
}

func TestACellRunsTheActionByTheNameItsDefinitionGives(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	store := editableClippings{clippings: clippings{rows: []clipping{{Name: "hanoi.png"}}}, versions: map[string]string{}}
	resource := clippingResource(store).WithoutCreatePage().WithoutViewPage().
		Table(func(c *clipping) *table.Table { return table.New(table.NewTextColumn(&c.Name).Action[pinToBoard]()) }).
		RecordActions(action.NewRecordAction(pinToBoard{})).
		EditHeaderActions()
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).Renderer(renderer).Resources(resource)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})

	client.ActingAs(&staffer{ID: 1}).Get("/admin/clippings").AssertOK().
		AssertProp("resource.table.columns.0.action", "feature")
}

func TestAnAutosavingResourceTellsTheEditPageItsPauseAndRefusesANegativeOne(t *testing.T) {
	ledger := func(delay time.Duration) *halogen.Resource[entry, user] {
		return panels.NewResource[entry]().
			Policy(open[entry]()).
			Form(func(e *entry) *form.Form { return form.New(form.NewTextInput(&e.Title)) }).
			Table(func(e *entry) *table.Table { return table.New(table.NewTextColumn(&e.Title)) }).
			Autosave(delay)
	}
	resource := ledger(5 * time.Second)
	if err := hooks(resource).Boot(); err != nil {
		t.Fatal(err)
	}
	declared, err := hooks(resource).Declared(laraveltest.New(t, laravel.Options{}).Context())
	if err != nil {
		t.Fatal(err)
	}
	if declared.Autosave == nil || *declared.Autosave != 5000 {
		t.Errorf("the edit page saves on its own after %v milliseconds, not 5000", declared.Autosave)
	}

	err = hooks(ledger(-time.Second)).Boot()
	if want := "its autosave delay -1s is negative"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the boot error doesn't say %q:\n%v", want, err)
	}
}

func TestAFillHookChangesTheEditPageAndNotTheRecord(t *testing.T) {
	resource := panels.NewResource[entry]().
		Policy(open[entry]()).
		Form(func(e *entry) *form.Form { return form.New(form.NewTextInput(&e.Title)) }).
		Table(func(e *entry) *table.Table { return table.New(table.NewTextColumn(&e.Title)) }).
		RecordTitleAttribute(func(e *entry) *string { return &e.Title }).
		MutateBeforeFill(func(_ context.Context, data *form.FormData[entry], record *entry) error {
			filled := data.Record()
			data.Set(&filled.Title, strings.ToUpper(record.Title))
			return nil
		})
	if err := hooks(resource).Boot(); err != nil {
		t.Fatal(err)
	}
	ctx := laraveltest.New(t, laravel.Options{}).Context()
	declared, err := hooks(resource).Declared(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if declared.RecordTitleAttribute == nil || *declared.RecordTitleAttribute != "title" {
		t.Errorf("the resource names its records by %v, not their title", declared.RecordTitleAttribute)
	}

	record := &entry{ID: 4, Title: "Ledger"}
	attributes, err := hooks(resource).Attributes(ctx, record)
	if err != nil {
		t.Fatal(err)
	}
	if got := string(attributes["title"]); got != `"LEDGER"` {
		t.Errorf("the edit page starts the title at %s, not as the hook fills it", got)
	}
	if record.Title != "Ledger" {
		t.Errorf("the hook changed the record's title to %q", record.Title)
	}
}

func TestAListsLabelsFromACatalogReadInTheRequestsLocale(t *testing.T) {
	ledger := langtest.Words{"Entry": "Bút toán"}
	resource := panels.NewResource[entry]().
		Policy(open[entry]()).
		Table(func(e *entry) *table.Table {
			return table.New(table.NewTextColumn(&e.Title).Label("Entry"))
		})
	if err := hooks(resource).Boot(); err != nil {
		t.Fatal(err)
	}
	for locale, want := range map[string]string{"en": `"Entry"`, "vi": `"Bút toán"`} {
		declared, err := hooks(resource).Declared(ledger.In(t, locale))
		if err != nil {
			t.Fatal(err)
		}
		if got := string(declared.Table.Columns[0].Props["label"]); got != want {
			t.Errorf("the list's header in %s is %s, not %s", locale, got, want)
		}
	}
}
