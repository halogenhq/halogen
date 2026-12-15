package form_test

import (
	"fmt"

	"halogenhq.dev/halogen/form"
)

// Options names each value that the column may hold.
func ExampleSelect_Options() {
	panel := Panel(func(p *Post) *form.Form {
		return form.New(
			form.NewTextInput(&p.Title).Required(),
			form.NewSelect(&p.Status).
				Options(form.Option("draft", "Draft"), form.Option("published", "Published")).
				Required(),
		)
	})

	fmt.Println(panel.Check())
	// Output: <nil>
}

// EnumOptions offers the constants of an enum type by their labels.
func ExampleSelect_EnumOptions() {
	panel := Panel(func(p *Post) *form.Form {
		return form.New(
			form.NewTextInput(&p.Title).Required(),
			form.NewSelect(&p.Status).EnumOptions(StatusDraft, StatusPublished).Required(),
		)
	})

	fmt.Println(panel.Check())
	// Output: <nil>
}
