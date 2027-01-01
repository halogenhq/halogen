package samples

import (
	"strconv"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestTheProductFormMarksTheTagsThatItLinksAsCurated(t *testing.T) {
	client := tests.New(t)
	owner := client.Create(factories.User)
	product, err := model.Query[models.Product]().OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	gift := models.Tag{Name: "Gift", Slug: "gift"}
	if err := model.Create(client.Context(), &gift); err != nil {
		t.Fatal(err)
	}

	submitted := halogentest.ReadFormPage(t, client.ActingAs(&owner).Get("/admin/products/"+product.Slug+"/edit").AssertOK()).Submitted()
	submitted["tags"] = []string{strconv.FormatInt(gift.ID, 10)}
	client.ActingAs(&owner).WithHeader("If-Match", "*").PatchJSON("/admin/products/"+product.Slug, submitted).AssertRedirectContains("/admin/products")
	client.AssertDatabaseHas("product_tag", db.Values{"product_id": product.ID, "tag_id": gift.ID, "curated": true})
}
