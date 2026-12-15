package halogentest

import (
	"bytes"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"net/http"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/internal/testhook"
	"halogenhq.dev/halogen/schema"
)

// smokePassword is what a create's password fields take, longer than any panel's minimum.
const smokePassword = "smoke-Test-password-2026"

// smokeDates is the range that a date filter applies in the smoke test, which holds any record's
// dates.
const smokeDates = "1970-01-01..2999-12-31"

// AssertResourceSmoke asserts that resource works end to end in the panel whose ID is panel for
// user, whom its policy allows every ability, and that it refuses each of the denied users what
// its policy denies them. create creates a record of the resource's model, through ctx, a context
// of client's application. In a panel with tenants, every request goes under user's default
// tenant, where the panel's own path leads them, and create creates its records there.
//
// As user, the test creates a record with create, and then:
//
//   - visits the list, sorted by each sortable column both ways, with each filter applied, as a
//     ternary filter's both values, a select filter's first option, a relationship filter's first
//     related record, a date filter's widest range and any other filter on, and on each tab;
//   - visits the create page and the record's edit page, or a simple resource's list with its
//     create and edit modals open;
//   - updates the record with its edit page's values of the form's fields and its version, which
//     must save it and go to its edit page, its View page or the list, or back to a simple
//     resource's list;
//   - deletes the record, after which its edit page is a 404;
//   - creates a record of the deleted record's values of the form's fields, with each password
//     field filled in and no upload, which must save it and open a page under the list, or go back
//     to a simple resource's list with its create modal open.
//
// Each denied user must be denied one ability at least, by the resource's policy or the panel's,
// and is refused each that it is denied on a record that create creates: the list for ViewAny, the
// create page and a create for Create, the edit page and an update for Update, and the delete for
// Delete. A page that it is refused answers 403, or 404 when the policy hides the record with
// auth.DenyAsNotFound or the resource's query leaves it out, and a write answers 403 or 404, or
// goes back with the panel's danger toast.
//
// Every page that the test reads is checked against the contract.
//
//	func TestPostsPassTheSmokeTest(t *testing.T) {
//		client := tests.New(t)
//		editor, viewer := staff(t, client, "editor"), staff(t, client, "viewer")
//		halogentest.AssertResourceSmoke(t, client, "admin", admin.Posts(), editor, func(ctx context.Context) (*models.Post, error) {
//			post := models.Post{Title: "Smoke", UserID: editor.ID}
//			return &post, model.Create(ctx, &post)
//		}, viewer)
//	}
//
// A nested resource's smoke test is AssertNestedResourceSmoke, which names its parent record.
func AssertResourceSmoke[M any, U auth.Authenticatable](t testing.TB, client *laraveltest.Client, panel string, resource *halogen.Resource[M, U], user *U, create func(ctx context.Context) (*M, error), denied ...*U) {
	t.Helper()
	s := newSmoke(t, client, resource)
	if parent, ok := s.hook.Parent(); ok {
		t.Fatalf("the %s resource nests under a record of the %s resource, whose route key its smoke test takes: halogentest.AssertNestedResourceSmoke(t, client, %q, resource, user, parentKey, create, denied...)", s.slug, parent, panel)
	}
	browser := s.browser(user)
	s.urls = newResourceURLs(t, client.Context(), browser, panel, s.slug, s.hook.IsSimple())
	s.run(browser, user, create, denied)
}

// AssertNestedResourceSmoke asserts that resource, which nests under a record of its parent
// resource, works end to end under the parent record whose route key is parent, as
// AssertResourceSmoke does for a resource of its own: every page and write goes under that
// record, as /admin/meetups/6/agenda-items, and create creates records of that parent record's,
// since a record of another is a 404 there.
//
//	halogentest.AssertNestedResourceSmoke(t, client, "admin", agenda, editor, "6", func(ctx context.Context) (*models.AgendaItem, error) {
//		slot := models.AgendaItem{MeetupID: 6, Title: "Smoke"}
//		return &slot, model.Create(ctx, &slot)
//	}, moderator)
func AssertNestedResourceSmoke[M any, U auth.Authenticatable](t testing.TB, client *laraveltest.Client, panel string, resource *halogen.Resource[M, U], user *U, parent string, create func(ctx context.Context) (*M, error), denied ...*U) {
	t.Helper()
	s := newSmoke(t, client, resource)
	owner, ok := s.hook.Parent()
	if !ok {
		t.Fatalf("the %s resource nests under no resource: smoke-test it with halogentest.AssertResourceSmoke", s.slug)
	}
	s.shown = owner + "/" + parent + "/" + s.slug
	browser := s.browser(user)
	s.urls = newResourceURLs(t, client.Context(), browser, panel, owner+"."+s.slug, false).under(parent)
	s.run(browser, user, create, denied)
}

