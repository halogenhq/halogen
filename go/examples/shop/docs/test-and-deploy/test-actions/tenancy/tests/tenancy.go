// Package tests holds the examples for docs/testing/actions-and-accounts.md.
package tests

//#region test-and-deploy/test-actions/tenancy-1
import (
	"testing"

	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/halogentest"

	"shop/admin"
	"shop/models"
)

// AssertOrdersStayInTheirStore asserts that user, a member of own, reaches
// nothing of foreignOrder, an order of another store, in the shops panel.
func AssertOrdersStayInTheirStore[T any](t testing.TB, client *laraveltest.Client, user *models.User, own *T, foreignOrder *models.Order) {
	t.Helper()
	halogentest.AssertTenantIsolation(t, client, "shops", admin.Orders(), user, own, foreignOrder)
}

//#endregion test-and-deploy/test-actions/tenancy-1
