package samples

import (
	"strconv"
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
	panel := halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).DatabaseNotifications(admin.Notifications).
		Resources(admin.Orders(), customers, admin.OrderItems(), products, admin.Categories(), admin.Tags())
	options.Packages = []laravel.Package{react.New(), admin.Notifications, panel}
}

func TestShippingSkipsClosedOrders(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	open := client.Create(factories.Order)
	closed := client.Create(factories.Order, func(o *models.Order) { o.Status = models.OrderStatusCancelled })
	const list = "/admin/orders"
	page := halogentest.CallBulkAction(client.ActingAs(&staff).Client.From(list), list, "mark-selected-as-shipped", []string{closed.Number, open.Number}, nil)
	halogentest.AssertOutcome(t, page, closed.Number, schema.OutcomeRejected)
	halogentest.AssertOutcome(t, page, open.Number, schema.OutcomeSucceeded)
}

func TestSaleRollsBackButCopyingUsesTheSelectedSlugs(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withSelection))
	manager := client.Create(factories.User)
	active := client.Create(factories.Product, func(p *models.Product) { p.Status = models.ProductStatusActive })
	draft := client.Create(factories.Product)
	const list = "/admin/products"
	browser := client.ActingAs(&manager).Client.From(list)
	keys := []string{active.Slug, draft.Slug}
	page := halogentest.CallBulkAction(browser, list, "put-on-sale", keys, bulk.Discount{Percent: 20})
	halogentest.AssertOutcome(t, page, active.Slug, schema.OutcomeNotAttempted)
	halogentest.AssertOutcome(t, page, draft.Slug, schema.OutcomeFailed)
	saved, err := model.Find[models.Product](client.Context(), active.ID)
	if err != nil || saved.SalePrice != nil {
		t.Fatalf("sale price %v, error %v", saved.SalePrice, err)
	}
	copied := halogentest.CallAction(browser.From(list), list+"/"+active.Slug, "copy-category-to-selected", bulk.Selection{Products: keys})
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
	keys := []string{strconv.FormatInt(a.ID, 10), strconv.FormatInt(b.ID, 10)}
	page := halogentest.CallBulkAction(client.ActingAs(&staff).Client.From(list), list, "email-customers", keys, bulk.Message{Subject: "Your order", Text: "Pickup starts at noon."})
	halogentest.AssertNotified(t, page, schema.StatusSuccess, "Customers queued for delivery: 2.")
	messages.AssertQueuedTimes[mail.Message](1)
	messages.AssertQueued(func(_ mail.Message, email mail.QueuedEmail) bool {
		return email.HasTo(staff.Email) && len(email.BCC) == 2 && email.HasBCC(a.Email) && email.HasBCC(b.Email)
	})
}
