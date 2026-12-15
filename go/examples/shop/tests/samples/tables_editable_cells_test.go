package samples

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"

	"shop/admin"
	editable "shop/docs/tables/editable-cells/admin"
	"shop/models"
)

func TestCellOptionsBindToTheirForms(t *testing.T) {
	halogentest.AssertResourceBoots(t, admin.Products().Form(editable.ProductForm).Table(func(p *models.Product) *table.Table { return table.New(editable.SavedStatus(p)) }))
	halogentest.AssertResourceBoots(t, admin.Orders().Table(func(o *models.Order) *table.Table { return table.New(editable.OrderStatus(o)) }))
}
