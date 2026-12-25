package widgets

//#region widgets/charts/2
import "halogenhq.dev/halogen/widgets"

// OrdersPerDay is the orders of three days.
func OrdersPerDay() *widgets.Chart {
	return widgets.NewBarChart().
		Labels("Mon", "Tue", "Wed").
		Dataset(widgets.NewDataset("Orders", 12, 9, 15))
}

//#endregion widgets/charts/2
