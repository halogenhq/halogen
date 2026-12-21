package tests

//#region test-and-deploy/test-actions/accounts-2
import (
	"testing"

	"shop/tests"
)

func TestAGuestIsSentToTheLogin(t *testing.T) {
	tests.New(t).WithoutRedirects().Get("/admin/orders").AssertRedirect("/admin/login")
}

//#endregion test-and-deploy/test-actions/accounts-2
