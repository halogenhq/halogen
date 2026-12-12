package widgets

//#region widgets/stats/14
import "halogenhq.dev/halogen/widgets"

// Pending leads to the pending orders.
func Pending() *widgets.Stat {
	return widgets.NewStat("Pending", 12).URL("/admin/orders?tab=pending")
}

//#endregion widgets/stats/14
