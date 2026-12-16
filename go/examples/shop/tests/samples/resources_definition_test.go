package samples

import (
	"testing"

	shop "shop/admin"
	clients "shop/docs/resources/definition/clients"
)

func TestTheOrdersThatClientsReachBoot(t *testing.T) {
	serve(t, clients.Orders(), shop.Customers(), shop.OrderItems(), shop.Products(), shop.Categories(), shop.Tags())
}
