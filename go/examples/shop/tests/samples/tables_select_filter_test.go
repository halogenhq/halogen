package samples

import (
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	shop "shop/admin"
	"shop/bootstrap"
	"shop/database/factories"
	datefilter "shop/docs/tables/filters/date-filter/admin"
	price "shop/docs/tables/filters/query-filter/price"
	related "shop/docs/tables/filters/query-filter/related"
	selectfilter "shop/docs/tables/filters/select-filter/admin"
	ternaryfilter "shop/docs/tables/filters/ternary-filter/admin"
	reordering "shop/docs/tables/reordering/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestTheFiltersBoot(t *testing.T) {
	orders := func(filters func(o *models.Order) []table.Filter) halogen.PanelResource[models.User] {
		return shop.Orders().Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number)).Filters(filters(o)...)
		})
	}
	products := func(filters func(p *models.Product) []table.Filter) halogen.PanelResource[models.User] {
		return shop.Products().Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name)).Filters(filters(p)...)
		})
	}
	for name, r := range map[string]halogen.PanelResource[models.User]{
		"open":         orders(func(o *models.Order) []table.Filter { return []table.Filter{selectfilter.OpenFilter(o)} }),
		"countries":    orders(func(o *models.Order) []table.Filter { return []table.Filter{selectfilter.CountryFilter(o)} }),
		"customer":     orders(func(o *models.Order) []table.Filter { return []table.Filter{selectfilter.CustomerFilter(o)} }),
		"preloaded":    orders(func(o *models.Order) []table.Filter { return []table.Filter{selectfilter.PreloadedCustomers(o)} }),
		"labelled":     orders(func(o *models.Order) []table.Filter { return []table.Filter{selectfilter.LabelledCustomerFilter(o)} }),
		"home page":    products(func(p *models.Product) []table.Filter { return []table.Filter{ternaryfilter.OpenOnFeatured(p)} }),
		"price":        products(func(*models.Product) []table.Filter { return []table.Filter{price.PriceFilter()} }),
		"price's chip": products(func(*models.Product) []table.Filter { return []table.Filter{price.PriceChip()} }),
		"customer's":   orders(func(*models.Order) []table.Filter { return []table.Filter{related.CustomerOrdersFilter()} }),
	} {
		t.Run(name, func(t *testing.T) {
			halogentest.AssertResourceBoots(t, r)
		})
	}
}

// The products without the pages of its products, whose fields relate resources that the panels here leave out.
func shelvedProducts() *halogen.Resource[models.Product, models.User] {
	return halogen.For[models.User]().NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		Form(func(p *models.Product) *form.Form { return form.New(form.NewTextInput(&p.Name).Required()) })
}

func TestAShelfOutsideTheChoicesKeepsNothing(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		products := shelvedProducts().Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name)).Filters(selectfilter.ShelfFilter(p))
		})
		categories := reordering.Categories().Table(func(c *models.Category) *table.Table {
			return table.New(table.NewTextColumn(&c.Name)).
				Filters(table.NewRelationshipSelectFilter(&c.Parent, &c.Parent.Name).EmptyOption())
		})
		panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Resources(products, categories, shop.Tags())
		options.Packages = []laravel.Package{panel}
	}))
	staff := client.Create(factories.User.State(factories.Staff))
	// Audio, the first category, is at the catalog's top: the shelves under
	// it are the filter's choices, and it isn't one of them.
	halogentest.ReadList(t, client.ActingAs(&staff).Get("/admin/products?filter[category]=1").AssertOK()).AssertCountTableRecords(0)
	halogentest.ReadList(t, client.ActingAs(&staff).Get("/admin/products?filter[category]=5").AssertOK()).AssertCountTableRecords(3)
	halogentest.ReadList(t, client.ActingAs(&staff).Get("/admin/categories?filter[parent]=__empty").AssertOK()).AssertCountTableRecords(4)
}

func TestADateFilterOfAQueryKeepsTheOrdersOfTheChosenPeriod(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		orders := shop.Orders().Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number)).Filters(datefilter.CustomerSinceFilter())
		})
		panel := shop.ForProducts(halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).DatabaseNotifications(shop.Notifications)).
			Resources(orders, shop.Customers(), shop.OrderItems(), shop.Products(), shop.Categories(), shop.Tags())
		options.Packages = []laravel.Package{panel}
	}))
	staff := client.Create(factories.User.State(factories.Staff))
	for _, joined := range []time.Time{time.Date(1999, 11, 3, 0, 0, 0, 0, time.UTC), time.Date(1999, 11, 4, 23, 59, 59, 0, time.UTC), time.Date(1999, 11, 5, 0, 0, 0, 0, time.UTC)} {
		customer := client.Create(factories.Customer, func(c *models.Customer) { c.CreatedAt = joined })
		client.Create(factories.Order, func(o *models.Order) { o.CustomerID = customer.ID })
	}
	halogentest.ReadList(t, client.ActingAs(&staff).Get("/admin/orders?filter[customer_since]=1999-11-03..1999-11-04").AssertOK()).AssertCountTableRecords(2)
}

func TestATitleIsAColumnOfTheRelatedModel(t *testing.T) {
	options := bootstrap.Options()
	products := shelvedProducts().Table(func(p *models.Product) *table.Table {
		return table.New(table.NewTextColumn(&p.Name)).Filters(table.NewRelationshipSelectFilter(&p.Category, &p.Name))
	})
	panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Resources(products, shop.Categories(), shop.Tags())
	options.Packages = []laravel.Package{panel}
	_, err := laravel.New(options)
	const want = "halogen: the admin panel's products resource: its table: a field of type string isn't a column of Category"
	if err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the boot error %v doesn't say %q", err, want)
	}
}
