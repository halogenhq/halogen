package admin

import (
	"context"
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/i18n"

	shop "shop/admin"
)

func TestTheLabelsReadInTheRequestsLanguage(t *testing.T) {
	spanish := i18n.WithLocale(context.Background(), "es")
	if got := lowStock(spanish, 1); got != "Queda 1 unidad" {
		t.Errorf("the Spanish message of one unit is %q", got)
	}
	if got := lowStock(spanish, 3); got != "Quedan 3 unidades" {
		t.Errorf("the Spanish message is %q", got)
	}
	if got := lowStock(context.Background(), 3); got != "3 units left" {
		t.Errorf("the English message is %q", got)
	}
	halogentest.AssertPanelBoots(t, shop.ForProducts(Panel()).Resources(shop.Products().Table(productsTable), shop.Categories(), shop.Tags()))
}
