// Package tests holds the test of the Go edition's page "ImageEntry"
// (docs/go/infolists/image-entry.md).
package tests

//#region infolists/image-entry/9
import (
	"strings"
	"testing"

	"go.laravel.com/db"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestAProductShowsItsImages(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	product := client.Create(factories.Product, func(p *models.Product) {
		p.Images = &db.JSON[[]string]{V: []string{"products/headphones.jpg"}}
	})

	url := client.ActingAs(&admin).
		Get("/admin/products/" + product.Slug).
		AssertOK().
		Prop[string]("record.images.0")
	if !strings.HasSuffix(url, "/products/headphones.jpg") {
		t.Errorf("the product's photo is at %s", url)
	}
}

//#endregion infolists/image-entry/9