// newSmoke returns the smoke test of resource, booted.
func newSmoke[M any, U auth.Authenticatable](t testing.TB, client *laraveltest.Client, resource *halogen.Resource[M, U]) *smoke[M, U] {
	t.Helper()
	hook := hooked(t, resource)
	if err := hook.Boot(); err != nil {
		t.Fatalf("the smoke test's resource doesn't boot: %v", err)
	}

	slug := resource.Labels().Slug

	return &smoke[M, U]{t: t, client: client, hook: hook, slug: slug, shown: slug}
}

// run walks the resource as user, through browser, and then refuses it to each of denied.
func (s *smoke[M, U]) run(browser *webtest.Client, user *U, create func(ctx context.Context) (*M, error), denied []*U) {
	t := s.t
	t.Helper()
	record := s.create(create)
	if abilities := s.denied(user, record); len(abilities) > 0 {
		t.Fatalf("the %s smoke test runs as a user whom the policy allows everything, but it denies them %s", s.slug, strings.Join(abilities, ", "))
	}
	key := s.routeKey(record)
	s.lists(browser)
	s.visit(browser, s.urls.create(), s.component(pageCreate), "the create page")
	edit := s.visit(browser, s.urls.edit(key), s.component(pageEdit), "the edit page")
	form := s.form(edit)
	index, creating, editing, shown := s.urls.index(), s.urls.create(), s.urls.edit(key), s.urls.show(key)

	updated := browser.From(index).WithoutRedirects().PatchJSON(s.urls.route("update", "record", key), form.input(false))
	s.saved(updated, "an update with the edit page's input", func(to string) bool {
		return to == editing || to == shown || to == index
	})

	deleted := browser.From(editing).WithoutRedirects().PostJSON(s.urls.route("actions", "record", key, "action", "delete"), map[string]any{})
	s.saved(deleted, "a delete", func(to string) bool { return to == index })
	s.expect(browser.Get(editing), "the deleted record's edit page", http.StatusNotFound)

	stored := browser.From(creating).WithoutRedirects().PostJSON(s.urls.route("store"), form.input(true))
	s.saved(stored, "a create of the deleted record's values", func(to string) bool {
		if s.hook.IsSimple() {
			return to == creating
		}
		return (to == index || strings.HasPrefix(to, index+"/")) && to != creating
	})

	for _, other := range denied {
		s.refuses(browser, other, s.create(create))
	}
}

// The pages of a resource that the smoke test visits.
const (
	pageIndex  = "Halogen/Resources/Index"
	pageCreate = "Halogen/Resources/Create"
	pageEdit   = "Halogen/Resources/Edit"
)

// smoke is the smoke test of a resource.
type smoke[M any, U auth.Authenticatable] struct {
	t      testing.TB
	client *laraveltest.Client
	// hook is what the test reads of the resource beyond its public API.
	hook testhook.Resource
	slug string
	// shown is the slug that the resource's pages show, a nested resource's under its parent
	// record's path, as meetups/6/agenda-items.
	shown string
	urls  resourceURLs
}

// browser returns a browser of its own that sends its requests as user.
func (s *smoke[M, U]) browser(user *U) *webtest.Client {
	return s.client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context {
		return WithMultiFactorChallengePassed(ctx, user)
	})
}

// create creates a record with create.
func (s *smoke[M, U]) create(create func(ctx context.Context) (*M, error)) *M {
	s.t.Helper()
	record, err := create(s.client.Context())
	if err != nil {
		s.t.Fatalf("the %s smoke test's records: %v", s.slug, err)
	}

	return record
}

// component returns the component of the page name, or of the list, whose modals create and edit
// a simple resource's records.
func (s *smoke[M, U]) component(name string) string {
	if s.hook.IsSimple() {
		return pageIndex
	}

	return name
}

