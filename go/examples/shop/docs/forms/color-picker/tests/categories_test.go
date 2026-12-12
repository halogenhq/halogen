// Package tests holds the forms/color-picker examples for Go Shop.
package tests

//#region forms/color-picker/6
import (
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestShelfAccent(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	category := client.Create(factories.Category)
	categories := halogentest.ResourceAt("/admin/categories")
	browser := client.ActingAs(&admin).From("/admin/categories").Client
	input := map[string]any{"name": category.Name, "slug": category.Slug, "color": "orange"}
	categories.Update(t, browser, category.ID, input).AssertUnprocessable().AssertInvalid("color")
	input["color"] = "#ea580c"
	categories.Update(t, browser, category.ID, input).AssertRedirectContains("/categories")
	saved, err := model.Find[models.Category](client.Context(), category.ID)
	if err != nil {
		t.Fatal(err)
	}
	if saved.Color == nil || *saved.Color != "#ea580c" {
		t.Error("the shelf should have an orange accent")
	}
}

//#endregion forms/color-picker/6
