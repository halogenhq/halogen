// Package admin holds the fused group of the page "Layout"
// (docs/forms/layout.md).
package admin

import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

//#region forms/layout/fused-group-1

// LocationForm writes the region and the country in one control.
func LocationForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewFusedGroup("Region and country").Columns(3).Schema(
			form.NewTextInput(&c.Region),
			form.NewTextInput(&c.Country).Required().ColumnSpan(2),
		),
	)
}

//#endregion forms/layout/fused-group-1
