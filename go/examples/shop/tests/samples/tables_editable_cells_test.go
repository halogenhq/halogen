package samples

import (
	"testing"

	"halogenhq.dev/halogen/table"

	"shop/admin"
	editable "shop/docs/tables/editable-cells/admin"
	"shop/models"
)

func TestCellOptionsBindToTheirForms(t *testing.T) {
	if err := admin.Products().Form(editable.ProductForm).Table(func(p *models.Product) *table.Table { return table.New(editable.SavedStatus(p)) }).Boot(); err != nil {
		t.Fatal(err)
	}
	if err := admin.Orders().Table(func(o *models.Order) *table.Table { return table.New(editable.OrderStatus(o)) }).Boot(); err != nil {
		t.Fatal(err)
	}
}
