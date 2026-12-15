package table_test

import (
	"fmt"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"
)

// The user picks a filter's value, and the query string keeps it.
func ExampleTable_Filters() {
	panel := Panel(func(p *Post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title)).Filters(
			table.NewSelectFilter(&p.Status).Options(form.Option("draft", "Draft"), form.Option("published", "Published")),
			table.NewTernaryFilter(&p.Featured),
		)
	})

	fmt.Println(panel.Check())
	// Output: <nil>
}

// A tab keeps the records that its constraints hold for, and counts them.
func ExampleTable_Tabs() {
	panel := Panel(func(p *Post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title)).Tabs(
			table.NewTab("all"),
			table.NewTab("drafts").Filter(&p.Status, "draft").BadgeCount(),
			table.NewTab("unscheduled").Constraint(&p.PublishedAt, table.IsNull()),
		)
	})

	fmt.Println(panel.Check())
	// Output: <nil>
}
