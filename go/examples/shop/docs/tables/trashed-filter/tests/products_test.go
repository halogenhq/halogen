package tests

//#region tables/trashed-filter/4
import (
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
)

func TestTheTrashListsOnlyDeletedProducts(t *testing.T) {
	client := New(t)
	admin := client.Create(factories.User)
	deleted := client.Create(factories.Product, func(p *models.Product) { p.Name = "Studio stand" })
	kept := client.Create(factories.Product, func(p *models.Product) { p.Name = "Studio lamp" })
	browser := client.ActingAs(&admin).Client
	const list = "/admin/products"
	halogentest.CallAction(browser, list+"/"+deleted.Slug, "delete", nil).AssertRedirect(list)
	client.AssertDatabaseHas("products", db.Values{"id": deleted.ID})

	trash := browser.Get(list + "?filter[trashed]=0").AssertOK()
	halogentest.AssertCanSeeTableRecords(t, trash, deleted.Slug)
	halogentest.AssertCanNotSeeTableRecords(t, trash, kept.Slug)
	halogentest.AssertRecordActionVisible(t, trash, deleted.Slug, "restore")
	halogentest.AssertRecordActionHidden(t, trash, deleted.Slug, "delete")
}

//#endregion tables/trashed-filter/4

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
	halogentest.AssertCanNotSeeTableRecords(t, writer.Get(active).AssertOK(), product.Slug)
	halogentest.AssertCanSeeTableRecords(t, writer.Get(active+"&filter[trashed]=1").AssertOK(), product.Slug)
	writer.PostJSON(restore, map[string]any{}).AssertRedirect(list)
	client.AssertDatabaseHas("products", db.Values{"id": product.ID, "deleted_at": nil})
	halogentest.AssertCanSeeTableRecords(t, writer.Get(active).AssertOK(), product.Slug)
	halogentest.CallAction(writer, record, "delete", nil).AssertRedirect(list)
	halogentest.CallAction(writer, record, "force-delete", nil).AssertRedirect(list)
	writer.Get(record + "/edit").AssertNotFound()
	client.AssertModelMissing(&product)
}
