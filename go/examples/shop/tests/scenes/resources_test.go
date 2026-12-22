package scenes

import (
	"context"
	"path/filepath"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	dbschema "go.laravel.com/schema"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	shop "shop/admin"
	"shop/database/factories"
	exportcolumns "shop/docs/resources/exports/columns"
	importcustomers "shop/docs/resources/exports/imports/customers"
	importoptions "shop/docs/resources/exports/imports/options"
	exportproducts "shop/docs/resources/exports/offer"
	exportoptions "shop/docs/resources/exports/options"
	exportworkbook "shop/docs/resources/exports/workbook"
	lenses "shop/docs/resources/lenses/admin"
	shelf "shop/docs/resources/record-pages/shelf"
	stock "shop/docs/resources/record-pages/stock"
	photos "shop/docs/resources/record-stores/admin"
	managers "shop/docs/resources/relation-managers/admin"
	counting "shop/docs/resources/relation-managers/badge"
	nested "shop/docs/resources/relation-managers/nested-resources/admin"
	purchases "shop/docs/resources/relation-managers/purchases"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

// A relatedPage is a page that shows more than a resource's own four: the
// panel's resources, the page's URL and the prop that the scene draws.
type relatedPage struct {
	resources func() []resource
	url       string
	prop      string
}

const (
	manager      = "relationManager:"
	productPages = "/admin/products/"
)

var relatedScenes = map[string]relatedPage{
	"resources/relation-managers/3": {
		beside(func() resource { return managers.Customers() }), "/admin/customers/2/edit?relation=orders", manager + "orders.resource.table",
	},
	"resources/relation-managers/5": {
		beside(func() resource { return managers.Suppliers(managers.ProductsManager()) }), "/admin/suppliers/1/edit?relation=products", manager + "products.resource.table",
	},
	"resources/managing-relationships/join-row": {
		beside(func() resource { return managers.Suppliers(managers.DeliveriesManager()) }), "/admin/suppliers/1/edit?relation=products", manager + "products.resource.table",
	},
	"resources/relation-managers/customer-items": {
		beside(buyers(purchases.ItemsManager())), "/admin/customers/2/edit?relation=items", manager + "items.resource.table",
	},
	"resources/managing-relationships/slide-over": {
		beside(buyers(counting.SlidingOrdersManager())), "/admin/customers/2/edit?relation=orders", manager + "orders.resource",
	},
	"resources/relation-managers/nested-resources-1": {
		func() []resource {
			orders, items := nested.OrdersWithItems()

			return []resource{orders, items, neighbours()[1]}
		}, "/admin/orders/10263/order-items", "resource",
	},
	"resources/record-pages/1": {
		func() []resource { return []resource{stock.Products()} }, "stock", "page.form",
	},
	"resources/record-pages/2": {
		func() []resource {
			return []resource{products().
				Form(func(p *models.Product) *form.Form { return form.New(form.NewTextInput(&p.Name).Required()) }).
				Table(func(p *models.Product) *table.Table { return table.New(table.NewTextColumn(&p.Name)) }).
				RecordSubNavigation(panels.NewSubNavigation[models.Product]().Edit().Page(shelf.ShelfPage())), shop.Categories()}
		}, "shelf", "page.form",
	},
	"resources/exports/1": {
		func() []resource { return []resource{exportproducts.Products(), shop.Categories()} }, "/admin/products", "resource",
	},
	"resources/exports/3": {
		func() []resource { return []resource{exportworkbook.Products()} }, "/admin/products", "resource",
	},
	"resources/exports/9": {
		func() []resource { return []resource{exportoptions.Products()} }, "/admin/products", "resource",
	},
	"resources/exporting/selection": {
		func() []resource { return []resource{exportcolumns.UncheckedProducts()} }, "/admin/products", "resource",
	},
	"resources/exports/imports-1": {
		func() []resource { return []resource{importcustomers.Customers()} }, "/admin/customers", "resource",
	},
	"resources/exports/imports-4": {
		func() []resource { return []resource{importoptions.Customers()} }, "/admin/customers", "resource",
	},
	"resources/lenses/1": {
		func() []resource { return []resource{lenses.Products(), shop.Categories()} }, "/admin/products/lenses/low-stock", "resource",
	},
	"resources/record-stores/2": {
		func() []resource { return []resource{photos.Photos()} }, "/admin/photos", "resource.table",
	},
}

// neighbours are the resources that the managers list, whose scopes and
// policies they read.
func neighbours() []resource {
	return []resource{
		order(func(o *models.Order) *form.Form { return form.New(form.NewTextInput(&o.Number).Required()) })(),
		product(func(p *models.Product) *form.Form { return form.New(form.NewTextInput(&p.Name).Required()) })(),
		panels.NewResource[models.OrderItem]().
			Policy(Policy[models.OrderItem]{
				ViewAny: policies.ViewAnyOrderItems,
				Create:  policies.CreateOrderItem,
				Update:  policies.UpdateOrderItem,
				Delete:  policies.DeleteOrderItem,
			}).
			Form(func(i *models.OrderItem) *form.Form { return form.New(form.NewTextInput(&i.Quantity).Required()) }).
			Table(func(i *models.OrderItem) *table.Table { return table.New(table.NewTextColumn(&i.Quantity)) }),
	}
}

// beside registers owner with its neighbours.
func beside(owner func() resource) func() []resource {
	return func() []resource { return append(neighbours(), owner()) }
}

// buyers is the customers with manager under each.
func buyers(manager halogen.RelationManagerItem) func() resource {
	return func() resource {
		return customers().
			Form(func(c *models.Customer) *form.Form { return form.New(form.NewTextInput(&c.Name).Required()) }).
			Table(func(c *models.Customer) *table.Table { return table.New(table.NewTextColumn(&c.Name)) }).
			RelationManagers(manager)
	}
}

// createSuppliers creates the tables of the page's supplier, and one supplier.
func createSuppliers(ctx context.Context) error {
	err := dbschema.Create(ctx, "suppliers", func(table *dbschema.Blueprint) {
		table.ID()
		table.String("name")
		table.String("email")
		table.Timestamps()
	})
	if err != nil {
		return err
	}
	err = dbschema.Create(ctx, "product_supplier", func(table *dbschema.Blueprint) {
		table.ForeignID("supplier_id")
		table.ForeignID("product_id")
		table.Boolean("preferred").Default(false)
		table.Integer("lead_time_days").Nullable()
	})
	if err != nil {
		return err
	}

	return db.Table("suppliers").Insert(ctx, db.Values{"name": "Northwind Audio", "email": "orders@northwind.example.com", "created_at": time.Now(), "updated_at": time.Now()})
}

func TestEachPreviewedRelatedPageDrawsItsPreview(t *testing.T) {
	for id, sample := range relatedScenes {
		t.Run(id, func(t *testing.T) {
			var scene struct {
				Resource      map[string]any `json:"resource"`
				HeaderActions []any          `json:"headerActions"`
				Form          any            `json:"form"`
			}
			read(t, filepath.Join(previews, id+".json"), &scene)
			client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
				options.Migrations = append(options.Migrations, db.Migration{Name: "2026_12_22_000000_create_suppliers_table", Run: createSuppliers})
				options.Packages = []laravel.Package{
					halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).DatabaseNotifications(shop.Notifications).Resources(sample.resources()...),
				}
			}))
			admin := client.Create(factories.User)
			url := sample.url
			if url[0] != '/' {
				url = productPages + client.Create(factories.Product).Slug + "/" + url
			}
			page := client.ActingAs(&admin).Get(url).AssertOK()
			if scene.Form != nil {
				compare(t, "form", page.Prop[any](sample.prop), scene.Form)

				return
			}
			built := page.Prop[map[string]any](sample.prop)
			// The preview names its icons, and its frame loads their drawings.
			delete(built, "iconNodes")
			drawn := scene.Resource
			if strings.HasSuffix(sample.prop, ".table") {
				drawn = drawn["table"].(map[string]any)
				ungroup(built)
				ungroup(drawn)
			} else if strings.HasPrefix(sample.prop, manager) {
				ungroup(built["table"].(map[string]any))
			}
			compare(t, "resource", built, drawn)
			if scene.HeaderActions != nil {
				compare(t, "header actions", page.Prop[any]("headerActions"), scene.HeaderActions)
			}
		})
	}
}

// ungroup lays the row actions of a lone menu side by side. Without row
// actions of its own, a manager's row has a menu in Go and buttons in Rust,
// and a store's the other way round, so the test compares the actions alone.
func ungroup(table map[string]any) {
	items, _ := table["recordActions"].([]any)
	if len(items) != 1 {
		return
	}
	if group, ok := items[0].(map[string]any)["group"]; ok {
		table["recordActions"] = group
	}
}
