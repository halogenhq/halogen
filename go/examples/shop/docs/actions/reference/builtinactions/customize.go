package admin

import (
	"halogenhq.dev/halogen/action"

	"shop/models"
)

//#region actions/built-in-actions/customize

// DeleteOrder is Delete with the shop's own words on its button.
func DeleteOrder() action.Item {
	return action.NewDeleteAction().ModalSubmitActionLabel("Yes, delete it")
}

//#endregion actions/built-in-actions/customize

//#region actions/built-in-actions/visibility

// DeleteDraft is Delete on the products that were never on sale.
func DeleteDraft() action.Item {
	return action.NewDeleteAction().
		VisibleFunc(func(p *models.Product) bool { return p.Status == models.ProductStatusDraft })
}

//#endregion actions/built-in-actions/visibility
