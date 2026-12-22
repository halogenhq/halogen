package admin

import (
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region actions/built-in-actions/customize

// DiscardOrder is Delete in the shop's own words.
func DiscardOrder() action.Item {
	return action.NewDeleteAction().
		Label("Discard").
		Icon(schema.IconPackageX).
		ModalHeading("Discard this order?").
		ModalDescription("Its invoice stays with your accountant.").
		ModalSubmitActionLabel("Yes, discard it")
}

//#endregion actions/built-in-actions/customize

//#region actions/built-in-actions/visibility

// DeleteDraft is Delete on the products that were never on sale.
func DeleteDraft() action.Item {
	return action.NewDeleteAction().
		VisibleFunc(func(p *models.Product) bool { return p.Status == models.ProductStatusDraft })
}

//#endregion actions/built-in-actions/visibility
