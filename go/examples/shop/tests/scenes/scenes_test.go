// Package scenes holds the Go samples of the docs to the Rust edition's
// scenes: what each previewed sample builds with Go's builders, a form or a
// record action, is that part of the Rust scene of the same ID, which stands
// for both editions.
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

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	writeanaction "shop/docs/actions/write-an-action/admin"
	checkboxlist "shop/docs/forms/checkbox-list/admin"
	codeeditor "shop/docs/forms/code-editor/admin"
	keyvalue "shop/docs/forms/key-value/admin"
	slider "shop/docs/forms/slider/admin"
	toggle "shop/docs/forms/toggle/admin"
	"shop/models"
	"shop/policies"
)

// previews is the directory of Rust Shop's scenes, read where it lives.
var previews = filepath.Join("..", "..", "..", "..", "..", "rust", "examples", "shop", "previews")

// scenes builds the resource of each previewed Go sample, by its ID: the
// resource whose form a forms/ sample declares, or that lists an actions/
// sample's action on its records.
var scenes = map[string]func() resource{
	"actions/write-an-action/2": order(action.NewRecordAction(writeanaction.CancelOrder{})),
	"forms/checkbox-list/1":     func() resource { return checkboxlist.Customers() },
	"forms/checkbox-list/3":     customer(checkboxlist.NewslettersForm),
	"forms/checkbox-list/4":     customer(checkboxlist.EnumNewslettersForm),
	"forms/checkbox-list/6":     customer(checkboxlist.DescribedNewslettersForm),
	"forms/checkbox-list/7":     customer(checkboxlist.WishlistNewslettersForm),
	"forms/checkbox-list/8":     customer(checkboxlist.TwoNewslettersForm),
	"forms/checkbox-list/9":     customer(checkboxlist.NewsletterColumnsForm),
	"forms/checkbox-list/10":    product(checkboxlist.TagsForm),
	"forms/code-editor/1":       func() resource { return codeeditor.Products() },
	"forms/key-value/1":         func() resource { return keyvalue.Products() },
	"forms/key-value/3":         product(keyvalue.FixedSpecificationsForm),
	"forms/slider/1":            func() resource { return slider.Customers() },
	"forms/slider/4":            product(slider.StockLevelsForm),
	"forms/toggle/1":            func() resource { return toggle.Products() },
	"forms/toggle/5":            product(toggle.StarredForm),
	"forms/toggle/6":            product(toggle.ColoredForm),
	"forms/toggle/7":            product(toggle.LabelAboveForm),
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
			part, built := "form", any(declared.Form)
			if strings.HasPrefix(id, "actions/") {
				part, built = "actions", declared.Table.RecordActions
			}
			got, err := json.Marshal(built)
			if err != nil {
				t.Fatal(err)
			}
			var scene map[string]any
			read(t, filepath.Join(previews, id+".json"), &scene)
			var drawn any
			if err := json.Unmarshal(got, &drawn); err != nil {
				t.Fatal(err)
			}
			if !reflect.DeepEqual(drawn, scene[part]) {
				want, _ := json.Marshal(scene[part])
				t.Errorf("the Go sample's %s isn't the Rust scene's\n got: %s\nwant: %s", part, got, want)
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
				if _, ok := scenes[id]; !ok {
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

// order returns the resource that lists a sample's actions on each order.
func order(actions ...halogen.ActionItem) func() resource {
	return func() resource {
		return halogen.NewResource[models.Order, models.User]().
			Policy(halogen.Policy[models.Order, models.User]{
				ViewAny: policies.ViewAnyOrders,
				Create:  policies.CreateOrder,
				Update:  policies.UpdateOrder,
				Delete:  policies.DeleteOrder,
			}).
			Form(func(o *models.Order) *form.Form { return form.New(form.NewTextInput(&o.Number)) }).
			Table(func(o *models.Order) *table.Table { return table.New(table.NewTextColumn(&o.Number)) }).
			RecordActions(actions...)
	}
}
