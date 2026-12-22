package admin

//#region actions/index/trigger-styles
import "halogenhq.dev/halogen/action"

// HeaderActions shows each action of the order's View page in its own style.
func HeaderActions() []action.Item {
	return []action.Item{
		action.NewRecordAction(MarkAsShipped{}).Label("Ship").Button(),
		action.NewRecordAction(ResendConfirmation{}).Label("Resend").Link(),
		action.NewRecordAction(DownloadPackingSlip{}).
			IconButton().
			Tooltip("Download the packing slip as CSV"),
		OpenCustomer().Badge(),
	}
}

//#endregion actions/index/trigger-styles
