package tests

//#region tables/tree/test
import (
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
)

func TestAnAdminMovesCoffeeBeforeHeadphones(t *testing.T) {
	client := New(t)
	admin := client.Create(factories.User)
	audio, headphones := categoryNamed(t, client, "Audio"), categoryNamed(t, client, "Headphones")
	coffee := categoryNamed(t, client, "Coffee")
	browser := client.ActingAs(&admin).Client.From("/admin/categories").WithoutRedirects()

	halogentest.Move(browser, "/admin/categories", coffee.ID, audio.ID, headphones.ID).AssertFound()

	client.AssertDatabaseHas("categories", db.Values{"id": coffee.ID, "parent_id": audio.ID, "position": 1})
}

func categoryNamed(t *testing.T, client *laraveltest.Client, name string) models.Category {
	t.Helper()
	category, err := model.Query[models.Category]().WhereEq("name", name).First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	return category
}

//#endregion tables/tree/test
