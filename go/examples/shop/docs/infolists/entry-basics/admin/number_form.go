package admin

//#region infolists/entry-basics/21
import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// NumberForm edits an order's number, and on Edit shows how long ago it was
// taken, with the exact time on hover.
func NumberForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number).Prefix("#").Required(),
		entries.NewTextEntry(&o.CreatedAt).
			Label("Created").
			Since().
			DateTimeTooltip().
			HiddenOn(schema.OperationCreate),
	)
}

//#endregion infolists/entry-basics/21
