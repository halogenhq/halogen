package tests

//#region resources/drafts-and-publishing/test
import (
	"testing"

	"shop/database/factories"
	"shop/models"
)

func TestADraftNeedsADescriptionToBePublished(t *testing.T) {
	client := New(t)
	admin := client.Create(factories.User)
	draft := client.Create(factories.Product, func(p *models.Product) { p.Status = models.ProductStatusDraft })
	browser := client.ActingAs(&admin).Client
	input := map[string]any{"name": draft.Name, "description": "", "status": "draft"}

	browser.WithHeader("If-Match", "*").PatchJSON("/admin/products/"+draft.Slug+"?_button=publish", input).
		AssertUnprocessable().AssertInvalid("description")
	input["description"] = "Closed-back, 40 hours a charge."
	browser.WithHeader("If-Match", "*").PatchJSON("/admin/products/"+draft.Slug+"?_button=publish", input).
		AssertRedirect("/admin/products/" + draft.Slug + "/edit")

	if stored := client.Find[models.Product](draft.ID); stored.Status != models.ProductStatusActive {
		t.Errorf("the product is %s", stored.Status)
	}
}

//#endregion resources/drafts-and-publishing/test
