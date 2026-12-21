package samples

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	tutorial "shop/docs/getting-started/tutorial-orders/admin"
	"shop/docs/getting-started/tutorial/admin"
	initial "shop/docs/getting-started/tutorial/set-up/admin"
)

func TestOrderPage(t *testing.T) {
	panel := initial.Panel().Resources(admin.Products(), admin.Categories(), admin.Customers(), tutorial.Orders(), admin.OrderItems())
	halogentest.AssertPanelBoots(t, panel)
}
