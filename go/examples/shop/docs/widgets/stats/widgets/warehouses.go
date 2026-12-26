package widgets

//#region widgets/stats/2
import "halogenhq.dev/halogen/widgets"

// Warehouses is the shop's warehouses and its carrier.
func Warehouses() *widgets.StatsOverview {
	return widgets.NewStatsOverview(widgets.NewStat("Warehouses", 2), widgets.NewStat("Carrier", "Parcelway"))
}

//#endregion widgets/stats/2
