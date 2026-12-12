package halogentest

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"slices"
	"testing"

	"go.laravel.com/webtest"
)

// The assertions on a resource's list page: the records that its table
// shows and counts, its columns and its filters. Each reads response, the
// list's page, checks its props against the contract, and fails t with what
// it expected and what the page holds.

// AssertCanSeeTableRecords asserts that the list shows the records whose
// route keys are keys: ids, or slugs when the model's route key is a slug.
func AssertCanSeeTableRecords(t testing.TB, response *webtest.Response, keys ...any) {
	t.Helper()
	shown := tableRecordKeys(t, response)
	for _, key := range keys {
		if text := fmt.Sprint(key); !slices.Contains(shown, text) {
			t.Errorf("expected the table to show the record %s, but it shows %v", text, shown)
		}
	}
}

// AssertCanNotSeeTableRecords asserts that the list doesn't show the records
// whose route keys are keys.
func AssertCanNotSeeTableRecords(t testing.TB, response *webtest.Response, keys ...any) {
	t.Helper()
	shown := tableRecordKeys(t, response)
	for _, key := range keys {
		if text := fmt.Sprint(key); slices.Contains(shown, text) {
			t.Errorf("expected the table not to show the record %s, but it shows %v", text, shown)
		}
	}
}

// AssertCountTableRecords asserts the number of records that the list
// matches, its paginator's total. A list that pages without counting, by
// number or by cursor, counts the rows of its page.
func AssertCountTableRecords(t testing.TB, response *webtest.Response, count int) {
	t.Helper()
	records := tableRecords(t, listPage(t, response))
	actual := len(records.Data)
	if records.Total != nil {
		actual = *records.Total
	}
	if actual != count {
		t.Errorf("expected the table to have %d records, but it has %d", count, actual)
	}
}

// AssertTableColumnExists asserts that the resource's table has the column
// name: a column of the model by its column's name, a relationship's by the
// names that its constructor gives, such as author__name or comments_count,
// and a computed one by the name that it was given.
func AssertTableColumnExists(t testing.TB, response *webtest.Response, name string) {
	t.Helper()
	if names := tableComponents(t, response, "columns"); !slices.Contains(names, name) {
		t.Errorf("expected the table to have the column %s, but it has %v", name, names)
	}
}

// AssertTableFilterExists asserts that the resource's table has the filter
// name, which reads filter[name]: a column's filter is named after the
// column, a relationship's after the relationship, and a query filter as it
// was constructed.
func AssertTableFilterExists(t testing.TB, response *webtest.Response, name string) {
	t.Helper()
	if names := tableComponents(t, response, "filters"); !slices.Contains(names, name) {
		t.Errorf("expected the table to have the filter %s, but it has %v", name, names)
	}
}

// listPage returns the list page that response holds, failing t on another
// page and on props that the contract refuses.
func listPage(t testing.TB, response *webtest.Response) *page {
	t.Helper()
	p, err := readPage(response)
	if err != nil {
		t.Fatalf("expected a list page: %v", err)
	}
	if p.Component != "Halogen/Resources/Index" {
		t.Fatalf("expected a list page, but the page is %s", p.Component)
	}
	isPartial := response.Request != nil && response.Request.Header.Get("X-Inertia-Partial-Component") != ""
	if problems := checkPage(p, isPartial); len(problems) > 0 {
		t.Fatalf("the list page breaks the contract: %v", problems)
	}

	return p
}

// listRecords are the records of a list's page, and its paginator's total,
// which a list that pages without counting has none of.
type listRecords struct {
	Data  []map[string]jsontext.Value `json:"data"`
	Total *int                        `json:"total"`
}

// tableRecords returns the records of p, a list page.
func tableRecords(t testing.TB, p *page) listRecords {
	t.Helper()
	var records listRecords
	if err := json.Unmarshal(p.Props["records"], &records, json.RejectUnknownMembers(false)); err != nil {
		t.Fatalf("the list page has no records: %v", err)
	}

	return records
}

// tableRecordKeys returns the route keys of the records that the list
// shows, as text.
func tableRecordKeys(t testing.TB, response *webtest.Response) []string {
	t.Helper()
	p := listPage(t, response)
	resource := listResource(t, p)
	var keys []string
	for _, record := range tableRecords(t, p).Data {
		var key any
		if err := json.Unmarshal(record[resource.RecordRouteKeyName], &key); err != nil {
			t.Fatalf("a record of the list has no %s, its route key", resource.RecordRouteKeyName)
		}
		keys = append(keys, fmt.Sprint(key))
	}

	return keys
}

// listedResource is what the assertions read of a list's resource prop.
type listedResource struct {
	RecordRouteKeyName string `json:"recordRouteKeyName"`
	Table              struct {
		Columns []struct {
			Name string `json:"name"`
		} `json:"columns"`
		Filters []struct {
			Name string `json:"name"`
		} `json:"filters"`
	} `json:"table"`
}

// listResource returns the resource prop of p, a list page.
func listResource(t testing.TB, p *page) listedResource {
	t.Helper()
	var resource listedResource
	if err := json.Unmarshal(p.Props["resource"], &resource, json.RejectUnknownMembers(false)); err != nil {
		t.Fatalf("the list page has no resource: %v", err)
	}

	return resource
}

// tableComponents returns the names of the table's columns or filters.
func tableComponents(t testing.TB, response *webtest.Response, kind string) []string {
	t.Helper()
	table := listResource(t, listPage(t, response)).Table
	var names []string
	switch kind {
	case "columns":
		for _, column := range table.Columns {
			names = append(names, column.Name)
		}
	case "filters":
		for _, filter := range table.Filters {
			names = append(names, filter.Name)
		}
	}

	return names
}
