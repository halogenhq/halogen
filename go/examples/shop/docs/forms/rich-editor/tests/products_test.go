// Package tests holds the test of the Go edition's page "RichEditor"
// (docs/go/forms/rich-editor.md).
package tests

//#region forms/rich-editor/17
import (
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestADescriptionKeepsNoScript(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)
	product := client.Create(factories.Product)
	admin := client.ActingAs(&user)
	edit := "/admin/products/" + product.Slug + "/edit"

	input := halogentest.ReadFormPage(t, admin.Get(edit)).Submitted()
	input["description"] = "<p>Plays loud.</p><script>alert(1)</script>"
	halogentest.ResourceAt("/admin/products").
		Update(t, admin.Client, product.Slug, input).
		AssertRedirect(edit)

	client.AssertDatabaseHas("products", db.Values{"id": product.ID, "description": "<p>Plays loud.</p>"})
}

//#endregion forms/rich-editor/17
