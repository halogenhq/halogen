package halogentest

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"net/url"
	"testing"

	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/schema"
)

// UpdateColumn writes value to the column name of the record whose page is
// at record, such as /admin/forge/posts/12, as the list's editable cell
// does, from version, the record's version as the list showed it, which
// TableRecordVersion returns, or none for a resource without versions:
//
//	version := halogentest.TableRecordVersion(t, list, post.ID)
//	halogentest.UpdateColumn(editor.From("/admin/forge/posts"), record, "featured", true, version).AssertFound()
func UpdateColumn(browser *webtest.Client, record, name string, value any, version *schema.RecordVersion) *webtest.Response {
	body := map[string]any{"value": value}
	if version != nil {
		body["version"] = version
	}

	return browser.PatchJSON(record+"/columns/"+url.PathEscape(name), body)
}

// Reorder puts the records of the reorderable list at resource, such as
// /admin/forge/categories, in the order of keys, their route keys, as the
// list sends the order once the user drops a row:
//
//	halogentest.Reorder(editor.From("/admin/forge/categories"), "/admin/forge/categories", "releases", "news").AssertFound()
func Reorder(browser *webtest.Client, resource string, keys ...string) *webtest.Response {
	return browser.PostJSON(resource+"/reorderings", map[string]any{"keys": keys})
}

// TableRecordVersion returns the version of the record whose route key is
// key as response, a list page, carries it in its recordVersions, which a
// cell's write sends back, failing t when the list carries none.
func TableRecordVersion(t testing.TB, response *webtest.Response, key any) *schema.RecordVersion {
	t.Helper()
	p := listPage(t, response)
	var versions map[string]jsontext.Value
	if err := json.Unmarshal(p.Props["recordVersions"], &versions); err != nil {
		t.Fatalf("the list page has no record versions: %v", err)
	}
	encoded, ok := versions[fmt.Sprint(key)]
	if !ok {
		t.Fatalf("the list carries no version of the record %v", key)
	}
	var version schema.RecordVersion
	if err := json.Unmarshal(encoded, &version); err != nil {
		t.Fatalf("the record %v's version %s: %v", key, encoded, err)
	}

	return &version
}

// AssertCellDisabled asserts that the cell of the column name in the row of
// the record whose route key is key, on response, a list page, is
// read-only, as the column's DisabledFunc makes it.
func AssertCellDisabled(t testing.TB, response *webtest.Response, key any, name string) {
	t.Helper()
	if !cellDisabled(t, response, key, name) {
		t.Errorf("expected the %s cell of the record %v to be read-only, but it is editable", name, key)
	}
}

// AssertCellEnabled asserts that the cell of the column name in the row of
// the record whose route key is key, on response, a list page, is editable.
func AssertCellEnabled(t testing.TB, response *webtest.Response, key any, name string) {
	t.Helper()
	if cellDisabled(t, response, key, name) {
		t.Errorf("expected the %s cell of the record %v to be editable, but it is read-only", name, key)
	}
}

// cellDisabled reports whether the row of the record key, on response, a
// list page, carries a read-only state for its cell of the column name.
func cellDisabled(t testing.TB, response *webtest.Response, key any, name string) bool {
	t.Helper()
	state := cellState(t, response, key, name)
	return state.Disabled != nil && *state.Disabled
}

// AssertCellLabel checks the label that a relationship select renders for a record.
func AssertCellLabel(t testing.TB, response *webtest.Response, key any, name, want string) {
	t.Helper()
	state := cellState(t, response, key, name)
	if state.Label == nil || *state.Label != want {
		t.Errorf("the %s cell of record %v should show %q, got %+v", name, key, want, state)
	}
}

func cellState(t testing.TB, response *webtest.Response, key any, name string) schema.CellState {
	t.Helper()
	p := listPage(t, response)
	resource := listResource(t, p)
	for _, row := range tableRecords(t, p).Data {
		var rowKey any
		if err := json.Unmarshal(row[resource.RecordRouteKeyName], &rowKey); err != nil || fmt.Sprint(rowKey) != fmt.Sprint(key) {
			continue
		}
		var cells map[string]schema.CellState
		if states, ok := row[schema.CellStates]; ok {
			if err := json.Unmarshal(states, &cells); err != nil {
				t.Fatalf("the record %v's cells: %v", key, err)
			}
		}
		return cells[name]
	}
	t.Fatalf("the list shows no record %v", key)

	return schema.CellState{}
}
