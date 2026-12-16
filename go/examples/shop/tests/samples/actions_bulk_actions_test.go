package samples

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/mail"
	"go.laravel.com/mailtest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/admin"
	"shop/database/factories"
	bulk "shop/docs/actions/bulk-actions/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func withSelection(_ testing.TB, options *laravel.Options) {
	products := admin.Products().ToolbarActions(action.NewBulkAction(bulk.PutOnSale{})).
		RecordActions(action.NewRecordAction(bulk.CopyCategoryToSelected{}))
	customers := admin.Customers().ToolbarActions(action.NewBulkCollectionAction(bulk.EmailCustomers{}))
	panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).DatabaseNotifications(admin.Notifications).
		Resources(admin.Orders(), customers, admin.OrderItems(), products, admin.Categories(), admin.Tags())
	options.Packages = []laravel.Package{react.New(), admin.Notifications, panel}
}

func TestShippingSkipsClosedOrders(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	open := client.Create(factories.Order)
	closed := client.Create(factories.Order, func(o *models.Order) { o.Status = models.OrderStatusCancelled })
	const list = "/admin/orders"
	page := halogentest.CallBulkAction(client.ActingAs(&staff).Client.From(list), list, "mark-selected-as-shipped", []any{closed.Number, open.Number}, nil)
	halogentest.AssertNotification(t, page, halogen.NewNotification("Mark as shipped: done for 1, skipped 1.").
		Body(closed.Number+" skipped: Only a pending or processing order ships.").
		Status(schema.StatusWarning))
}

func TestSaleRollsBackButCopyingUsesTheSelectedSlugs(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withSelection))
	manager := client.Create(factories.User)
	active := client.Create(factories.Product, func(p *models.Product) { p.Status = models.ProductStatusActive })
	draft := client.Create(factories.Product)
	const list = "/admin/products"
	browser := client.ActingAs(&manager).Client.From(list)
	page := halogentest.CallBulkAction(browser, list, "put-on-sale", []any{active.Slug, draft.Slug}, bulk.Discount{Percent: 20})
	halogentest.AssertNotification(t, page, halogen.NewNotification("Put on sale: done for 0, skipped 2.").
		Body(active.Name+" not attempted: "+draft.Name+" isn't in the store. "+draft.Name+" failed: "+draft.Name+" isn't in the store.").
		Status(schema.StatusDanger))
	saved, err := model.Find[models.Product](client.Context(), active.ID)
	if err != nil || saved.SalePrice != nil {
		t.Fatalf("sale price %v, error %v", saved.SalePrice, err)
	}
	copied := halogentest.CallAction(browser.From(list), list+"/"+active.Slug, "copy-category-to-selected", bulk.Selection{Products: []string{active.Slug, draft.Slug}})
	halogentest.AssertNotified(t, copied, schema.StatusSuccess, "Products recategorized: 1.")
	other, err := model.Find[models.Product](client.Context(), draft.ID)
	if err != nil || other.CategoryID != active.CategoryID {
		t.Fatalf("category %d, error %v", other.CategoryID, err)
	}
}

func TestCustomersReceiveOneMessage(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withSelection))
	staff := client.Create(factories.User.State(factories.Staff))
	a, b := client.Create(factories.Customer), client.Create(factories.Customer)
	messages := mailtest.New(client)
	const list = "/admin/customers"
	page := halogentest.CallBulkAction(client.ActingAs(&staff).Client.From(list), list, "email-customers", []any{a.ID, b.ID}, bulk.Message{Subject: "Your order", Text: "Pickup starts at noon."})
	halogentest.AssertNotified(t, page, schema.StatusSuccess, "Customers queued for delivery: 2.")
	messages.AssertQueuedTimes[mail.Message](1)
	messages.AssertQueued(func(_ mail.Message, email mail.QueuedEmail) bool {
		return email.HasTo(staff.Email) && len(email.BCC) == 2 && email.HasBCC(a.Email) && email.HasBCC(b.Email)
	})
}
