package samples

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	tutorial "shop/docs/tutorial/actions/admin"
	"shop/docs/tutorial/admin"
	initial "shop/docs/tutorial/set-up/admin"
)

func TestShipping(t *testing.T) {
	panel := initial.Panel().Resources(admin.Products(), admin.Categories(), admin.Customers(), tutorial.Orders())
	halogentest.AssertPanelBoots(t, panel)
}
