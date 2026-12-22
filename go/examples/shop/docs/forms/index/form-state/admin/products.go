// Package admin shows how a product form fills a field.
package admin

import (
	"strings"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

func ProductCode(p *models.Product) *form.Form {
	return form.New(
		//#region forms/index/form-state-1
		form.NewTextInput(&p.SKU).Label("SKU").AfterStateHydrated(strings.ToUpper),
	//#endregion forms/index/form-state-1
	)
}
