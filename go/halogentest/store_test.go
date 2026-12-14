package halogentest_test

import (
	"cmp"
	"context"
	"maps"
	"slices"
	"strconv"
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
)

// The store of these tests is a fixture: notes kept in memory, which a
// resource would list, find, save with a version and delete.

type note struct {
	Key  string `json:"key"`
	Size int64  `json:"size"`
	Text string `json:"text"`
}

type reader struct{ ID int64 }

type notes struct {
	rows     map[string]note
	versions map[string]int
}

func newNotes() *notes {
	return &notes{
		rows: map[string]note{
			"alpha.txt": {Key: "alpha.txt", Size: 3, Text: "a"},
			"beta.md":   {Key: "beta.md", Size: 3, Text: "b"},
			"gamma.txt": {Key: "gamma.txt", Size: 1, Text: "c"},
			"delta.md":  {Key: "delta.md", Size: 9, Text: "d"},
			"secret":    {Key: "secret", Size: 2, Text: "e"},
		},
		versions: map[string]int{},
	}
}

func (*notes) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"key", "size"}, Searchable: true}
}

func (s *notes) Records(_ context.Context, query halogen.SourceQuery, _ *reader) (halogen.SourcePage[note], error) {
	var rows []note
	for _, key := range slices.Sorted(maps.Keys(s.rows)) {
		if key != "secret" && strings.Contains(key, query.Search) {
			rows = append(rows, s.rows[key])
		}
	}
	slices.SortStableFunc(rows, func(a, b note) int {
		for _, level := range query.Sort {
			order := strings.Compare(a.Key, b.Key)
			if level.Name == "size" {
				order = cmp.Compare(a.Size, b.Size)
			}
			if level.Descending {
				order = -order
			}
			if order != 0 {
				return order
			}
		}
		return 0
	})
	total := len(rows)
	from := min(query.Offset(), total)
	to := min(from+query.PerPage, total)

	return halogen.SourcePage[note]{Rows: rows[from:to], Total: &total}, nil
}

func (s *notes) Find(_ context.Context, key string, _ *reader) (*note, error) {
	row, ok := s.rows[key]
	if !ok || key == "secret" {
		return nil, nil
	}

	return &row, nil
}

func (s *notes) Version(record *note) string {
	return strconv.Itoa(s.versions[record.Key])
}

func (s *notes) Update(_ context.Context, key, version string, data *form.FormData[note], _ *reader) (halogen.Stored[note], error) {
	row := s.rows[key]
	if version != "" && version != s.Version(&row) {
		return halogen.Stored[note]{Record: &row, Stale: true}, nil
	}
	if text, ok := data.Get(&data.Record().Text); ok {
		row.Text = text
	}
	s.rows[key] = row
	s.versions[key]++

	return halogen.Stored[note]{Record: &row}, nil
}

func (s *notes) Delete(_ context.Context, key string, _ *reader) error {
	delete(s.rows, key)

	return nil
}

func TestAStoreThatKeepsTheContractConforms(t *testing.T) {
	data := form.NewFormData(&note{})
	data.Set(&data.Record().Text, "rewritten")
	fixtures := halogentest.NewStoreFixtures(&reader{ID: 1}, func(n *note) *string { return &n.Key }, "alpha.txt", "beta.md", "gamma.txt", "delta.md").
		Search(".md", "beta.md", "delta.md").
		Sort(func(n *note) *int64 { return &n.Size }).
		Outside("secret").
		Update("beta.md", data)

	store := newNotes()
	halogentest.AssertStoreConforms(t, context.Background(), store, fixtures)
	if _, ok := store.rows["beta.md"]; ok {
		t.Error("the conformance deleted another record than the one it updated")
	}
}
