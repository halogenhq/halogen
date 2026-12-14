package samples

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	useraccess "shop/docs/users-and-access/index/admin"
)

func TestThePanelBoots(t *testing.T) {
	halogentest.AssertPanelBoots(t, useraccess.Panel())
}
