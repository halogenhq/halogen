package admin

import (
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"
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
