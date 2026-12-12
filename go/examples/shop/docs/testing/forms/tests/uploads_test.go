package tests

//#region testing/forms/3
import (
	"net/url"
	"strings"
	"testing"

	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestAnAdminAddsAPhotoToAProduct(t *testing.T) {
	client := tests.New(t, laraveltest.FakeDisk("local", "public"))
	user := client.Create(factories.User)
	admin := client.ActingAs(&user)
	product, err := model.Query[models.Product]().WhereEq("slug", "linen-apron").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	uploaded := admin.WithHeader("Accept", "application/json").
		Upload("/admin/uploads",
			url.Values{"resource": {"products"}, "field": {"images"}, "record": {product.Slug}},
			webtest.FakeImage("file", "aria.png", 800, 800)).
		AssertOK()
	token := uploaded.JSON[map[string]string]()["token"]

	input := halogentest.ReadFormPage(t, admin.Get("/admin/products/linen-apron/edit")).Submitted()
	input["images"] = []string{token}
	halogentest.ResourceAt("/admin/products").
		Update(t, admin.Client, product.Slug, input).
		AssertRedirect("/admin/products/linen-apron/edit")

	saved, err := model.Find[models.Product](client.Context(), product.ID)
	if err != nil {
		t.Fatal(err)
	}
	images := saved.Images.V
	if len(images) != 1 || !strings.HasPrefix(images[0], "products/") {
		t.Fatalf("the product's photos are %v", images)
	}
	client.Disk("public").AssertExists(images[0])
}

//#endregion testing/forms/3
