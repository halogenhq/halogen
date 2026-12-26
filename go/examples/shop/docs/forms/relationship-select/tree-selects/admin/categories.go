// Package admin holds the tree select of the page "Relationship Select"
// (docs/forms/relationship-select.md).
package admin

import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

//#region forms/relationship-select/tree-selects-3

// ExpandedCategories opens every branch of the category tree.
func ExpandedCategories(p *models.Product) *form.Form {
	return form.New(
		form.NewTreeSelect(&p.CategoryID, &p.Category, &p.Category.Name, &p.Category.ParentID).
			Label("Category").
			Required().
			Expanded(),
	)
}

//#endregion forms/relationship-select/tree-selects-3
