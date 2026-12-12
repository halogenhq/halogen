// Package scenes holds the Go samples of the docs to the Rust edition's
// scenes: what each previewed sample builds with Go's builders, a form, a
// table, a record action or a resource's page, is that part of the Rust
// scene of the same ID, which stands for both editions.
package scenes

import (
	"context"
	"encoding/json/v2"
	"io/fs"
	"os"
	"path/filepath"
	"reflect"
	"regexp"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/bootstrap"
	writeanaction "shop/docs/actions/write-an-action/admin"
	checkboxlist "shop/docs/forms/checkbox-list/admin"
	codeeditor "shop/docs/forms/code-editor/admin"
	daterangepicker "shop/docs/forms/date-range-picker/admin"
	expressions "shop/docs/forms/expressions/admin"
	fieldbasics "shop/docs/forms/field-basics/admin"
	keyvalue "shop/docs/forms/key-value/admin"
	slider "shop/docs/forms/slider/admin"
	tagsinput "shop/docs/forms/tags-input/admin"
	textinput "shop/docs/forms/text-input/admin"
	toggle "shop/docs/forms/toggle/admin"
	validation "shop/docs/forms/validation/admin"
	gridandflex "shop/docs/layouts/grid-and-flex/admin"
	editpage "shop/docs/resources/edit-page/admin"
	queryfilter "shop/docs/tables/query-filter/admin"
	"shop/models"
	"shop/policies"
)

// previews is the directory of Rust Shop's scenes, read where it lives.
var previews = filepath.Join("..", "..", "..", "..", "..", "rust", "examples", "shop", "previews")