// denied returns the abilities that the resource's policy denies user, on record for those of a
// record.
func (s *smoke[M, U]) denied(user *U, record *M) []string {
	s.t.Helper()
	ctx := auth.WithUser(s.client.Context(), user)
	var denied []string
	for _, check := range []struct {
		ability string
		err     error
	}{
		{"ViewAny", s.hook.AuthorizeViewAny(ctx)},
		{"Create", s.hook.AuthorizeCreate(ctx)},
		{"Update", s.hook.Authorize(ctx, schema.RecordAbilityUpdate, record)},
		{"Delete", s.hook.Authorize(ctx, schema.RecordAbilityDelete, record)},
	} {
		if _, ok := errors.AsType[*auth.Denial](check.err); ok {
			denied = append(denied, check.ability)
		} else if check.err != nil {
			s.t.Fatalf("the %s smoke test's policy fails %s: %v", s.slug, check.ability, check.err)
		}
	}

	return denied
}

// routeKey returns record's route key, as its URLs spell it.
func (s *smoke[M, U]) routeKey(record *M) string {
	s.t.Helper()
	key, err := s.hook.RouteKey(record)
	if err != nil {
		s.t.Fatalf("the %s smoke test's record has no route key: %v", s.slug, err)
	}

	return key
}

// listed is what the list's schema says of its table: the columns that it sorts by, its filters
// and its tabs.
type listed struct {
	Table struct {
		Columns []struct {
			Name     string `json:"name"`
			Sortable bool   `json:"sortable"`
		} `json:"columns"`
		Filters []listedFilter `json:"filters"`
		Tabs    []struct {
			Name string `json:"name"`
		} `json:"tabs"`
	} `json:"table"`
}

// listedFilter is a filter of the list, by its renderer's component.
type listedFilter struct {
	Component string         `json:"component"`
	Name      string         `json:"name"`
	Options   jsontext.Value `json:"options"`
	Multiple  bool           `json:"multiple"`
}

// lists visits the list, sorted by each sortable column, with each filter applied and on each tab.
func (s *smoke[M, U]) lists(browser *webtest.Client) {
	s.t.Helper()
	list := s.visit(browser, s.urls.index(), pageIndex, "the list")
	var schema listed
	if err := json.Unmarshal(list.Props["resource"], &schema); err != nil {
		s.t.Fatalf("the %s smoke test's list: %v", s.slug, err)
	}
	for _, column := range schema.Table.Columns {
		if !column.Sortable {
			continue
		}
		for _, sort := range []string{column.Name, "-" + column.Name} {
			s.visit(browser, s.urls.index("sort", sort), pageIndex, "the list sorted by "+sort)
		}
	}
	for _, filter := range schema.Table.Filters {
		for _, pair := range s.filterValues(browser, filter) {
			s.visit(browser, s.urls.index(pair[0], pair[1]), pageIndex, fmt.Sprintf("the list filtered by %s=%s", pair[0], pair[1]))
		}
	}
	for _, tab := range schema.Table.Tabs {
		s.visit(browser, s.urls.index("filter[tab]", tab.Name), pageIndex, "the list's tab "+tab.Name)
	}
}

// filterValues returns the query string's pairs that apply filter, by its kind.
func (s *smoke[M, U]) filterValues(browser *webtest.Client, filter listedFilter) [][2]string {
	s.t.Helper()
	key := "filter[" + filter.Name + "]"
	switch filter.Component {
	case "TernaryFilter":
		return [][2]string{{key, "1"}, {key, "0"}}
	case "DateFilter":
		return [][2]string{{key, smokeDates}}
	case "SelectFilter":
		first, ok := firstKey(filter.Options)
		if !ok {
			response := browser.GetJSON(s.urls.route("filters.options", "filter", filter.Name))
			s.expect(response, "the options of the "+filter.Name+" filter", http.StatusOK)
			var options []schema.SelectOption
			if err := json.Unmarshal([]byte(response.Body), &options); err != nil {
				s.t.Fatalf("the %s smoke test's options of the %s filter: %v", s.slug, filter.Name, err)
			}
			if len(options) == 0 {
				return nil
			}
			first = options[0].Value
		}
		if filter.Multiple {
			return [][2]string{{key + "[]", first}}
		}
		return [][2]string{{key, first}}
	default:
		return [][2]string{{key, "1"}}
	}
}

