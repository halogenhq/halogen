// Package tests holds the tests of the Go edition's page "Delete, trash and
// restore records" (docs/go/resources/soft-deletes.md).
package tests

import (
	"strconv"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/database/factories"
	"shop/docs/resources/soft-deletes/admin"
	"shop/policies"
	"shop/tests"
)

func TestOnlyAnAdminRecoversOrErasesACustomer(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		panel := halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).Resources(admin.Customers())
		options.Packages = []laravel.Package{react.New(), panel}
	}))
	olivia := client.Create(factories.User)
	sam := client.Create(factories.User.State(factories.Staff))
	customer := client.Create(factories.Customer)
	key := strconv.FormatInt(customer.ID, 10)
	const list = "/admin/customers"
	record := list + "/" + key
	writer := client.ActingAs(&olivia).Client.From(list)
	reader := client.ActingAs(&sam).Client.From(list)

	deleted := halogentest.CallAction(writer, record, "delete", nil).AssertRedirect(list)
	client.AssertDatabaseHas("customers", db.Values{"id": customer.ID})
	restore := halogentest.ToastActionURL(t, deleted, "restore")
	halogentest.AssertCanNotSeeTableRecords(t, writer.Get(list+"?filter[trashed]=").AssertOK(), key)
	trash := writer.Get(list + "?filter[trashed]=0").AssertOK()
	halogentest.AssertCanSeeTableRecords(t, trash, key)
	halogentest.AssertRecordActionVisible(t, trash, key, "restore")

	halogentest.CallAction(reader, record, "restore", nil).AssertForbidden()
	halogentest.CallAction(reader, record, "force-delete", nil).AssertForbidden()
	writer.PostJSON(restore, map[string]any{}).AssertRedirect(list)
	client.AssertDatabaseHas("customers", db.Values{"id": customer.ID, "deleted_at": nil})

	halogentest.CallAction(writer, record, "delete", nil).AssertRedirect(list)
	halogentest.CallAction(writer, record, "force-delete", nil).AssertRedirect(list)
	client.AssertModelMissing(&customer)
}
