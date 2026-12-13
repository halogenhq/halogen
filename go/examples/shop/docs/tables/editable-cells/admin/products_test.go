package admin

import (
	"testing"

	"halogenhq.dev/halogen/table"

	"shop/admin"
	"shop/models"
)

func TestCellOptionsBindToTheirForms(t *testing.T) {
	if err := admin.Products().Form(ProductForm).Table(func(p *models.Product) *table.Table { return table.New(SavedStatus(p)) }).Boot(); err != nil {
		t.Fatal(err)
	}
	if err := admin.Orders().Table(func(o *models.Order) *table.Table { return table.New(OrderStatus(o)) }).Boot(); err != nil {
		t.Fatal(err)
	}
}
