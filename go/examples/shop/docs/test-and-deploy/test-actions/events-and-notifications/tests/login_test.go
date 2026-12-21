package tests

//#region test-and-deploy/test-actions/events-and-notifications-2
import (
	"testing"

	"go.laravel.com/eventtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestAWrongPasswordIsOnTheTrail(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))

	events := eventtest.New(client)
	client.PostJSON("/admin/login", map[string]any{"email": staff.Email, "password": "wrong"}).
		AssertUnprocessable()
	halogentest.AssertSecurityEvent(t, events, func(e halogen.LoginFailed) bool {
		return e.Login == staff.Email
	})
}

//#endregion test-and-deploy/test-actions/events-and-notifications-2
