package admin

import (
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"

	initial "shop/docs/getting-started/tutorial/set-up/admin"
)

func TestContacts(t *testing.T) {
	panel := initial.Panel()
	//#region getting-started/tutorial-orders/customers-4
	panel.NavigationGroups(navigation.NewGroup("Sales").Icon(schema.IconShoppingCart)).
		FormDefaults(halogen.NewFormDefaults().WithoutSeconds())
	panel.Resources(Contacts())
	//#endregion getting-started/tutorial-orders/customers-4
	halogentest.AssertPanelBoots(t, panel)
}

func TestOrderList(t *testing.T) {
	panel := initial.Panel().Resources(Products(), Categories())
	//#region getting-started/tutorial-orders/9
	panel.Resources(OrderList(), Customers())
	//#endregion getting-started/tutorial-orders/9
	halogentest.AssertPanelBoots(t, panel)
}
