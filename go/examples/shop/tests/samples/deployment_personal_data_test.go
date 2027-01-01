package samples

import (
	"testing"

	"go.laravel.com/db"

	"shop/database/factories"
	"shop/docs/test-and-deploy/personal-data/erase"
	"shop/tests"
)

func TestAUserGoesWithWhatThePanelKeepsAboutThem(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)
	if err := erase.Erase(client.Context(), &user); err != nil {
		t.Fatal(err)
	}
	client.AssertDatabaseMissing("users", db.Values{"id": user.ID})
}
