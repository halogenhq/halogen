// Package tests holds the test of the Go edition's page "ImageColumn"
// (docs/go/tables/image-column.md).
package tests

//#region tables/image-column/10
import (
	"strings"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestTheListShowsAProductsPhotos(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	category, err := model.Query[models.Category]().OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	product := models.Product{
		CategoryID: category.ID,
		Name:       "Aria Studio",
		Slug:       "aria-studio",
		SKU:        "ARIA-STUDIO",
		Price:      numeric.MustParse("199.00"),
		Images:     &db.JSON[[]string]{V: []string{"products/aria-front.jpg"}},
	}
	if err := model.Create(client.Context(), &product); err != nil {
		t.Fatal(err)
	}

	url := client.ActingAs(&admin).
		Get("/admin/products?search=Aria+Studio").
		Prop[string]("records.data.0.images.0")
	if !strings.HasSuffix(url, "/products/aria-front.jpg") {
		t.Errorf("the product's photo is at %s", url)
	}
}

//#endregion tables/image-column/10
