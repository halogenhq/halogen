package admin

import (
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/accounts"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestAResetLeavesThePasswordAlone(t *testing.T) {
	client := tests.New(t)
	olivia := client.Create(factories.User, func(user *models.User) {
		user.HasEmailAuthentication = true
		user.Passkeys = new(db.NewJSON([]accounts.Passkey{{ID: "6c6170746f70", Name: "Work laptop"}}))
	})
	if err := ResetSecondFactors(client.Context(), &olivia); err != nil {
		t.Fatal(err)
	}
	if fresh := client.Find[models.User](olivia.ID); fresh.HasEmailAuthentication || fresh.Passkeys != nil {
		t.Errorf("the reset left %v and %v", fresh.HasEmailAuthentication, fresh.Passkeys)
	}
	client.Client.NewBrowser().WithoutRedirects().PostJSON("/admin/login", map[string]string{
		"email": olivia.Email, "password": "password",
	}).AssertRedirect("/admin")
}
