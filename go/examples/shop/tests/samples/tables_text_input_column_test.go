package samples

import (
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	"shop/admin"
	"shop/database/factories"
	inputs "shop/docs/tables/editable-cells/text-input-column/admin"
	"shop/models"
	"shop/policies"
)

func productsWith(column func(*models.Product) *table.TextInputColumn) *halogen.Resource[models.Product, models.User] {
	return inputs.Products().Table(func(p *models.Product) *table.Table {
		return table.New(table.NewTextColumn(&p.Name).Searchable(), column(p))
	})
}

func TestTheInputColumnsBoot(t *testing.T) {
	halogentest.AssertResourceBoots(t, productsWith(inputs.StockByTen))
	halogentest.AssertResourceBoots(t, admin.Customers().Table(func(c *models.Customer) *table.Table {
		return table.New(inputs.Email(c))
	}))
}

func TestAnInputColumnWritesWhatItsFormWrites(t *testing.T) {
	for name, c := range map[string]struct {
		resource halogen.PanelResource[models.User]
		want     string
	}{
		"an email input on a number": {
			productsWith(inputs.StockAsEmail),
			"the stock input column holds a number, which Email doesn't apply to",
		},
		"a form without the field": {
			inputs.Products().Form(func(p *models.Product) *form.Form { return form.New(form.NewTextInput(&p.Name)) }),
			"its table's stock column writes through the form's field of the same column, which the form must have and its edit page write: add the field, or show the column with a column that doesn't edit",
		},
	} {
		t.Run(name, func(t *testing.T) {
			err := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Resources(c.resource).Check()
			if err == nil || !strings.Contains(err.Error(), c.want) {
				t.Fatalf("the boot error %v doesn't say %s", err, c.want)
			}
		})
	}
}

func TestAnArchivedProductKeepsItsStock(t *testing.T) {
	client := serve(t, productsWith(func(p *models.Product) *table.TextInputColumn {
		return table.NewTextInputColumn(&p.Stock).DisabledFunc(func(product *models.Product) bool {
			return product.Status == models.ProductStatusArchived
		})
	}))
	owner := client.Create(factories.User)
	product := client.Create(factories.Product, func(p *models.Product) { p.Status = models.ProductStatusArchived })
	browser := client.ActingAs(&owner).Client.From("/admin/products")

	halogentest.UpdateColumn(browser, "/admin/products/"+product.Slug, "stock", 5, nil).AssertForbidden()
}