// firstKey returns the first key of options, a JSON object, in its order.
func firstKey(options jsontext.Value) (string, bool) {
	decoder := jsontext.NewDecoder(bytes.NewReader(options))
	if open, err := decoder.ReadToken(); err != nil || open.Kind() != '{' {
		return "", false
	}
	key, err := decoder.ReadToken()
	if err != nil || key.Kind() != '"' {
		return "", false
	}

	return key.String(), true
}

// refuses refuses other each ability that the policy denies them on record, whose edit page
// browser, the smoke test's user's, gives the input of the writes.
func (s *smoke[M, U]) refuses(browser *webtest.Client, other *U, record *M) {
	s.t.Helper()
	abilities := s.denied(other, record)
	key := s.routeKey(record)
	denied := s.browser(other)
	list := denied.Get(s.urls.index())
	all := list.Status == http.StatusForbidden
	if len(abilities) == 0 && !all {
		s.t.Fatalf("the %s smoke test's denied user may do everything that the resource does", s.slug)
	}
	isDenied := func(ability string) bool { return all || slices.Contains(abilities, ability) }
	form := s.form(s.visit(browser, s.urls.edit(key), s.component(pageEdit), "the edit page"))
	refused := func(status int) bool { return status == http.StatusForbidden || status == http.StatusNotFound }
	index, creating := s.urls.index(), s.urls.create()

	if isDenied("ViewAny") {
		s.expect(list, "the list, to a denied user", http.StatusForbidden)
	}
	if isDenied("Create") {
		s.expectFunc(denied.Get(creating), "the create page, to a denied user", refused)
		created := denied.From(creating).WithoutRedirects().PostJSON(s.urls.route("store"), form.input(true))
		s.refusedWrite(denied, created, "a create by a denied user", creating)
	}
	if isDenied("Update") {
		s.expectFunc(denied.Get(s.urls.edit(key)), "the edit page, to a denied user", refused)
		updated := denied.From(index).WithoutRedirects().PatchJSON(s.urls.route("update", "record", key), form.input(false))
		s.refusedWrite(denied, updated, "an update by a denied user", index)
	}
	if isDenied("Delete") {
		deleted := denied.From(index).WithoutRedirects().PostJSON(s.urls.route("actions", "record", key, "action", "delete"), map[string]any{})
		s.expectFunc(deleted, "a delete by a denied user", refused)
		s.expect(browser.Get(s.urls.edit(key)), "the edit page of a record that a denied user deleted", http.StatusOK)
	}
}

// refusedWrite asserts that response, to a write that denied is refused, answers 403 or 404, or
// goes back to back, the page that it was sent from, which then shows the panel's danger toast.
func (s *smoke[M, U]) refusedWrite(denied *webtest.Client, response *webtest.Response, step, back string) {
	s.t.Helper()
	if response.Status == http.StatusForbidden || response.Status == http.StatusNotFound {
		return
	}
	s.saved(response, step, func(to string) bool { return to == back })
	page, err := readPage(denied.Get(back))
	if err != nil {
		s.t.Fatalf("the %s smoke test failed at %s: the page it goes back to: %v", s.slug, step, err)
	}
	var flash struct {
		Toasts []schema.Notification `json:"toasts"`
	}
	if len(page.Flash) > 0 {
		_ = json.Unmarshal(page.Flash, &flash)
	}
	if !slices.ContainsFunc(flash.Toasts, func(toast schema.Notification) bool { return toast.Status == schema.StatusDanger }) {
		s.t.Fatalf("the %s smoke test failed at %s, which went back to %s without a danger toast", s.slug, step, back)
	}
}

// visit visits path with browser, and asserts that it answers the page component of the resource,
// whose props, flash and errors the contract describes.
func (s *smoke[M, U]) visit(browser *webtest.Client, path, component, step string) *page {
	s.t.Helper()
	response := browser.Get(path)
	s.expect(response, step, http.StatusOK)
	p, err := readPage(response)
	if err != nil {
		s.t.Fatalf("the %s smoke test failed at %s: %v", s.slug, step, err)
	}
	for _, problem := range checkPage(p, false) {
		s.t.Errorf("the %s smoke test at %s: %s", s.slug, step, problem)
	}
	if _, ok := p.Props["records"]; component == pageIndex && !ok {
		LoadTable(s.t, response)
	}
	var resource struct {
		Slug string `json:"slug"`
	}
	_ = json.Unmarshal(p.Props["resource"], &resource)
	if p.Component != component || resource.Slug != s.shown {
		s.t.Fatalf("the %s smoke test failed at %s, which answered the page %s of the resource %q", s.slug, step, p.Component, resource.Slug)
	}

	return p
}

