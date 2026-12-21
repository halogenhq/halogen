package tests

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	shop "shop/admin"

	colors "shop/docs/panels/branding/colors/admin"
	primary "shop/docs/panels/branding/colors/primary"
	registered "shop/docs/panels/branding/colors/register"
	icons "shop/docs/panels/branding/icons/admin"
	mark "shop/docs/panels/branding/icons/mark"
)

func TestEachPagesPanelBoots(t *testing.T) {
	halogentest.AssertPanelBoots(t, colors.Panel())
	halogentest.AssertPanelBoots(t, primary.Panel())
	halogentest.AssertPanelBoots(t, shop.ForProducts(registered.Panel()).Resources(registered.Products(), shop.Categories(), shop.Tags()))
	halogentest.AssertPanelBoots(t, icons.Panel())
	halogentest.AssertPanelBoots(t, mark.Panel())
}
