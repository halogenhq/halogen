// Package tests holds the test of the Go edition's page "DateRangePicker"
// (docs/go/forms/date-range-picker.md).
package tests

//#region forms/date-range-picker/13
import (
	"net/url"
	"strconv"
	"testing"
	"time"

	"go.laravel.com/model"

	"shop/models"
	"shop/tests"
)

func TestASaleEndsAfterItStarts(t *testing.T) {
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
	starts := time.Now().UTC().Add(48 * time.Hour).Truncate(time.Hour)
	backwards := url.Values{
		"name":           {product.Name},
		"slug":           {product.Slug},
		"sku":            {product.SKU},
		"price":          {product.Price.String()},
		"category_id":    {strconv.FormatInt(product.CategoryID, 10)},
		"status":         {string(product.Status)},
		"sale_price":     {"9.00"},
		"sale_starts_at": {starts.Format(time.RFC3339)},
		"sale_ends_at":   {starts.Add(-time.Hour).Format(time.RFC3339)},
	}

	client.ActingAs(&admin).
		From(record+"/edit").
		Patch(record, backwards).
		AssertRedirectBackWithErrors("sale_ends_at")
	saved, err := model.Find[models.Product](client.Context(), product.ID)
	if err != nil {
		t.Fatal(err)
	}
	if saved.SaleStartsAt != nil || saved.SaleEndsAt != nil {
		t.Errorf("the product's sale runs from %v to %v", saved.SaleStartsAt, saved.SaleEndsAt)
	}
}

//#endregion forms/date-range-picker/13
