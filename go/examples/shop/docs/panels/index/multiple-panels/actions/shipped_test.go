package admin

import (
	"context"
	"testing"

	"shop/models"
)

func TestTheOfficeReadsWhoTheParcelIsFor(t *testing.T) {
	if message := shippedMessage(context.Background(), &models.Order{Number: "10263", ShippingCountry: "PT"}); message != "Order #10263 shipped." {
		t.Errorf("the message is %q", message)
	}
}
