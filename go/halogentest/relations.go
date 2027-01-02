package halogentest

import (
	"cmp"
	"encoding/json/v2"
	"maps"
	"net/url"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/internal/contract"
	"halogenhq.dev/halogen/schema"
)

// RelationManager is the relation manager of a relation under a record: the
// requests that its tab, its modals and its actions send, each through the
// browser that runs them.
//
//	posts := halogentest.NewRelationManager("/admin/forge/staff/3", "posts")
//	posts.Store(author, map[string]any{"title": "From the manager"}).AssertFound()
//	halogentest.ReadRelationManager(t, posts.Page(author), "posts").AssertCanSeeTableRecords(61)
type RelationManager struct {
	record   string
	relation string
	query    url.Values
	// The version of the related record that a save names, or "" for any.
	shown schema.RecordVersion
}

// NewRelationManager returns the manager of the relation named relation,
// such as posts or reviewed_posts, under the record whose View page is at
// record, such as /admin/forge/staff/3.
func NewRelationManager(record, relation string) *RelationManager {
	return &RelationManager{record: record, relation: relation, query: url.Values{}}
}

// Query returns a copy of the manager whose table's state holds value at
// key, under the manager's namespace, as its page's query string does:
// Query("page", "2") is posts[page]=2, and Query("filter[stage]", "draft")
// is posts[filter][stage]=draft.
func (m *RelationManager) Query(key, value string) *RelationManager {
	name, rest, _ := strings.Cut(key, "[")
	if rest != "" {
		rest = "[" + rest
	}
	copied := *m
	copied.query = url.Values{}
	for k, values := range m.query {
		copied.query[k] = slices.Clone(values)
	}
	copied.query.Add(m.relation+"["+name+"]"+rest, value)

	return &copied
}

// Search returns a copy of the manager whose table searches search.
func (m *RelationManager) Search(search string) *RelationManager {
	return m.Query("search", search)
}

// AtVersion returns a copy of the manager whose Update runs only at version,
// the related record's as its Edit carries it under $version. A save at an
// older one writes nothing and goes back with a conflict. Without it, a save
// runs at any version.
func (m *RelationManager) AtVersion(version schema.RecordVersion) *RelationManager {
	copied := *m
	copied.shown = version

	return &copied
}

// Prop returns the prop of the edit and View pages that holds the manager's
// table, such as relationManager:posts.
func (m *RelationManager) Prop() string {
	return "relationManager:" + m.relation
}

// PageURL returns the URL of the record's edit page with the manager's tab
// open, which sends its table with the page, and its table's state.
func (m *RelationManager) PageURL() string {
	return m.record + "/edit?" + m.openQuery()
}

// ViewPageURL returns the URL of the record's View page with the manager's
// tab open, whose table only reads.
func (m *RelationManager) ViewPageURL() string {
	return m.record + "?" + m.openQuery()
}

// Page visits the record's edit page with the manager's tab open.
func (m *RelationManager) Page(browser *webtest.Client) *webtest.Response {
	return browser.Get(m.PageURL())
}

// Reload reloads the manager's table alone, as its tab does when it shows:
// a partial reload of the record's edit page, whose URL doesn't open the
// tab, for the table's prop.
func (m *RelationManager) Reload(browser *webtest.Client) *webtest.Response {
	path := m.record + "/edit"
	if len(m.query) > 0 {
		path += "?" + m.query.Encode()
	}

	return browser.Get(path).ReloadOnly(m.Prop())
}

// Store creates a related record from input, as the create modal does.
func (m *RelationManager) Store(browser *webtest.Client, input any) *webtest.Response {
	return browser.From(m.PageURL()).PostJSON(m.url(""), input)
}

// Edit fetches the record of the edit modal of the related record whose
// route key is key, as JSON.
func (m *RelationManager) Edit(browser *webtest.Client, key any) *webtest.Response {
	return browser.GetJSON(m.url("/" + keyText(key)))
}

// View fetches the record of the View modal of the related record whose
// route key is key, which the rows' View opens.
func (m *RelationManager) View(browser *webtest.Client, key any) *webtest.Response {
	return browser.GetJSON(m.url("/"+keyText(key)) + "?operation=view")
}

// Update saves the related record whose route key is key from input, as
// the edit modal does, at the version of AtVersion.
func (m *RelationManager) Update(browser *webtest.Client, key, input any) *webtest.Response {
	return browser.From(m.PageURL()).WithHeader("If-Match", cmp.Or(string(m.shown), anyVersion)).PatchJSON(m.url("/"+keyText(key)), input)
}

// FormState returns a change of a live field of the create modal's form, whose state before the
// change is state, as [Resource.FormState] does for a resource's form. [FormState.Record] turns
// it into the edit modal's of a related record.
func (m *RelationManager) FormState(state map[string]any) *FormState {
	return &FormState{url: m.url("/form-state"), state: maps.Clone(state)}
}

