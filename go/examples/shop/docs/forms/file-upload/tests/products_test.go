// Package tests holds the test of the Go edition's page "FileUpload"
// (docs/go/forms/file-upload.md).
package tests

//#region forms/file-upload/7
import (
	"net/url"
	"strconv"
	"testing"

	"go.laravel.com/model"

	"shop/models"
	"shop/tests"
)

func TestAProductKeepsItsOwnManual(t *testing.T) {
	client := tests.New(t)
	admin, err := model.Query[models.User]().WhereEq("role", models.RoleAdmin).First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	product, err := model.Query[models.Product]().OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	record := "/admin/products/" + product.Slug
	stolen := url.Values{
		"name":        {product.Name},
		"slug":        {product.Slug},
		"sku":         {product.SKU},
		"price":       {product.Price.String()},
		"category_id": {strconv.FormatInt(product.CategoryID, 10)},
		"status":      {string(product.Status)},
		"manual":      {"manuals/someone-elses.pdf"},
	}

	client.ActingAs(&admin).
		From(record+"/edit").
		Patch(record, stolen).
		AssertRedirectBackWithErrors("manual")
	saved, err := model.Find[models.Product](client.Context(), product.ID)
	if err != nil {
		t.Fatal(err)
	}
	if saved.Manual != nil {
		t.Errorf("the product's manual is %s", *saved.Manual)
	}
}

//#endregion forms/file-upload/7
