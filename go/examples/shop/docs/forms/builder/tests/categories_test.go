// Package tests holds the test of the Go edition's page "Builder"
// (docs/go/forms/builder.md).
package tests

//#region forms/builder/6
import (
	"strconv"
	"testing"

	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestABannerNeedsAHeading(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withPageBuilder))
	staff := client.Create(factories.User.State(factories.Staff))
	category := client.Create(factories.Category)
	edit := "/admin/categories/" + strconv.FormatInt(category.ID, 10) + "/edit"
	browser := client.ActingAs(&staff).Client.From(edit)
	page := browser.Get(edit).AssertOK()
	input := halogentest.ReadFormPage(t, page).Submitted()
	input["page"] = []models.PageBlock{
		{Type: models.PageBlockText, Data: models.TextBlock{Content: "Sound for every room."}},
		{Type: models.PageBlockBanner, Data: models.BannerBlock{}},
	}

	halogentest.ResourceAt("/admin/categories").
		SubmittedFrom(t, page).
		Update(t, browser, category.ID, input).
		AssertInvalid("page.1.data.heading")
}

//#endregion forms/builder/6
