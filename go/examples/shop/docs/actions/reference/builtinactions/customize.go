package admin

import "halogenhq.dev/halogen/action"

//#region actions/built-in-actions/customize

// DeleteOrder is Delete with the shop's own words on its button.
func DeleteOrder() action.Item {
	return action.NewDeleteAction().ModalSubmitActionLabel("Yes, delete it")
}

//#endregion actions/built-in-actions/customize
