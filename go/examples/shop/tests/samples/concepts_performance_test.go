package samples

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/admin"
	performance "shop/docs/concepts/performance/admin"
)

func TestTheCappedCustomersListBoots(t *testing.T) {
	halogentest.AssertResourceBoots(t, admin.Customers().Table(performance.CustomerTable))
}
