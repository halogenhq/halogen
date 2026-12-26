package parity

import (
	"context"
	"maps"
	"testing"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest/conformance"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

func init() {
	maps.Copy(declarations, conformance.Declarations{
		"v1/editable-columns.json":           editableColumns,
		"v1/select-column-relationship.json": relatedSelectColumn,
	})
}

func editableColumns(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Title),
				table.NewToggleColumn(&p.Featured).OnIcon("star").OnColor(schema.ColorSuccess),
				table.NewCheckboxColumn(&p.Published).WithoutOptimistic(),
				table.NewSelectColumn(&p.Status).
					Options(form.Option("draft", "Draft"), form.Option("published", "Published"), form.Option("archived", "Archived")).
					DisabledOptionsFunc(func(_ context.Context, value string) bool { return value == "archived" }).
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
		}))},
	}
}

func relatedSelectColumn(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title), table.NewSelectColumn(&p.AuthorID).Relationship(&p.Author, &p.Author.Name).Label("Author").SearchableOptions().
				ColorFunc(func(*post) schema.Color { return "" }))
		}))},
	}
}
