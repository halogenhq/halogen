package tests

import (
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
)

func TestOnlyAdminsCanRecoverOrEraseAProduct(t *testing.T) {
	client := New(t)
	admin := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	product := client.Create(factories.Product, func(p *models.Product) { p.Name = "Studio stand" })
	const list = "/admin/products"
	record := list + "/" + product.Slug
	writer := client.ActingAs(&admin).Client.From(list)
	reader := client.ActingAs(&staff).Client.From(list)
	deleted := halogentest.CallAction(writer, record, "delete", nil).AssertRedirect(list)
	restore := halogentest.ToastActionURL(t, deleted, "restore")
	for _, name := range []string{"restore", "force-delete"} {
		halogentest.CallAction(reader, record, name, nil).AssertForbidden()
	}
	active := list + "?search=Studio+stand"
	halogentest.ReadList(t, writer.Get(active).AssertOK()).AssertCanNotSeeTableRecords(product.Slug)
	halogentest.ReadList(t, writer.Get(active+"&filter[deleted]=1").AssertOK()).AssertCanSeeTableRecords(product.Slug)
	writer.PostJSON(restore, map[string]any{}).AssertRedirect(list)
	client.AssertDatabaseHas("products", db.Values{"id": product.ID, "deleted_at": nil})
	halogentest.ReadList(t, writer.Get(active).AssertOK()).AssertCanSeeTableRecords(product.Slug)
	halogentest.CallAction(writer, record, "delete", nil).AssertRedirect(list)
	halogentest.CallAction(writer, record, "force-delete", nil).AssertRedirect(list)
	writer.Get(record + "/edit").AssertNotFound()
	client.AssertModelMissing(&product)
}
