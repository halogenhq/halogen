package samples

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/admin"
	performance "shop/docs/test-and-deploy/performance/performance/admin"
)

func TestTheCappedCustomersListBoots(t *testing.T) {
	halogentest.AssertResourceBoots(t, admin.Customers().Table(performance.CustomerTable))
}