// saved asserts that response redirects to a path and query string that to accepts.
func (s *smoke[M, U]) saved(response *webtest.Response, step string, to func(string) bool) {
	s.t.Helper()
	location := response.Header.Get("Location")
	if response.Status >= 300 && response.Status < 400 && location != "" && to(pathOf(location)) {
		return
	}
	s.fail(response, step)
}

// expect asserts that response answers status.
func (s *smoke[M, U]) expect(response *webtest.Response, step string, status int) {
	s.t.Helper()
	s.expectFunc(response, step, func(got int) bool { return got == status })
}

// expectFunc asserts that response answers a status that expected accepts.
func (s *smoke[M, U]) expectFunc(response *webtest.Response, step string, expected func(int) bool) {
	s.t.Helper()
	if !expected(response.Status) {
		s.fail(response, step)
	}
}

func (s *smoke[M, U]) fail(response *webtest.Response, step string) {
	s.t.Helper()
	location := ""
	if to := response.Header.Get("Location"); to != "" {
		location = " to " + to
	}
	body := response.Body
	if len(body) > 2000 {
		body = body[:2000]
	}
	s.t.Fatalf("the %s smoke test failed at %s, which answered %d%s\n\n%s", s.slug, step, response.Status, location, body)
}

// smokeForm is a record page's form: its fields, inside layouts or not, and the record that it
// starts from.
type smokeForm struct {
	fields []smokeField
	record map[string]jsontext.Value
}

// smokeField is a field of a form, by its renderer's component.
type smokeField struct {
	Component string           `json:"component"`
	Name      string           `json:"name"`
	Type      string           `json:"type"`
	Children  []jsontext.Value `json:"children"`
}

// form returns the form of p, an edit page, or a simple resource's list with its edit modal open.
func (s *smoke[M, U]) form(p *page) smokeForm {
	s.t.Helper()
	var props struct {
		Resource struct {
			Form struct {
				Components []jsontext.Value `json:"components"`
			} `json:"form"`
		} `json:"resource"`
		Record      map[string]jsontext.Value `json:"record"`
		RecordModal struct {
			Record map[string]jsontext.Value `json:"record"`
		} `json:"recordModal"`
	}
	raw, err := json.Marshal(p.Props)
	if err == nil {
		err = json.Unmarshal(raw, &props)
	}
	if err != nil {
		s.t.Fatalf("the %s smoke test's edit page: %v", s.slug, err)
	}
	form := smokeForm{record: props.Record}
	if s.hook.IsSimple() {
		form.record = props.RecordModal.Record
	}
	form.fields = fieldsOf(props.Resource.Form.Components)

	return form
}

// fieldsOf returns the fields among components, inside layouts or not.
func fieldsOf(components []jsontext.Value) []smokeField {
	var fields []smokeField
	for _, component := range components {
		var field smokeField
		if json.Unmarshal(component, &field) != nil {
			continue
		}
		fields = append(fields, field)
		fields = append(fields, fieldsOf(field.Children)...)
	}

	return fields
}

// input returns what the form submits of its record: its fields' values with the record's
// version, as the edit page saves them, or for create, as the create page submits them, with each
// password field filled in and no upload, as a create has none of the record's files.
func (f smokeForm) input(create bool) map[string]jsontext.Value {
	input := map[string]jsontext.Value{}
	for _, field := range f.fields {
		value, ok := f.record[field.Name]
		switch {
		case field.Name == "":
		case create && field.Component == "TextInput" && field.Type == "password":
			input[field.Name] = jsontext.Value(`"` + smokePassword + `"`)
		case create && field.Component == "FileUpload":
		case ok:
			input[field.Name] = value
		}
	}
	if version, ok := f.record["version"]; ok && !create {
		input["version"] = version
	}

	return input
}
