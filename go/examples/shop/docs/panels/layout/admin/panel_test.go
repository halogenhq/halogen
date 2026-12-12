package admin

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/admin"
)

func TestOrderPageLayout(t *testing.T) {
	halogentest.AssertPanelBoots(t, Panel().DatabaseNotifications(admin.Notifications).Resources(Orders(), admin.Customers()))
}
