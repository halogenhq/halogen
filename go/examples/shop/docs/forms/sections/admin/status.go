package admin

import (
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"

	"shop/models"
)

//#region forms/sections/14

// StatusForm saves an order's status alone, with a button of its section.
func StatusForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSection("Status").
			FooterActions(action.NewSaveSectionAction()).
			Schema(form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...)),
	)
}

//#endregion forms/sections/14

//#region forms/sections/header-actions

// NumberForm copies the order's number from the section's heading.
func NumberForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSection("Order").
			HeaderActions(action.NewCopyClientAction("Copy number", &o.Number)).
			Schema(form.NewTextInput(&o.Number).Prefix("#").Required()),
	)
}

//#endregion forms/sections/header-actions
