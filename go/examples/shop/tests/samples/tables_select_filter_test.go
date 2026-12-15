package samples

import (
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	shop "shop/admin"
	"shop/bootstrap"
	"shop/database/factories"
	reordering "shop/docs/tables/reordering/admin"
	selectfilter "shop/docs/tables/select-filter/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestTheFiltersBoot(t *testing.T) {
	for name, r := range map[string]halogen.PanelResource[models.User]{
		"stage": shop.Orders().Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number)).Filters(selectfilter.StageFilter(o))
		}),
		"status": shop.Products().Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name)).Filters(selectfilter.StatusFilter(p))
		}),
		"open": shop.Orders().Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number)).Filters(selectfilter.OpenFilter(o))
		}),
		"customer": shop.Orders().Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number)).Filters(selectfilter.CustomerFilter(o))
		}),
		"labelled": shop.Orders().Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number)).Filters(selectfilter.LabelledCustomerFilter(o))
		}),
	} {
		t.Run(name, func(t *testing.T) {
			halogentest.AssertResourceBoots(t, r)
		})
	}
}

func TestAShelfOutsideTheChoicesKeepsNothing(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		products := selectfilter.Products().Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name)).Filters(selectfilter.ShelfFilter(p))
		})
		categories := reordering.Categories().Table(func(c *models.Category) *table.Table {
			return table.New(table.NewTextColumn(&c.Name)).Filters(selectfilter.ParentFilter(c))
		})
		panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Resources(products, categories, shop.Tags())
		options.Packages = []laravel.Package{react.New(), panel}
	}))
	staff := client.Create(factories.User.State(factories.Staff))
	// Audio, the first category, is at the catalog's top: the shelves under
	// it are the filter's choices, and it isn't one of them.
	halogentest.ReadList(t, client.ActingAs(&staff).Get("/admin/products?filter[category]=1").AssertOK()).AssertCountTableRecords(0)
	halogentest.ReadList(t, client.ActingAs(&staff).Get("/admin/products?filter[category]=5").AssertOK()).AssertCountTableRecords(3)
	halogentest.ReadList(t, client.ActingAs(&staff).Get("/admin/categories?filter[parent]=__empty").AssertOK()).AssertCountTableRecords(4)
}

func TestATitleIsAColumnOfTheRelatedModel(t *testing.T) {
	options := bootstrap.Options()
	products := selectfilter.Products().Table(func(p *models.Product) *table.Table {
		return table.New(table.NewTextColumn(&p.Name)).Filters(table.NewRelationshipSelectFilter(&p.Category, "email"))
	})
	panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Resources(products, shop.Categories(), shop.Tags())
	options.Packages = []laravel.Package{react.New(), panel}
	_, err := laravel.New(options)
	const want = "laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its table: models.Category has no email column to show its records by"
	if err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the boot error %v doesn't say %q", err, want)
	}
}
