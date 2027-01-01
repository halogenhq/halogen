package samples

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/docs/test-and-deploy/security/admin"
	collector "shop/docs/test-and-deploy/security/collector"
	disk "shop/docs/test-and-deploy/security/disk"
	network "shop/docs/test-and-deploy/security/network/admin"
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

func TestThePanelOpensFromTheShopsNetworkAlone(t *testing.T) {
	c := client(t, network.Panel())
	admin := c.Create(factories.User)
	for ip, status := range map[string]int{"203.0.113.10": 200, "198.51.100.7": 403} {
		c.Client.NewBrowser().WithIP(ip).Get("/admin/login").AssertStatus(status)
		c.ActingAs(&admin).WithIP(ip).Get("/admin").AssertStatus(status)
	}
}
