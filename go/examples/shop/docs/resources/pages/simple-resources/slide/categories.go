// Package admin holds the slide-over of the page "Resource pages"
// (docs/resources/listing-records.md).
package admin

//#region resources/pages/simple-resources-2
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

//#endregion resources/pages/simple-resources-2
