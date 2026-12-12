package tests

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	colors "shop/docs/panels/colors/admin"
	primary "shop/docs/panels/colors/primary"
	registered "shop/docs/panels/colors/register"
	icons "shop/docs/panels/icons/admin"
	mark "shop/docs/panels/icons/mark"
)

func TestEachPagesPanelBoots(t *testing.T) {
	halogentest.AssertPanelBoots(t, colors.Panel())
	halogentest.AssertPanelBoots(t, primary.Panel())
	halogentest.AssertPanelBoots(t, registered.Panel())
	halogentest.AssertPanelBoots(t, icons.Panel())
	halogentest.AssertPanelBoots(t, mark.Panel())
}
