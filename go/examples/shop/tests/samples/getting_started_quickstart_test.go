package samples

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/docs/getting-started/quickstart/admin"
)

func TestTheQuickstartsProductsBoot(t *testing.T) {
	halogentest.AssertResourceBoots(t, admin.Products())
}
