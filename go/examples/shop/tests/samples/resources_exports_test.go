package samples

import (
	"encoding/json/v2"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/numeric"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/export"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	shop "shop/admin"
	"shop/database/factories"
	columns "shop/docs/resources/exports/columns"
	format "shop/docs/resources/exports/format"
	offer "shop/docs/resources/exports/offer"
	options "shop/docs/resources/exports/options"
	access "shop/docs/resources/exports/policies"
	relation "shop/docs/resources/exports/relation"
	selection "shop/docs/resources/exports/selection"
	workbook "shop/docs/resources/exports/workbook"
	"shop/models"
	"shop/policies"
)

func TestAProductsListDownloadsAsItsExportLaysItOut(t *testing.T) {
	for name, sample := range map[string]struct {
		resource halogen.PanelResource[models.User]
		headers  []string
	}{
		"the table's columns":    {offer.Products(), []string{"Name", "Category", "Price (USD)", "Stock"}},
		"columns of the file's":  {columns.Products(), []string{"Name", "SKU", "Category", "Price", "Status", "Tags", "Description"}},
		"a selection":            {selection.Products(), []string{"Name"}},
		"a workbook's CSV file":  {workbook.Products(), []string{"Name"}},
		"beside a custom format": {format.Products(), []string{"Name"}},
	} {
		t.Run(name, func(t *testing.T) {
			client := serve(t, sample.resource, shop.Categories(), shop.Tags())
			admin := client.Create(factories.User)
			rows := halogentest.ExportRows(t, client.ActingAs(&admin).Client, "/admin/products", halogentest.ExportChoice{Format: "csv"})
			if len(rows) < 2 || !slices.Equal(rows[0], sample.headers) {
				t.Errorf("the file starts %q, want the header %q", rows[:min(len(rows), 2)], sample.headers)
			}
		})
	}
}

func TestAPriceListTakesTheCustomersDiscountOff(t *testing.T) {
	client := serve(t, options.Products(), shop.Categories(), shop.Tags())
	admin := client.Create(factories.User)
	lamp := client.Create(factories.Product, func(p *models.Product) { p.Name, p.Price = "Trail lamp", numeric.MustParse("80.00") })
	list := func(discount int) halogentest.ExportChoice {
		return halogentest.ExportChoice{
			Columns: []string{"price"},
			Keys:    []string{lamp.Slug},
			Options: options.PriceListOptions{Discount: discount},
		}
	}

	rows := halogentest.ExportRows(t, client.ActingAs(&admin).Client, "/admin/products", list(25))
	if len(rows) != 2 || rows[1][0] != "60.00" {
		t.Errorf("the price list holds %q, want the lamp at 60.00", rows)
	}
	halogentest.Export(client.ActingAs(&admin).Client, "/admin/products", list(90)).AssertInvalid("options.discount")
}

func TestTheWarehouseReadsALineForEachProduct(t *testing.T) {
	client := serve(t, format.Products(), shop.Categories(), shop.Tags())
	admin := client.Create(factories.User)
	file := halogentest.Export(client.ActingAs(&admin).Client, "/admin/products", halogentest.ExportChoice{Format: "json-lines"}).AssertOK()
	first, _, _ := strings.Cut(file.Body, "\n")
	var line map[string]string
	if err := json.Unmarshal([]byte(first), &line); err != nil || line["Name"] == "" {
		t.Errorf("the file's first line is %q: %v", first, err)
	}
}

func TestAListAboveTheRowCapIsNarrowedWithoutNotifications(t *testing.T) {
	capped := offer.Products().Export(func(*models.Product) *export.Exporter { return export.New().MaxRows(1) })
	client := client(t, shop.ContentLocales(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).Resources(capped, shop.Categories(), shop.Tags()))
	admin := client.Create(factories.User)

	halogentest.Export(client.ActingAs(&admin).Client.From("/admin/products"), "/admin/products", halogentest.ExportChoice{}).
		AssertRedirect("/admin/products").
		AssertFlash("toasts.0.title", "Too many rows to export").
		AssertFlash("toasts.0.status", "danger")
}

func TestOnlyAnAdminExportsTheCustomers(t *testing.T) {
	client := serve(t, shop.Orders(), shop.OrderItems(), shop.Products(), shop.Categories(), shop.Tags(), customers(relation.OrdersManager()))
	staff, admin := client.Create(factories.User.State(factories.Staff)), client.Create(factories.User)
	if err := access.ExportCustomers()(client.Context(), &staff); err == nil {
		t.Error("the staff exports the customers")
	}
	if err := access.ExportCustomers()(client.Context(), &admin); err != nil {
		t.Errorf("the admin exports no customer: %v", err)
	}
}
