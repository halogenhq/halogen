package samples

import (
	"context"
	"strconv"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/database/factories"
	"shop/docs/resources/soft-deletes/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestOnlyAnAdminRecoversOrErasesACustomer(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Resources(admin.Customers())
		options.Packages = []laravel.Package{panel}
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
	halogentest.ReadList(t, writer.Get(list+"?filter[trashed]=").AssertOK()).AssertCanNotSeeTableRecords(key)
	trash := writer.Get(list + "?filter[trashed]=0").AssertOK()
	halogentest.ReadList(t, trash).
		AssertCanSeeTableRecords(key).
		AssertRecordActionVisible(key, "restore")

	halogentest.CallAction(reader, record, "restore", nil).AssertForbidden()
	halogentest.CallAction(reader, record, "force-delete", nil).AssertForbidden()
	writer.PostJSON(restore, map[string]any{}).AssertRedirect(list)
	client.AssertDatabaseHas("customers", db.Values{"id": customer.ID, "deleted_at": nil})

	halogentest.CallAction(writer, record, "delete", nil).AssertRedirect(list)
	halogentest.CallAction(writer, record, "force-delete", nil).AssertRedirect(list)
	client.AssertModelMissing(&customer)
}

type discount struct {
	Discount int `json:"discount"`
}

func TestWhatLivesUnderACustomerInTheTrashOpensOnceTheyAreRestored(t *testing.T) {
	policy := allowed[models.Customer]()
	policy.View, policy.Restore, policy.ForceDelete = policy.Update, policy.Update, policy.Update
	page := panels.NewRecordPage[discount, models.Customer]("Discount").
		VisibleFor(policy.Update).
		Form(func(d *discount) *form.Form { return form.New(form.NewTextInput(&d.Discount).Required()) }).
		MountFunc(func(_ context.Context, _ *models.User, c *models.Customer) (*discount, error) {
			return &discount{Discount: c.Discount}, nil
		}).
		SubmitFunc(func(ctx context.Context, _ *models.User, c *models.Customer, given discount) (*halogen.Notification, error) {
			return nil, model.Update(ctx, c, db.Values{"discount": given.Discount})
		}).
		SubmitFor(policy.Update)
	customers := panels.NewResource[models.Customer]().Policy(policy).
		SoftDeletes(func(c *models.Customer) **time.Time { return &c.DeletedAt }).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		Form(func(c *models.Customer) *form.Form { return form.New(form.NewTextInput(&c.Name).Required()) }).
		Table(func(c *models.Customer) *table.Table { return table.New(table.NewTextColumn(&c.Name)) })
	orders := panels.NewResource[models.Order]().Policy(allowed[models.Order]()).
		ParentResource(customers, func(o *models.Order) **models.Customer { return &o.Customer }).
		GloballySearchableAttributes(func(o *models.Order) []any { return []any{&o.Number} }).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		ParentNavigationBadgeFunc(func(ctx context.Context, _ *models.User, c *models.Customer) (*schema.NavigationBadge, error) {
			return &schema.NavigationBadge{Label: "1"}, nil
		}).
		Form(func(o *models.Order) *form.Form { return form.New(form.NewTextInput(&o.Number).Required()) }).
		Table(func(o *models.Order) *table.Table { return table.New(table.NewTextColumn(&o.Number)) })
	customers.RecordSubNavigation(panels.NewSubNavigation[models.Customer]().View().Page(page).Resource(orders))
	client := serve(t, customers, orders)
	olivia := client.Create(factories.User)
	order := client.Create(factories.Order)
	customer := client.Find[models.Customer](order.CustomerID)
	browser := client.ActingAs(&olivia)
	base := "/admin/customers/" + strconv.FormatInt(customer.ID, 10)

	for _, step := range []struct {
		deletedAt any
		tabs      int
	}{{nil, 3}, {time.Now().UTC(), 1}, {nil, 3}} {
		if err := model.Update(client.Context(), &customer, db.Values{"deleted_at": step.deletedAt}); err != nil {
			t.Fatal(err)
		}
		isKept := step.deletedAt == nil
		browser.Get(base).AssertOK().AssertProp("record.name", customer.Name).AssertPropCount("subNavigation", step.tabs)
		for _, path := range []string{"/orders", "/orders/create", "/orders/" + order.Number + "/edit", "/discount"} {
			response := browser.Get(base + path)
			if isKept {
				response.AssertOK()
			} else {
				response.AssertNotFound()
			}
		}
		if found := browser.GetJSON("/admin/global-search?search=" + order.Number).AssertOK().Body; strings.Contains(found, "/orders/"+order.Number) != isKept {
			t.Errorf("deleted at %v, the search answers %s", step.deletedAt, found)
		}
		given := 5
		if !isKept {
			given = 90
		}
		submitted := browser.From(base+"/discount").WithHeader("If-Match", "*").PatchJSON(base+"/discount", map[string]any{"discount": given})
		if !isKept {
			submitted.AssertNotFound()
		}
		client.AssertDatabaseHas("customers", db.Values{"id": customer.ID, "discount": 5})
	}
}
