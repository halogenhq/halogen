package parity

import (
	"encoding/json/v2"
	"maps"
	"testing"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

func init() {
	maps.Copy(declarations, halogentest.Declarations{
		"tables/editable-columns":           editableColumns,
		"tables/select-column-relationship": relatedSelectColumn,
	})
}

func editableColumns(t testing.TB) []any {
	return []any{
		listCase(t, "a switch, a checkbox, a select with a disabled option, a searchable select, and number inputs with affixes",
			func(p *post) *table.Table {
				return table.New(
					table.NewTextColumn(&p.Title),
					table.NewToggleColumn(&p.Featured).OnIcon("star").OnColor(schema.ColorSuccess),
					table.NewCheckboxColumn(&p.Published).WithoutOptimistic(),
					table.NewSelectColumn(&p.Status).
						Options(form.Option("draft", "Draft"), form.Option("published", "Published"), form.Option("archived", "Archived")).
						DisabledOptionsFunc(func(value string) bool { return value == "archived" }).
						Placeholder("No status"),
					table.NewSelectColumn(&p.AuthorID).
						Label("Author").
						Options(form.Option("3", "Ada"), form.Option("4", "Linus")).
						SearchableOptions(),
					table.NewTextInputColumn(&p.ReadingTime).Suffix("min").Placeholder("0"),
					table.NewTextInputColumn(&p.Fee).
						Step(0.01).
						Prefix("$").
						SuffixIcon("tag").
						SuffixIconColor(schema.ColorGray),
				)
			},
			posts,
			role("switch", "Featured"), role("checkbox", "Published"), role("combobox", "Status"),
			role("button", "Author"), role("spinbutton", "Reading time"), role("spinbutton", "Fee"),
		),
	}
}

func relatedSelectColumn(t testing.TB) []any {
	var rows []schema.ResourceRecord
	if err := json.Unmarshal(posts, &rows); err != nil {
		t.Fatal(err)
	}
	for i, label := range []string{"Ada Lovelace", "Linus Torvalds"} {
		cells, err := json.Marshal(map[string]schema.CellState{"author_id": {Label: &label}})
		if err != nil {
			t.Fatal(err)
		}
		rows[i][schema.CellStates] = cells
	}
	records, err := json.Marshal(rows)
	if err != nil {
		t.Fatal(err)
	}
	return []any{listCase(t, "a related record's select, which shows the title that each row carries and searches the records on the server", func(p *post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title), table.NewSelectColumn(&p.AuthorID).Relationship(&p.Author, "name").Label("Author").SearchableOptions())
	}, records, role("button", "Author"), map[string]any{"text": "Ada Lovelace"}, map[string]any{"text": "Linus Torvalds"})}
}
