package bind

import (
	"encoding/json/v2"
	"testing"

	"halogenhq.dev/halogen/schema"
)

func TestAListsQueryKeepsWhatItsTableAllows(t *testing.T) {
	table := &Table{
		Schema:     schema.Table{DefaultSort: &schema.DefaultSort{Column: "title"}},
		Sortable:   []string{"title", "words"},
		Searchable: []string{"title"},
		PageSizes:  []int{25, 10},
		Filters: []Filter{
			{Name: "status", Default: &schema.FilterValue{Value: "draft"}},
			{Name: "words"},
		},
		Tabs: []Tab{{Name: "all"}, {Name: "needs_review"}},
	}
	tests := []struct {
		query string
		want  string
	}{
		{
			"",
			`{"cursor":null,"filters":{"status":"draft","tab":"all"},"group":null,"page":1,"perPage":25,"search":null,"searchColumns":{},"sort":[{"name":"title","descending":false}]}`,
		},
		{
			"search=+rust+&sort=-words,secret&tab=needs_review&page=3&per_page=10&filter[words][min]=5&filter[words][max]=9&filter[secret]=1",
			`{"cursor":null,"filters":{"tab":"needs_review","words":{"max":"9","min":"5"}},"group":null,"page":3,"perPage":10,"search":"rust","searchColumns":{},"sort":[{"name":"words","descending":true}]}`,
		},
		{
			"filter[]=&tab=nowhere&per_page=7&page=-2",
			`{"cursor":null,"filters":{"tab":"all"},"group":null,"page":1,"perPage":25,"search":null,"searchColumns":{},"sort":[{"name":"title","descending":false}]}`,
		},
		{
			"filter%5Bstatus%5D%5B%5D=draft&filter[status][]=ready&filter[status][]=",
			`{"cursor":null,"filters":{"status":["draft","ready"],"tab":"all"},"group":null,"page":1,"perPage":25,"search":null,"searchColumns":{},"sort":[{"name":"title","descending":false}]}`,
		},
		{
			"filter[tab]=needs_review&filter[words]=9",
			`{"cursor":null,"filters":{"tab":"needs_review","words":"9"},"group":null,"page":1,"perPage":25,"search":null,"searchColumns":{},"sort":[{"name":"title","descending":false}]}`,
		},
		{
			"filter[tab]=needs_review",
			`{"cursor":null,"filters":{"status":"draft","tab":"needs_review"},"group":null,"page":1,"perPage":25,"search":null,"searchColumns":{},"sort":[{"name":"title","descending":false}]}`,
		},
		{
			"filter[status=x&filter[status]x=y&filter[][a]=b",
			`{"cursor":null,"filters":{"tab":"all"},"group":null,"page":1,"perPage":25,"search":null,"searchColumns":{},"sort":[{"name":"title","descending":false}]}`,
		},
	}
	for _, test := range tests {
		got, err := json.Marshal(ParseQuery(test.query, table), json.Deterministic(true))
		if err != nil {
			t.Fatal(err)
		}
		var have, want any
		if err := json.Unmarshal(got, &have); err != nil {
			t.Fatal(err)
		}
		if err := json.Unmarshal([]byte(test.want), &want); err != nil {
			t.Fatal(err)
		}
		if gotText, wantText := mustText(t, have), mustText(t, want); gotText != wantText {
			t.Errorf("?%s reads\n%s\nnot\n%s", test.query, gotText, wantText)
		}
	}
}

func TestAFiltersValuesStopAtTheirLimits(t *testing.T) {
	filters := map[string]schema.FilterValue{}
	for range maxFilterValues + 5 {
		readFilterKey(filters, "[status][]", "draft")
	}
	if got := len(filters["status"].Values); got != maxFilterValues {
		t.Errorf("a filter takes %d values", got)
	}
	deep := "[deep]"
	for range maxFilterDepth + 1 {
		deep += "[a]"
	}
	readFilterKey(filters, deep, "x")
	if _, ok := filters["deep"]; ok {
		t.Error("a filter nests past its depth")
	}
}

func mustText(t *testing.T, value any) string {
	t.Helper()
	encoded, err := json.Marshal(value, json.Deterministic(true))
	if err != nil {
		t.Fatal(err)
	}

	return string(encoded)
}
