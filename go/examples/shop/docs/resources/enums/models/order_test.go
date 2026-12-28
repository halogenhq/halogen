package models

import (
	"testing"

	shop "shop/models"
)

func TestTheSampleLooksAsTheShopDoes(t *testing.T) {
	if len(OrderStatuses) != len(shop.OrderStatuses) {
		t.Fatalf("the sample has %d statuses, and the shop %d", len(OrderStatuses), len(shop.OrderStatuses))
	}
	for i, status := range OrderStatuses {
		want := shop.OrderStatuses[i]
		if string(status) != string(want) || status.Label() != want.Label() || status.Color() != want.Color() || status.Icon() != want.Icon() {
			t.Errorf("%s doesn't look as the shop's %s", status, want)
		}
	}
}
