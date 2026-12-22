package admin

//#region actions/index/labeled-from
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// NarrowOrders shows the truck alone where the label has no room.
func NarrowOrders() *halogen.Resource[models.Order, models.User] {
	return orders().RecordActions(
		action.NewRecordAction(MarkAsShipped{}).
			Button().
			LabeledFrom(schema.ContainerSizeMD),
	)
}

//#endregion actions/index/labeled-from