// CallAction runs the row action named name, such as detach or the host's
// publish, on the related record whose route key is key, at any version,
// with input as its modal's values.
func (m *RelationManager) CallAction(browser *webtest.Client, key any, name string, input any) *webtest.Response {
	if input == nil {
		input = map[string]any{}
	}

	return browser.From(m.PageURL()).WithHeader("If-Match", anyVersion).PostJSON(m.url("/"+keyText(key)+"/actions/"+url.PathEscape(name)), input)
}

// CallBulkAction runs the toolbar action named name, such as detach, on
// the related records whose route keys are keys, with input as its modal's
// values.
func (m *RelationManager) CallBulkAction(browser *webtest.Client, name string, keys []any, input any) *webtest.Response {
	if input == nil {
		input = map[string]any{}
	}

	return browser.From(m.PageURL()).PostJSON(m.url("/bulk-actions/"+url.PathEscape(name)), bulkRun(keys, input))
}

// Link runs the header action named name, attach or associate, on the
// records whose keys are keys, as its modal does.
func (m *RelationManager) Link(browser *webtest.Client, name string, keys ...any) *webtest.Response {
	return browser.From(m.PageURL()).PostJSON(m.url("/actions/"+url.PathEscape(name)), map[string]any{"records": keyTexts(keys)})
}

// AttachWith runs the header action attach on the records whose keys are
// keys, as its modal does, with input as the values of its join-row fields.
func (m *RelationManager) AttachWith(browser *webtest.Client, input map[string]any, keys ...any) *webtest.Response {
	body := map[string]any{}
	maps.Copy(body, input)
	body["records"] = keyTexts(keys)

	return browser.From(m.PageURL()).PostJSON(m.url("/actions/attach"), body)
}

// Linkable fetches the records that the header action named name may link,
// whose title contains search, as its modal's select options.
func (m *RelationManager) Linkable(browser *webtest.Client, name, search string) *webtest.Response {
	return browser.GetJSON(m.url("/actions/"+url.PathEscape(name)+"/fields/records/options") + "?" + url.Values{"search": {search}}.Encode())
}

// LinkableTable fetches the table that the picker of the header action named
// name opens, under query, a list's own parameters such as sort and
// filter[published], as its select's options are fetched. [ReadSelectTable]
// reads it.
func (m *RelationManager) LinkableTable(browser *webtest.Client, name string, query url.Values) *webtest.Response {
	return browser.GetJSON(m.url("/actions/"+url.PathEscape(name)+"/fields/records/table") + "?" + query.Encode())
}

// SelectTable fetches the table that the relationship select on field of the
// manager's form opens to choose from, under query, as
// [RelationManager.LinkableTable] does.
func (m *RelationManager) SelectTable(browser *webtest.Client, field string, query url.Values) *webtest.Response {
	return browser.GetJSON(m.url("/fields/"+url.PathEscape(field)+"/table") + "?" + query.Encode())
}

// Options fetches the options of the relationship select on field of the
// manager's form, whose title contains search.
func (m *RelationManager) Options(browser *webtest.Client, field, search string) *webtest.Response {
	return browser.GetJSON(m.url("/fields/"+url.PathEscape(field)+"/options") + "?" + url.Values{"search": {search}}.Encode())
}

func (m *RelationManager) openQuery() string {
	query := url.Values{"relation": {m.relation}}
	for key, values := range m.query {
		query[key] = values
	}

	return query.Encode()
}

func (m *RelationManager) url(path string) string {
	return m.record + "/relations/" + url.PathEscape(m.relation) + path
}

// ReadSelectTable returns the table that response holds, which a
// relationship select opens to choose from, failing t when it breaks the
// contract. Its options hold a choice for each of its records, in their
// order.
func ReadSelectTable(t testing.TB, response *webtest.Response) schema.SelectTable {
	t.Helper()
	var table schema.SelectTable
	readDefinition(t, response.AssertOK(), contract.DefinitionSelectTable, &table)

	return table
}

// RelationManagerTable is the table of a relation manager as a page shows
// it, which a list page's assertions read: its records, what they let the
// user do and their actions.
type RelationManagerTable struct {
	listAssertions[*RelationManagerTable]
	// Table is the manager's table as the contract types it.
	Table schema.RelationManagerTable
}

// ReadRelationManager returns the table of the manager of relation that
// response holds, an edit or View page with the manager's tab open or a
// partial reload of its prop, failing t when the page breaks the contract
// or holds no such table.
func ReadRelationManager(t testing.TB, response *webtest.Response, relation string) *RelationManagerTable {
	t.Helper()
	p := readCheckedPage(t, response)
	prop := "relationManager:" + relation
	raw, ok := p.Props[prop]
	if !ok {
		t.Fatalf("expected the page %s to hold the table of the %s relation manager, %s", p.Component, relation, prop)
	}
	read := &RelationManagerTable{}
	read.self, read.table = read, &table{t: t, name: "the " + relation + " relation manager", request: response.Request}
	if err := json.Unmarshal(raw, &read.table.props); err != nil {
		t.Fatalf("the table of the %s relation manager doesn't read: %v", relation, err)
	}
	if err := json.Unmarshal(raw, &read.Table); err != nil {
		t.Fatalf("the table of the %s relation manager doesn't read: %v", relation, err)
	}

	return read
}
