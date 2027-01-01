package samples

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/docs/test-and-deploy/security/admin"
	collector "shop/docs/test-and-deploy/security/collector"
	disk "shop/docs/test-and-deploy/security/disk"
	reports "shop/docs/test-and-deploy/security/reports"
	rollout "shop/docs/test-and-deploy/security/rollout"
)

func TestEachPanelBoots(t *testing.T) {
	halogentest.AssertPanelBoots(t, admin.Panel())
	halogentest.AssertPanelBoots(t, reports.Panel())
	halogentest.AssertPanelBoots(t, rollout.Panel())
	halogentest.AssertPanelBoots(t, collector.Panel())
	halogentest.AssertPanelBoots(t, disk.Panel())
}
