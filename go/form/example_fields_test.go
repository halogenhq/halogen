package form_test

import (
	"fmt"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
)

// A number column takes a number, and a text column a text.
func ExampleNewTextInput() {
	panel := Panel(func(p *Post) *form.Form {
		return form.New(
			form.NewTextInput(&p.Title).Required().MaxLength(255).Placeholder("A headline"),
			form.NewTextInput(&p.Views).MinValue(0).Suffix("views"),
		)
	})

	fmt.Println(panel.Check())
	// Output: <nil>
}

// Rows sets the height that it opens at.
func ExampleNewTextarea() {
	panel := Panel(func(p *Post) *form.Form {
		return form.New(
			form.NewTextarea(&p.Summary).Rows(3).MaxLength(300),
		)
	})

	fmt.Println(panel.Check())
	// Output: <nil>
}

// Searchable lets the user type to find an option.
func ExampleNewSelect() {
	panel := Panel(func(p *Post) *form.Form {
		return form.New(
			form.NewSelect(&p.Status).Options(form.Option("draft", "Draft"), form.Option("published", "Published")).Searchable().Required(),
		)
	})

	fmt.Println(panel.Check())
	// Output: <nil>
}

// The buttons show every choice at once.
func ExampleNewToggleButtons() {
	panel := Panel(func(p *Post) *form.Form {
		return form.New(
			form.NewToggleButtons(&p.Status).EnumOptions(StatusDraft, StatusPublished).Grouped().Required(),
		)
	})

	fmt.Println(panel.Check())
	// Output: <nil>
}

// A field may show while another one is on.
func ExampleNewToggle() {
	panel := Panel(func(p *Post) *form.Form {
		return form.New(
			form.NewToggle(&p.Featured),
			form.NewFileUpload(&p.Cover).Image().VisibleWhen(form.Field(&p.Featured).IsTrue()),
		)
	})

	fmt.Println(panel.Check())
	// Output: <nil>
}

// The picker reads and writes the moment in the user's time zone.
func ExampleNewDateTimePicker() {
	panel := Panel(func(p *Post) *form.Form {
		return form.New(
			form.NewDateTimePicker(&p.PublishedAt).WithoutSeconds(),
		)
	})

	fmt.Println(panel.Check())
	// Output: <nil>
}

// The column keeps the path of the file, which is stored in the directory.
func ExampleNewFileUpload() {
	panel := Panel(func(p *Post) *form.Form {
		return form.New(
			form.NewFileUpload(&p.Cover).Image().Directory("covers"),
		)
	})

	fmt.Println(panel.Check())
	// Output: <nil>
}

// A section names a part of the form, and its columns follow its width.
func ExampleNewSection() {
	panel := Panel(func(p *Post) *form.Form {
		return form.New(
			form.NewSection("Publishing").Description("When readers see the post").Columns(2).Schema(
				form.NewSelect(&p.Status).EnumOptions(StatusDraft, StatusPublished).Required(),
				form.NewDateTimePicker(&p.PublishedAt),
			),
		)
	})

	fmt.Println(panel.Check())
	// Output: <nil>
}

// The second section keeps its own width beside the first.
func ExampleNewFlex() {
	panel := Panel(func(p *Post) *form.Form {
		return form.New(
			form.NewFlex().From(schema.ContainerSize4XL).Schema(
				form.NewSection("Post").Schema(form.NewTextInput(&p.Title).Required()),
				form.NewSection("Options").WithoutGrow().Schema(form.NewToggle(&p.Featured)),
			),
		)
	})

	fmt.Println(panel.Check())
	// Output: <nil>
}
