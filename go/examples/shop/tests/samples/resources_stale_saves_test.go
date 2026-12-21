package samples

import (
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	stalesaves "shop/docs/resources/lifecycle-hooks/stale-saves/admin"
	"shop/policies"
)

func TestTheOrdersBoot(t *testing.T) {
	halogentest.AssertPanelBoots(t, halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Resources(stalesaves.Orders()))
}
