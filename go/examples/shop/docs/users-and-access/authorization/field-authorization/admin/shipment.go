package admin

//#region users-and-access/authorization/field-authorization-3
import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// ShipmentForm shows the whole section to the admins alone.
func ShipmentForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSection("Shipment").VisibleFor(setsStatus).Schema(
			form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...),
			form.NewDateTimePicker(&o.ShippedAt),
		),
	)
}

//#endregion users-and-access/authorization/field-authorization-3
