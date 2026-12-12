package admin

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/docs/tutorial/admin"
	initial "shop/docs/tutorial/set-up/admin"
)

func TestShipping(t *testing.T) {
	panel := initial.Panel().Resources(admin.Products(), admin.Categories(), admin.Customers(), Orders())
	halogentest.AssertPanelBoots(t, panel)
}
