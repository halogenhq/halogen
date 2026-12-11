package halogentest

import (
	"encoding/json/v2"
	"net/url"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/schema"
)

// RelationManager is the relation manager of a relation under a record: the
// requests that its tab, its modals and its actions send, each through the
// browser that runs them.
//
//	posts := halogentest.NewRelationManager("/admin/forge/staff/3", "posts")
//	posts.Store(author, map[string]any{"title": "From the manager"}).AssertFound()
//	halogentest.ReadRelationManager(t, posts.Page(author), "posts").AssertCanSeeRecords(61)
type RelationManager struct {
	record   string
	relation string
	query    url.Values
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
// the edit modal does, with the version that its Edit read.
func (m *RelationManager) Update(browser *webtest.Client, key, input any) *webtest.Response {
	return browser.From(m.PageURL()).PatchJSON(m.url("/"+keyText(key)), input)
}

// CallAction runs the row action named name, such as detach or the host's
// publish, on the related record whose route key is key, with input as its
// modal's values.
func (m *RelationManager) CallAction(browser *webtest.Client, key any, name string, input any) *webtest.Response {
	if input == nil {
		input = map[string]any{}
	}

	return browser.From(m.PageURL()).PostJSON(m.url("/"+keyText(key)+"/actions/"+url.PathEscape(name)), input)
}

// CallBulkAction runs the toolbar action named name, such as detach, on
// the related records whose route keys are keys, with input as its modal's
// values.
func (m *RelationManager) CallBulkAction(browser *webtest.Client, name string, keys []string, input any) *webtest.Response {
	if input == nil {
		input = map[string]any{}
	}

	return browser.From(m.PageURL()).PostJSON(m.url("/bulk-actions/"+url.PathEscape(name)), map[string]any{"keys": keys, "input": input})
}

// Link runs the header action named name, attach or associate, on the
// records whose keys are keys, as its modal does.
func (m *RelationManager) Link(browser *webtest.Client, name string, keys ...any) *webtest.Response {
	records := make([]string, len(keys))
	for i, key := range keys {
		records[i] = keyText(key)
	}

	return browser.From(m.PageURL()).PostJSON(m.url("/actions/"+url.PathEscape(name)), map[string]any{"records": records})
}

// Linkable fetches the records that the header action named name may link,
// whose title contains search, as its modal's select options.
func (m *RelationManager) Linkable(browser *webtest.Client, name, search string) *webtest.Response {
	return browser.GetJSON(m.url("/actions/"+url.PathEscape(name)+"/fields/records/options") + "?" + url.Values{"search": {search}}.Encode())
}

// Options fetches the options of the relationship select on field of the
// manager's form, whose title contains search.
func (m *RelationManager) Options(browser *webtest.Client, field, search string) *webtest.Response {
	return browser.GetJSON(m.url("/fields/"+url.PathEscape(field)+"/options") + "?" + url.Values{"search": {search}}.Encode())
}

// openQuery returns the query string that opens the manager's tab, with its
// table's state.
func (m *RelationManager) openQuery() string {
	query := url.Values{"relation": {m.relation}}
	for key, values := range m.query {
		query[key] = values
	}

	return query.Encode()
}

// url returns the URL of the manager's route at path.
func (m *RelationManager) url(path string) string {
	return m.record + "/relations/" + url.PathEscape(m.relation) + path
}

// keyText returns key as a URL's segment spells it.
func keyText(key any) string {
	text, _ := json.Marshal(key)
	var plain string
	if json.Unmarshal(text, &plain) == nil {
		return plain
	}

	return string(text)
}

// RelationManagerTable is the table of a relation manager as a page shows
// it, whose assertions read its records, their abilities and their
// actions.
type RelationManagerTable struct {
	table *table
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
	read := &RelationManagerTable{table: &table{t: t, name: "the " + relation + " relation manager"}}
	if err := json.Unmarshal(raw, &read.table.props); err != nil {
		t.Fatalf("the table of the %s relation manager doesn't read: %v", relation, err)
	}
	if err := json.Unmarshal(raw, &read.Table); err != nil {
		t.Fatalf("the table of the %s relation manager doesn't read: %v", relation, err)
	}

	return read
}

// Keys returns the route keys of the table's records, in its order.
func (m *RelationManagerTable) Keys() []string {
	m.table.t.Helper()

	return m.table.keys()
}

// AssertCanSeeRecords asserts that the table shows the related records
// whose route keys are keys.
func (m *RelationManagerTable) AssertCanSeeRecords(keys ...any) *RelationManagerTable {
	m.table.t.Helper()
	shown := m.table.keys()
	for _, key := range keys {
		if text := keyText(key); !slices.Contains(shown, text) {
			m.table.t.Errorf("expected %s to show the record %s, but it shows %v", m.table.name, text, shown)
		}
	}

	return m
}

// AssertCanNotSeeRecords asserts that the table doesn't show the related
// records whose route keys are keys.
func (m *RelationManagerTable) AssertCanNotSeeRecords(keys ...any) *RelationManagerTable {
	m.table.t.Helper()
	shown := m.table.keys()
	for _, key := range keys {
		if text := keyText(key); slices.Contains(shown, text) {
			m.table.t.Errorf("expected %s not to show the record %s, but it shows %v", m.table.name, text, shown)
		}
	}

	return m
}

// AssertRecordAllowed asserts that the table lets the user ability the
// related record whose route key is key.
func (m *RelationManagerTable) AssertRecordAllowed(ability schema.RecordAbility, key any) *RelationManagerTable {
	m.table.t.Helper()
	m.table.assertAbility(ability, key, true)

	return m
}

// AssertRecordForbidden asserts that the table doesn't let the user ability
// the related record whose route key is key.
func (m *RelationManagerTable) AssertRecordForbidden(ability schema.RecordAbility, key any) *RelationManagerTable {
	m.table.t.Helper()
	m.table.assertAbility(ability, key, false)

	return m
}

// AssertRecordActionVisible asserts that the row of the related record
// whose route key is key shows the action named name, enabled or not.
func (m *RelationManagerTable) AssertRecordActionVisible(key any, name string) *RelationManagerTable {
	m.table.t.Helper()
	if _, ok := m.Table.RecordActions[keyText(key)][name]; !ok {
		m.table.t.Fatalf("expected the row %s of %s to show the %s action, but it shows %v", keyText(key), m.table.name, name, stateNames(m.Table.RecordActions[keyText(key)]))
	}

	return m
}

// AssertRecordActionHidden asserts that the row of the related record whose
// route key is key doesn't show the action named name.
func (m *RelationManagerTable) AssertRecordActionHidden(key any, name string) *RelationManagerTable {
	m.table.t.Helper()
	if _, ok := m.Table.RecordActions[keyText(key)][name]; ok {
		m.table.t.Fatalf("expected the row %s of %s to hide the %s action, but it shows it", keyText(key), m.table.name, name)
	}

	return m
}

// AssertBulkActionVisible asserts that the table offers the toolbar action
// named name on the selected records.
func (m *RelationManagerTable) AssertBulkActionVisible(name string) *RelationManagerTable {
	m.table.t.Helper()
	m.table.assertBulkAction(name, true)

	return m
}

// AssertBulkActionHidden asserts that the table doesn't offer the toolbar
// action named name.
func (m *RelationManagerTable) AssertBulkActionHidden(name string) *RelationManagerTable {
	m.table.t.Helper()
	m.table.assertBulkAction(name, false)

	return m
}

// AssertHeaderActionVisible asserts that the table's header shows the
// action named name, such as create, attach or associate.
func (m *RelationManagerTable) AssertHeaderActionVisible(name string) *RelationManagerTable {
	m.table.t.Helper()
	if shown := actionNames(m.table.t, m.table.resource().Table.HeaderActions); !slices.Contains(shown, name) {
		m.table.t.Fatalf("expected the header of %s to show the %s action, but it shows %v", m.table.name, name, shown)
	}

	return m
}

// AssertHeaderActionHidden asserts that the table's header doesn't show the
// action named name.
func (m *RelationManagerTable) AssertHeaderActionHidden(name string) *RelationManagerTable {
	m.table.t.Helper()
	if shown := actionNames(m.table.t, m.table.resource().Table.HeaderActions); slices.Contains(shown, name) {
		m.table.t.Fatalf("expected the header of %s to hide the %s action, but it shows it", m.table.name, name)
	}

	return m
}

// AssertActionHasLabel asserts the label of the action named name among
// the table's record, toolbar and header actions.
func (m *RelationManagerTable) AssertActionHasLabel(name, label string) *RelationManagerTable {
	m.table.t.Helper()
	assertActionLabel(m.table.t, m.table.actionLists(), name, label)

	return m
}

// stateNames returns the names of states, sorted.
func stateNames(states map[string]schema.RecordActionState) []string {
	names := make([]string, 0, len(states))
	for name := range states {
		names = append(names, name)
	}
	slices.Sort(names)

	return names
}
