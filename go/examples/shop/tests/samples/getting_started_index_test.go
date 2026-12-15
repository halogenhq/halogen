package samples

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/docs/getting-started/index/admin"
)

func TestTheIntroductionsCustomersBoot(t *testing.T) {
	halogentest.AssertResourceBoots(t, admin.Customers())
}
