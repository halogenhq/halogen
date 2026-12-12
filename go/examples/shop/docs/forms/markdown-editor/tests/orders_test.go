// Package tests holds the test of the Go edition's page "MarkdownEditor"
// (docs/go/forms/markdown-editor.md).
package tests

//#region forms/markdown-editor/8
import (
	"testing"

	"go.laravel.com/model"

	"shop/models"
	"shop/tests"
)

func TestNotesKeepTheirMarkdown(t *testing.T) {
	client := tests.New(t)
	staff, err := model.Query[models.User]().WhereEq("role", models.RoleStaff).First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	order, err := model.Query[models.Order]().OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	edit := func(notes any) map[string]any {
		return map[string]any{
			"number":           order.Number,
			"customer_id":      order.CustomerID,
			"total":            order.Total.String(),
			"shipping_country": order.ShippingCountry,
			"placed_at":        order.PlacedAt,
			"status":           order.Status,
			"notes":            notes,
		}
	}
	staffer := client.ActingAs(&staff)

	staffer.PatchJSON("/admin/orders/"+order.Number, edit("**Gift wrap:** yes")).
		AssertRedirect("/admin/orders/" + order.Number + "/edit")
	staffer.PatchJSON("/admin/orders/"+order.Number, edit([]string{"not", "text"})).
		AssertUnprocessable().
		AssertInvalid("notes")

	saved, err := model.Find[models.Order](client.Context(), order.ID)
	if err != nil {
		t.Fatal(err)
	}
	if saved.Notes == nil || *saved.Notes != "**Gift wrap:** yes" {
		t.Errorf("the notes are saved as %v", saved.Notes)
	}
}

//#endregion forms/markdown-editor/8
