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
	if got := lowStock(spanish, 3); got != "Quedan 3" {
		t.Errorf("the Spanish message is %q", got)
	}
	if got := lowStock(context.Background(), 3); got != "3 left" {
		t.Errorf("the English message is %q", got)
	}
	halogentest.AssertPanelBoots(t, shop.ContentLocales(Panel()).Resources(shop.Products().Table(productsTable), shop.Categories(), shop.Tags()))
}
