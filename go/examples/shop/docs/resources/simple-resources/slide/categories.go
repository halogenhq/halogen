// Package admin holds the slide-over of the Go edition's page "Manage
// records in modals" (docs/go/resources/simple-resources.md).
package admin

//#region resources/simple-resources/2
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// SlideOver edits each category in a wide panel that slides over the list.
func SlideOver(categories *halogen.Resource[models.Category, models.User]) *halogen.Resource[models.Category, models.User] {
	return categories.RecordActions(
		action.NewEditAction().SlideOver().ModalWidth(schema.WidthLG),
		action.NewDeleteAction(),
	)
}

//#endregion resources/simple-resources/2
