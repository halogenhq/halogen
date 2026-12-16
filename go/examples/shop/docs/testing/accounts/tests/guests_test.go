package tests

//#region testing/accounts/2
import (
	"testing"

	"shop/tests"
)

func TestAGuestIsSentToTheLogin(t *testing.T) {
	tests.New(t).WithoutRedirects().Get("/admin/orders").AssertRedirect("/admin/login")
}

//#endregion testing/accounts/2