// scenes builds the resource of each previewed Go sample, by its ID: the
// resource whose form a forms/ or layouts/ sample declares, whose table a
// tables/ sample declares, or that lists an actions/ sample's action on its
// records.
var scenes = map[string]func() resource{
	"actions/write-an-action/2":  orderActions(action.NewRecordAction(writeanaction.CancelOrder{})),
	"forms/checkbox-list/1":      func() resource { return checkboxlist.Customers() },
	"forms/checkbox-list/3":      customer(checkboxlist.NewslettersForm),
	"forms/checkbox-list/4":      customer(checkboxlist.EnumNewslettersForm),
	"forms/checkbox-list/6":      customer(checkboxlist.DescribedNewslettersForm),
	"forms/checkbox-list/7":      customer(checkboxlist.WishlistNewslettersForm),
	"forms/checkbox-list/8":      customer(checkboxlist.TwoNewslettersForm),
	"forms/checkbox-list/9":      customer(checkboxlist.NewsletterColumnsForm),
	"forms/checkbox-list/10":     product(checkboxlist.TagsForm),
	"forms/code-editor/1":        func() resource { return codeeditor.Products() },
	"forms/date-range-picker/1":  func() resource { return daterangepicker.Products() },
	"forms/date-range-picker/3":  product(daterangepicker.SaleWindowForm),
	"forms/date-range-picker/4":  product(daterangepicker.SaleForm),
	"forms/date-range-picker/5":  product(daterangepicker.RequiredSaleForm),
	"forms/date-range-picker/6":  product(daterangepicker.SaleDaysForm),
	"forms/date-range-picker/7":  product(daterangepicker.SaleMinutesForm),
	"forms/date-range-picker/9":  product(daterangepicker.NewYorkSaleForm),
	"forms/date-range-picker/12": product(daterangepicker.PricedSaleForm),
	"forms/expressions/1":        func() resource { return expressions.Orders() },
	"forms/expressions/2":        product(expressions.FeaturedForm),
	"forms/expressions/3":        order(expressions.CancelledNotesForm),
	"forms/expressions/4":        order(expressions.LockedCountryForm),
	"forms/expressions/5":        func() resource { return expressions.Products() },
	"forms/expressions/7":        order(expressions.PagesForm),
	"forms/expressions/8":        order(expressions.ShippedPagesForm),
	"forms/field-basics/1":       func() resource { return fieldbasics.Products() },
	"forms/field-basics/2":       order(fieldbasics.OrderNumberForm),
	"forms/field-basics/3":       product(fieldbasics.NameSectionForm),
	"forms/field-basics/4":       customer(fieldbasics.InlinePhoneForm),
	"forms/field-basics/5":       customer(fieldbasics.PhonePlaceholderForm),
	"forms/field-basics/6":       product(fieldbasics.StockHelpForm),
	"forms/field-basics/7":       order(fieldbasics.ShippingCountryHintForm),
	"forms/field-basics/8":       order(fieldbasics.StoreNumberForm),
	"forms/field-basics/9":       product(fieldbasics.PriceHintForm),
	"forms/field-basics/11":      product(fieldbasics.PublicNameForm),
	"forms/field-basics/12":      product(fieldbasics.SKUCountForm),
	"forms/field-basics/13":      customer(fieldbasics.NameForm),
	"forms/field-basics/14":      order(fieldbasics.NumberOnCreateForm),
	"forms/field-basics/15":      category(fieldbasics.UnmarkedNameForm),
	"forms/field-basics/21":      product(fieldbasics.DisabledSKUForm),
	"forms/field-basics/22":      order(fieldbasics.CustomerOnCreateForm),
	"forms/field-basics/23":      order(fieldbasics.PaidTotalForm),
	"forms/field-basics/25":      order(fieldbasics.SpannedForm),
	"forms/field-basics/26":      order(fieldbasics.FullRowNotesForm),
	"forms/field-basics/27":      order(fieldbasics.TotalOnTheRightForm),
	"forms/field-basics/28":      order(fieldbasics.TotalFirstForm),
	"forms/field-basics/30":      product(fieldbasics.GeneratedSlugForm),
	"forms/key-value/1":          func() resource { return keyvalue.Products() },
	"forms/key-value/3":          product(keyvalue.FixedSpecificationsForm),
	"forms/slider/1":             func() resource { return slider.Customers() },
	"forms/slider/4":             product(slider.StockLevelsForm),
	"forms/tags-input/1":         func() resource { return tagsinput.Customers() },
	"forms/tags-input/3":         product(tagsinput.KeywordsForm),
	"forms/tags-input/5":         customer(tagsinput.HashTagsForm),
	"forms/tags-input/6":         customer(tagsinput.CustomerTagsForm),
	"forms/tags-input/7":         customer(tagsinput.ColoredTagsForm),
	"forms/tags-input/9":         customer(tagsinput.OrderedTagsForm),
	"forms/tags-input/10":        customer(tagsinput.MovableTagsForm),
	"forms/text-input/1":         func() resource { return textinput.Customers() },
	"forms/text-input/17":        order(textinput.NumberForm),
	"forms/text-input/18":        product(textinput.UnitsForm),
	"forms/text-input/19":        customer(textinput.EmailIconForm),
	"forms/text-input/20":        customer(textinput.CountryIconForm),
	"forms/text-input/23":        product(textinput.GeneratedSlugForm),
	"forms/text-input/24":        product(textinput.DollarsForm),
	"forms/toggle/1":             func() resource { return toggle.Products() },
	"forms/toggle/5":             product(toggle.StarredForm),
	"forms/toggle/6":             product(toggle.ColoredForm),
	"forms/toggle/7":             product(toggle.LabelAboveForm),
	"forms/validation/2":         order(validation.ShippedAtForm),
	"layouts/grid-and-flex/1":    func() resource { return gridandflex.Products() },
	"layouts/grid-and-flex/2":    product(gridandflex.NameAndSKUForm),
	"layouts/grid-and-flex/3":    customer(gridandflex.CustomerForm),
	"layouts/grid-and-flex/4":    product(gridandflex.DetailsBesideStatusForm),
	"tables/query-filter/4":      orderTable(queryfilter.OrdersTable),
}

// resource is what a scene reads of a sample's resource.
type resource interface {
	Boot() error
	Declared(ctx context.Context) (schema.Resource, error)
}

