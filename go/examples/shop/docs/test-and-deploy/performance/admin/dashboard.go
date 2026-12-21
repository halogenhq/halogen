package admin

//#region test-and-deploy/performance/2
import (
	"time"

	"halogenhq.dev/halogen"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	"shop/models"
)

// ShopDashboard loads its overview with the page and keeps the revenue for
// ten minutes.
func ShopDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("").
		Widgets(
			halogenwidgets.New(widgets.ShopOverview{}).Eager(),
			halogenwidgets.New(widgets.RevenuePerWeek{}).Cache(10*time.Minute, time.Hour),
			halogenwidgets.New(widgets.OrdersByStatus{}),
		)
}

//#endregion test-and-deploy/performance/2

var panels = halogen.For[models.User]()
