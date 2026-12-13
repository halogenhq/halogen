// Package tests holds the support of the Go edition's page "Test tenant
// isolation" (docs/go/testing/tenancy.md), which a store's panel's tests
// call.
package tests

//#region testing/tenancy/1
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

//#endregion testing/tenancy/1