func TestEachPreviewedSampleDrawsItsRustScene(t *testing.T) {
	for id, build := range scenes {
		t.Run(id, func(t *testing.T) {
			r := build()
			if err := r.Boot(); err != nil {
				t.Fatal(err)
			}
			declared, err := r.Declared(context.Background())
			if err != nil {
				t.Fatal(err)
			}
			var scene struct {
				Form     any `json:"form"`
				Actions  any `json:"actions"`
				Resource struct {
					Table any `json:"table"`
				} `json:"resource"`
			}
			read(t, filepath.Join(previews, id+".json"), &scene)
			part, built, want := "form", any(declared.Form), scene.Form
			switch {
			case strings.HasPrefix(id, "actions/"):
				part, built, want = "actions", declared.Table.RecordActions, scene.Actions
			case strings.HasPrefix(id, "tables/"):
				part, built, want = "table", declared.Table, scene.Resource.Table
			}
			got, err := json.Marshal(built)
			if err != nil {
				t.Fatal(err)
			}
			var drawn any
			if err := json.Unmarshal(got, &drawn); err != nil {
				t.Fatal(err)
			}
			if !reflect.DeepEqual(drawn, want) {
				wanted, _ := json.Marshal(want)
				t.Errorf("the Go sample's %s isn't the Rust scene's\n got: %s\nwant: %s", part, got, wanted)
			}
		})
	}
}

// pages are the previewed resources/ samples, by their IDs: each resource,
// and the edit page that its Rust scene draws, of the model's last record.
var pages = map[string]struct {
	resource func() halogen.AnyResource
	at       func(ctx context.Context) (string, error)
}{
	"resources/edit-page/5": {
		resource: func() halogen.AnyResource { return editpage.Orders() },
		at: func(ctx context.Context) (string, error) {
			last, err := model.Query[models.Order]().OrderByDesc("id").First(ctx)
			return "/admin/orders/" + last.Number + "/edit", err
		},
	},
	"resources/edit-page/7": {
		resource: func() halogen.AnyResource { return editpage.SectionedProducts() },
		at: func(ctx context.Context) (string, error) {
			last, err := model.Query[models.Product]().OrderByDesc("id").First(ctx)
			return "/admin/products/" + last.Slug + "/edit", err
		},
	},
}

// pageScript is the script element that holds a full visit's Inertia page.
var pageScript = regexp.MustCompile(`(?is)<script\s(?:[^>]*\s)?data-page(?:[\s=][^>]*)?>(.*?)</script>`)

func TestEachPreviewedPageDrawsItsRustScene(t *testing.T) {
	for id, sample := range pages {
		t.Run(id, func(t *testing.T) {
			resource := sample.resource()
			options := bootstrap.Options()
			options.Packages = []laravel.Package{
				react.New(),
				halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).Resources(resource),
			}
			env := map[string]string{"APP_ENV": "testing"}
			if os.Getenv("DATABASE_URL") == "" {
				env["DATABASE_URL"] = "sqlite::memory:"
			}
			client := laraveltest.New(t, options, laraveltest.Env(env), laraveltest.RefreshDatabase, laraveltest.SeedOnce("database"))
			admin, err := model.Query[models.User]().WhereEq("role", models.RoleAdmin).First(client.Context())
			if err != nil {
				t.Fatal(err)
			}
			at, err := sample.at(client.Context())
			if err != nil {
				t.Fatal(err)
			}
			found := pageScript.FindStringSubmatch(client.ActingAs(&admin).Get(at).AssertOK().Body)
			if found == nil {
				t.Fatalf("%s isn't an Inertia page", at)
			}
			var page struct {
				Props struct {
					HeaderActions any `json:"headerActions"`
				} `json:"props"`
			}
			if err := json.Unmarshal([]byte(found[1]), &page); err != nil {
				t.Fatal(err)
			}
			declared, err := resource.Declared(client.Context())
			if err != nil {
				t.Fatal(err)
			}
			var scene struct {
				Resource      any `json:"resource"`
				HeaderActions any `json:"headerActions"`
			}
			read(t, filepath.Join(previews, id+".json"), &scene)
			for _, part := range []struct {
				name        string
				built, want any
			}{
				{"resource", declared, scene.Resource},
				{"header actions", page.Props.HeaderActions, scene.HeaderActions},
			} {
				got, err := json.Marshal(part.built)
				if err != nil {
					t.Fatal(err)
				}
				var drawn any
				if err := json.Unmarshal(got, &drawn); err != nil {
					t.Fatal(err)
				}
				if !reflect.DeepEqual(drawn, part.want) {
					wanted, _ := json.Marshal(part.want)
					t.Errorf("the Go sample's %s isn't the Rust scene's\n got: %s\nwant: %s", part.name, got, wanted)
				}
			}
		})
	}
}

