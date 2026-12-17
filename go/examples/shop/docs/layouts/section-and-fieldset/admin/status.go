package admin

//#region layouts/section-and-fieldset/14
import (
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// StatusForm saves an order's status alone, with a button of its section.
func StatusForm(o *models.Order) *form.Form {
	return form.New(form.NewSection("Status").
		Icon(schema.IconTruck).
		FooterActions(action.NewSaveSectionAction()).
		Schema(
			form.NewToggleButtons(&o.Status).EnumOptions(models.OrderStatuses...),
			form.NewDateTimePicker(&o.ShippedAt),
		))
}

//#endregion layouts/section-and-fieldset/14
