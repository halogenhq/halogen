// Package scenes holds the Go samples of the docs to the Rust edition's
// scenes: each previewed sample's form, built by Go's builders, is the form
// of the Rust scene of the same ID, which stands for both editions.
package scenes

import (
	"context"
	"encoding/json/v2"
	"io/fs"
	"os"
	"path/filepath"
	"reflect"
	"regexp"
	"testing"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	checkboxlist "shop/docs/forms/checkbox-list/admin"
	codeeditor "shop/docs/forms/code-editor/admin"
	keyvalue "shop/docs/forms/key-value/admin"
	slider "shop/docs/forms/slider/admin"
	textinput "shop/docs/forms/text-input/admin"
	gridandflex "shop/docs/layouts/grid-and-flex/admin"
	"shop/models"
	"shop/policies"
)

// previews is the directory of Rust Shop's scenes, read where it lives.
var previews = filepath.Join("..", "..", "..", "..", "..", "rust", "examples", "shop", "previews")

// scenes builds the resource of each previewed Go sample, by its ID.
var scenes = map[string]func() resource{
	"forms/checkbox-list/1":   func() resource { return checkboxlist.Customers() },
	"forms/checkbox-list/3":   customer(checkboxlist.NewslettersForm),
	"forms/checkbox-list/4":   customer(checkboxlist.EnumNewslettersForm),
	"forms/checkbox-list/6":   customer(checkboxlist.DescribedNewslettersForm),
	"forms/checkbox-list/7":   customer(checkboxlist.WishlistNewslettersForm),
	"forms/checkbox-list/8":   customer(checkboxlist.TwoNewslettersForm),
	"forms/checkbox-list/9":   customer(checkboxlist.NewsletterColumnsForm),
	"forms/checkbox-list/10":  product(checkboxlist.TagsForm),
	"forms/code-editor/1":     func() resource { return codeeditor.Products() },
	"forms/key-value/1":       func() resource { return keyvalue.Products() },
	"forms/key-value/3":       product(keyvalue.FixedSpecificationsForm),
	"forms/slider/1":          func() resource { return slider.Customers() },
	"forms/slider/4":          product(slider.StockLevelsForm),
	"forms/text-input/1":      func() resource { return textinput.Customers() },
	"forms/text-input/17":     order(textinput.NumberForm),
	"forms/text-input/18":     product(textinput.UnitsForm),
	"forms/text-input/19":     customer(textinput.EmailIconForm),
	"forms/text-input/20":     customer(textinput.CountryIconForm),
	"forms/text-input/23":     product(textinput.GeneratedSlugForm),
	"forms/text-input/24":     product(textinput.DollarsForm),
	"layouts/grid-and-flex/1": func() resource { return gridandflex.Products() },
	"layouts/grid-and-flex/2": product(gridandflex.NameAndSKUForm),
	"layouts/grid-and-flex/3": customer(gridandflex.CustomerForm),
	"layouts/grid-and-flex/4": product(gridandflex.DetailsBesideStatusForm),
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
			got, err := json.Marshal(declared.Form)
			if err != nil {
				t.Fatal(err)
			}
			var scene struct {
				Form any `json:"form"`
			}
			read(t, filepath.Join(previews, id+".json"), &scene)
			var form any
			if err := json.Unmarshal(got, &form); err != nil {
				t.Fatal(err)
			}
			if !reflect.DeepEqual(form, scene.Form) {
				want, _ := json.Marshal(scene.Form)
				t.Errorf("the Go sample's form isn't the Rust scene's\n got: %s\nwant: %s", got, want)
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

// order returns the resource of a sample's form of an order, which any
// member of the team may open, as a scene reads it alone.
func order(build func(o *models.Order) *form.Form) func() resource {
	every := func() auth.Ability[models.User] { return anyone }
	each := func(*models.Order) auth.Ability[models.User] { return anyone }

	return func() resource {
		return halogen.NewResource[models.Order, models.User]().
			Policy(halogen.Policy[models.Order, models.User]{ViewAny: every, Create: every, Update: each, Delete: each}).
			Form(build).
			Table(func(o *models.Order) *table.Table { return table.New(table.NewTextColumn(&o.Number)) })
	}
}

// anyone allows every member of the team.
func anyone(context.Context, *models.User) error {
	return nil
}
