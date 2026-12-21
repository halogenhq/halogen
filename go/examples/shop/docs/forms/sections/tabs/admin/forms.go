package admin

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/sections/tabs-2

// VerticalTabsForm lists the tabs beside their fields.
func VerticalTabsForm(p *models.Product) *form.Form {
	return form.New(form.NewTabs().
		Vertical().
		Tab(form.NewTab("Details").Schema(form.NewTextInput(&p.Name))).
		Tab(form.NewTab("Pricing").Schema(form.NewTextInput(&p.Price))))
}

//#endregion forms/sections/tabs-2

//#region forms/sections/tabs-3

// PricingFirstForm opens on the second tab.
func PricingFirstForm(p *models.Product) *form.Form {
	return form.New(form.NewTabs().
		ActiveTab(2).
		Tab(form.NewTab("Details").Schema(form.NewTextInput(&p.Name))).
		Tab(form.NewTab("Pricing").Schema(form.NewTextInput(&p.Price))))
}

//#endregion forms/sections/tabs-3

//#region forms/sections/tabs-4

// UnboxedTabsForm draws no box around the tabs.
func UnboxedTabsForm(p *models.Product) *form.Form {
	return form.New(form.NewTabs().
		WithoutContainer().
		Tab(form.NewTab("Details").Schema(form.NewTextInput(&p.Name))).
		Tab(form.NewTab("Pricing").Schema(form.NewTextInput(&p.Price))))
}

//#endregion forms/sections/tabs-4

//#region forms/sections/tabs-5

// InlineLabelsForm puts each label beside its input, in both tabs.
func InlineLabelsForm(p *models.Product) *form.Form {
	return form.New(form.NewTabs().
		InlineLabel().
		Tab(form.NewTab("Details").Schema(form.NewTextInput(&p.Name))).
		Tab(form.NewTab("Pricing").Schema(form.NewTextInput(&p.Price))))
}

//#endregion forms/sections/tabs-5

//#region forms/sections/tabs-6

// PublicDetailsForm marks the tab whose fields the store page shows.
func PublicDetailsForm(p *models.Product) *form.Form {
	return form.New(form.NewTabs().
		Tab(form.NewTab("Details").
			Badge("Public").
			Schema(form.NewTextInput(&p.Name))))
}

//#endregion forms/sections/tabs-6

//#region forms/sections/tabs-7

// GreenBadgeForm marks the same tab in green.
func GreenBadgeForm(p *models.Product) *form.Form {
	return form.New(form.NewTabs().
		Tab(form.NewTab("Details").
			Badge("Public").
			BadgeColor(schema.ColorSuccess).
			Schema(form.NewTextInput(&p.Name))))
}

//#endregion forms/sections/tabs-7
