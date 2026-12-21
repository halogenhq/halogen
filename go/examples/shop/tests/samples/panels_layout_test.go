package samples

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/admin"
	layout "shop/docs/panels/branding/layout/admin"
)

func TestOrderPageLayout(t *testing.T) {
	halogentest.AssertPanelBoots(t, layout.Panel().DatabaseNotifications(admin.Notifications).Resources(layout.Orders(), admin.Customers()))
}