// region is a region's opening marker in a Go file of Shop.
var region = regexp.MustCompile(`(?m)^//#region (\S+)$`)

func TestEachRegionWithARustSceneHasOne(t *testing.T) {
	err := filepath.WalkDir(filepath.Join("..", ".."), func(path string, entry fs.DirEntry, err error) error {
		if err != nil || entry.IsDir() || filepath.Ext(path) != ".go" {
			return err
		}
		source, err := os.ReadFile(path)
		if err != nil {
			return err
		}
		for _, match := range region.FindAllSubmatch(source, -1) {
			id := string(match[1])
			if _, err := os.Stat(filepath.Join(previews, id+".json")); err == nil {
				_, isForm := scenes[id]
				_, isPage := pages[id]
				if !isForm && !isPage {
					t.Errorf("%s holds the region %s, whose Rust sample has a scene, which scenes doesn't build", path, id)
				}
			}
		}

		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}

// read decodes the JSON file at path into value.
func read(t *testing.T, path string, value any) {
	t.Helper()
	data, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	if err := json.Unmarshal(data, value); err != nil {
		t.Fatal(err)
	}
}

// customer returns the resource of a sample's form of a customer.
func customer(build func(c *models.Customer) *form.Form) func() resource {
	return func() resource {
		return halogen.NewResource[models.Customer, models.User]().
			Policy(halogen.Policy[models.Customer, models.User]{
				ViewAny: policies.ViewAnyCustomers,
				Create:  policies.CreateCustomer,
				Update:  policies.UpdateCustomer,
				Delete:  policies.DeleteCustomer,
			}).
			Form(build).
			Table(func(c *models.Customer) *table.Table { return table.New(table.NewTextColumn(&c.Name)) })
	}
}

// category returns the resource of a sample's form of a category.
func category(build func(c *models.Category) *form.Form) func() resource {
	return func() resource {
		return halogen.NewResource[models.Category, models.User]().
			Policy(halogen.Policy[models.Category, models.User]{
				ViewAny: policies.ViewAnyCategories,
				Create:  policies.CreateCategory,
				Update:  policies.UpdateCategory,
				Delete:  policies.DeleteCategory,
			}).
			Form(build).
			Table(func(c *models.Category) *table.Table { return table.New(table.NewTextColumn(&c.Name)) })
	}
}

// product returns the resource of a sample's form of a product.
func product(build func(p *models.Product) *form.Form) func() resource {
	return func() resource {
		return halogen.NewResource[models.Product, models.User]().
			Policy(halogen.Policy[models.Product, models.User]{
				ViewAny: policies.ViewAnyProducts,
				Create:  policies.CreateProduct,
				Update:  policies.UpdateProduct,
				Delete:  policies.DeleteProduct,
			}).
			Form(build).
			Table(func(p *models.Product) *table.Table { return table.New(table.NewTextColumn(&p.Name)) })
	}
}

// orders returns the resource of orders, under the shop's policies, that a
// sample completes.
func orders() *halogen.Resource[models.Order, models.User] {
	return halogen.NewResource[models.Order, models.User]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		})
}

// orderTable returns the resource of a sample's table of orders.
func orderTable(build func(o *models.Order) *table.Table) func() resource {
	return func() resource {
		return orders().
			Form(func(o *models.Order) *form.Form { return form.New(form.NewTextInput(&o.Number)) }).
			Table(build)
	}
}

// orderActions returns the resource that lists a sample's actions on each
// order.
func orderActions(actions ...halogen.ActionItem) func() resource {
	return func() resource {
		return orders().
			Form(func(o *models.Order) *form.Form { return form.New(form.NewTextInput(&o.Number)) }).
			Table(func(o *models.Order) *table.Table { return table.New(table.NewTextColumn(&o.Number)) }).
			RecordActions(actions...)
	}
}

// order returns the resource of a sample's form of an order.
func order(build func(o *models.Order) *form.Form) func() resource {
	return func() resource {
		return orders().
			Form(build).
			Table(func(o *models.Order) *table.Table { return table.New(table.NewTextColumn(&o.Number)) })
	}
}
