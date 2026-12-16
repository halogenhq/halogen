// Package tests holds the test of the Go edition's page "Content components"
// (docs/go/layouts/content.md).
package tests

//#region layouts/content/13
import (
	"testing"

	"shop/database/factories"
	"shop/tests"
)

func TestAnOrderFormOpens(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order)

	client.ActingAs(&staff).Get("/admin/orders/" + order.Number + "/edit").AssertOK()
}

//#endregion layouts/content/13
