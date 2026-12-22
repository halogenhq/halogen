// Package admin holds the samples of the page "Sections, Tabs & Wizards"
// (docs/forms/sections.md) about tabs.
package admin

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/sections/tabs-1

// TabbedForm splits a product's fields into two tabs.
func TabbedForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTabs().
			Tab(form.NewTab("Details").Icon(schema.IconInfo).Schema(
				form.NewTextInput(&p.Name).Required(),
				form.NewTextarea(&p.Keywords),
			)).
			Tab(form.NewTab("Pricing").Icon(schema.IconTag).Columns(2).Schema(
				form.NewTextInput(&p.Price).Prefix("$").Required(),
				form.NewTextInput(&p.Cost).Prefix("$"),
			)),
	)
}

//#endregion forms/sections/tabs-1

//#region forms/sections/tabs-2

// VerticalTabsForm lists the tabs beside their fields.
func VerticalTabsForm(p *models.Product) *form.Form {
	return form.New(form.NewTabs().
		Vertical().
		Tab(form.NewTab("Details").Schema(form.NewTextInput(&p.Name))).
		Tab(form.NewTab("Pricing").Schema(form.NewTextInput(&p.Price).Prefix("$"))))
}

//#endregion forms/sections/tabs-2

//#region forms/sections/tabs-3

// PricingFirstForm opens on the second tab.
func PricingFirstForm(p *models.Product) *form.Form {
	return form.New(form.NewTabs().
		ActiveTab(2).
		Tab(form.NewTab("Details").Schema(form.NewTextInput(&p.Name))).
		Tab(form.NewTab("Pricing").Schema(form.NewTextInput(&p.Price).Prefix("$"))))
}

//#endregion forms/sections/tabs-3

//#region forms/sections/tabs-4

// UnboxedTabsForm draws no box around the tabs.
func UnboxedTabsForm(p *models.Product) *form.Form {
	return form.New(form.NewTabs().
		WithoutContainer().
		Tab(form.NewTab("Details").Schema(form.NewTextInput(&p.Name))).
		Tab(form.NewTab("Pricing").Schema(form.NewTextInput(&p.Price).Prefix("$"))))
}

//#endregion forms/sections/tabs-4

//#region forms/sections/tabs-7

// PublicDetailsForm marks the tab whose fields the store page shows.
func PublicDetailsForm(p *models.Product) *form.Form {
	return form.New(form.NewTabs().
		Tab(form.NewTab("Details").
			Badge("Public").
			BadgeColor(schema.ColorSuccess).
			Schema(form.NewTextInput(&p.Name))))
}

//#endregion forms/sections/tabs-7

//#region forms/sections/tabs-persist

// RememberedTabForm opens on the tab that the user last opened.
func RememberedTabForm(p *models.Product) *form.Form {
	return form.New(form.NewTabs().
		PersistTab().
		Tab(form.NewTab("Details").Schema(form.NewTextInput(&p.Name))).
		Tab(form.NewTab("Pricing").Schema(form.NewTextInput(&p.Price).Prefix("$"))))
}

//#endregion forms/sections/tabs-persist
