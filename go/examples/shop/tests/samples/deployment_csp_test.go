package samples

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/docs/deployment/csp/admin"
	reports "shop/docs/deployment/csp/reports"
	rollout "shop/docs/deployment/csp/rollout"
)

func TestEachPanelBoots(t *testing.T) {
	halogentest.AssertPanelBoots(t, admin.Panel())
	halogentest.AssertPanelBoots(t, reports.Panel())
	halogentest.AssertPanelBoots(t, rollout.Panel())
}
