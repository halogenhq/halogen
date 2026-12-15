// Command fieldvalues hands the setters of one field a field's value where
// they take a pointer to it, which the compiler refuses:
// TestASetterOfOneFieldTakesItsPointer builds it.
package main

import (
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

type post struct {
	Title  string
	Slug   string
	Status string
}

func main() {
	var p post
	list := table.New(table.NewTextColumn(&p.Title))
	list.DefaultSort(p.Title, table.SortDirectionAsc)
	tab := table.NewTab("drafts")
	tab.Filter(p.Status, "draft")
	tab.Constraint(p.Status, table.IsNull())
	chip := table.NewIndicator("Drafts")
	chip.Removing(p.Status)
	action.NewCopyClientAction("Copy slug", p.Slug)
	action.NewSetClientAction("Generate from title", &p.Slug, p.Title, schema.DeriveTransformSlug)
}
