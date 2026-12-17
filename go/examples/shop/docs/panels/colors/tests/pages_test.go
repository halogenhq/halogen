package tests

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	shop "shop/admin"

	colors "shop/docs/panels/colors/admin"
	primary "shop/docs/panels/colors/primary"
	registered "shop/docs/panels/colors/register"
	icons "shop/docs/panels/icons/admin"
	mark "shop/docs/panels/icons/mark"
)

func TestEachPagesPanelBoots(t *testing.T) {
	halogentest.AssertPanelBoots(t, colors.Panel())
	halogentest.AssertPanelBoots(t, primary.Panel())
	halogentest.AssertPanelBoots(t, shop.ContentLocales(registered.Panel()).Resources(registered.Products(), shop.Categories(), shop.Tags()))
	halogentest.AssertPanelBoots(t, icons.Panel())
	halogentest.AssertPanelBoots(t, mark.Panel())
}
