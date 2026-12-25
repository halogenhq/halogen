package table_test

import (
	"fmt"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// A column's setters say how its value shows and what the list does with it.
func ExampleNewTextColumn() {
	panel := Panel(func(p *Post) *table.Table {
		return table.New(
			table.NewTextColumn(&p.Title).Searchable().Sortable().Limit(60),
			table.NewTextColumn(&p.Status).Badge(),
			table.NewTextColumn(&p.PublishedAt).Date().Placeholder("Not published"),
		)
	})

	fmt.Println(panel.Check())
	// Output: <nil>
}

// The column shows the name of each post's author.
func ExampleNewRelationshipTextColumn() {
	panel := Panel(func(p *Post) *table.Table {
		return table.New(
			table.NewTextColumn(&p.Title),
			table.NewRelationshipTextColumn(&p.Author, "name").Label("Author").Searchable().Sortable(),
		)
	})

	fmt.Println(panel.Check())
	// Output: <nil>
}

// The database counts the comments of the page's posts.
func ExampleNewCountTextColumn() {
	panel := Panel(func(p *Post) *table.Table {
		return table.New(
			table.NewTextColumn(&p.Title),
			table.NewCountTextColumn(&p.Comments).Label("Comments").Sortable(),
		)
	})

	fmt.Println(panel.Check())
	// Output: <nil>
}

// Boolean shows a check mark or a cross.
func ExampleNewIconColumn() {
	panel := Panel(func(p *Post) *table.Table {
		return table.New(
			table.NewTextColumn(&p.Title),
			table.NewIconColumn(&p.Featured).Boolean().Alignment(schema.AlignmentCenter),
		)
	})

	fmt.Println(panel.Check())
	// Output: <nil>
}

// The column holds the path that a form's NewFileUpload stores.
func ExampleNewImageColumn() {
	panel := Panel(func(p *Post) *table.Table {
		return table.New(
			table.NewImageColumn(&p.Cover).Square().Decorative(),
			table.NewTextColumn(&p.Title),
		)
	})

	fmt.Println(panel.Check())
	// Output: <nil>
}

// Multiple keeps the posts of any status that the user picks.
func ExampleNewSelectFilter() {
	panel := Panel(func(p *Post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title)).Filters(
			table.NewSelectFilter(&p.Status).Options(form.Option("draft", "Draft"), form.Option("published", "Published")).Multiple(),
		)
	})

	fmt.Println(panel.Check())
	// Output: <nil>
}

// The first tab is the one that the list opens at.
func ExampleNewTab() {
	panel := Panel(func(p *Post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title)).Tabs(
			table.NewTab("all"),
			table.NewTab("drafts").Icon(schema.IconPencil).Filter(&p.Status, "draft").BadgeCount(),
		)
	})

	fmt.Println(panel.Check())
	// Output: <nil>
}
