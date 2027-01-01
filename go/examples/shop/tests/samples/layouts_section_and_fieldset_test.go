package samples

import (
	"context"
	"fmt"
	"testing"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/numeric"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	shop "shop/admin"
	"shop/database/factories"
	section "shop/docs/forms/sections/admin"
	"shop/models"
	"shop/policies"
)

func TestEachSectionFormBoots(t *testing.T) {
	halogentest.AssertResourceBoots(t, section.Customers())
	for name, build := range map[string]func(c *models.Customer) *form.Form{
		"aside": section.AsideForm, "compact": section.CompactForm,
		"secondary": section.SecondaryForm, "collapsible": section.CollapsibleForm, "collapsed": section.CollapsedForm,
		"fieldset": section.FieldsetForm, "borderless": section.BorderlessForm,
	} {
		t.Run(name, func(t *testing.T) {
			halogentest.AssertResourceBoots(t, panels.NewResource[models.Customer]().Policy(allowed[models.Customer]()).Form(build).
				Table(func(c *models.Customer) *table.Table { return table.New(table.NewTextColumn(&c.Name)) }))
		})
	}
}

// plainOrders is the orders with their policies, for a sample's form.
func plainOrders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Table(func(o *models.Order) *table.Table { return table.New(table.NewTextColumn(&o.Number)) })
}

// An order of a customer, whose edit page the staff opened, and the save that its form sends.
type openOrder struct {
	*laraveltest.Client
	browser *webtest.Client
	order   models.Order
	page    *halogentest.FormPage
	version schema.RecordVersion
	// save sends the form over version, or over any for none.
	save func(input map[string]any, version schema.RecordVersion) *webtest.Response
}

func (o openOrder) customer() models.Customer {
	return o.Find[models.Customer](o.order.CustomerID)
}

func openAnOrder(t *testing.T, orders *halogen.Resource[models.Order, models.User], customers *halogen.Resource[models.Customer, models.User]) openOrder {
	t.Helper()
	client := serve(t, orders.Form(section.OrderCustomerForm), customers)
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order)
	edit := "/admin/orders/" + order.Number + "/edit"
	browser := client.ActingAs(&staff).Client.From(edit)
	page := browser.Get(edit).AssertOK()
	saves := halogentest.ResourceAt("/admin/orders").SubmittedFrom(t, page)

	return openOrder{client, browser, order, halogentest.ReadFormPage(t, page), page.Prop[schema.RecordVersion]("record.$version"), func(input map[string]any, version schema.RecordVersion) *webtest.Response {
		return saves.AtVersion(version).Update(t, browser, order.Number, input)
	}}
}

func TestAnOrdersSaveWritesItsCustomerToo(t *testing.T) {
	open := openAnOrder(t, plainOrders(), shop.Customers())
	before := open.customer()
	taken := open.Create(factories.Customer)

	input := open.page.Submitted()
	customer := input["customer"].(map[string]any)
	if customer["email"] != before.Email {
		t.Fatalf("the form starts with %v, not the email %s", customer, before.Email)
	}
	for _, email := range []string{"", "not an email", taken.Email} {
		customer["email"] = email
		open.save(input, "").AssertInvalid("customer.email")
	}
	if after := open.customer(); after.Email != before.Email {
		t.Fatalf("a save that failed wrote the email %s", after.Email)
	}

	// The customer's own email isn't taken.
	customer["email"], customer["phone"] = before.Email, "+1 555 0100"
	open.save(input, "").AssertValid()
	after := open.customer()
	if after.Email != before.Email || after.Phone == nil || *after.Phone != "+1 555 0100" || after.Country != before.Country {
		t.Errorf("the customer is %+v", after)
	}
	if order := open.Find[models.Order](open.order.ID); order.CustomerID != before.ID {
		t.Errorf("the order moved to the customer %d", order.CustomerID)
	}
}

func TestACreateMakesTheCustomerBeforeTheirOrder(t *testing.T) {
	client := serve(t, plainOrders().Form(section.OrderCustomerForm), shop.Customers())
	staff := client.Create(factories.User.State(factories.Staff))
	browser := client.ActingAs(&staff).Client.From("/admin/orders/create")
	orders := halogentest.ResourceAt("/admin/orders").SubmittedFrom(t, browser.Get("/admin/orders/create").AssertOK())
	input := map[string]any{"number": "40500", "customer": map[string]any{"name": "Ada", "email": "ada@example.com"}}

	orders.Store(t, browser, map[string]any{"number": "40500"}).AssertInvalid("customer.name", "customer.email")
	client.AssertDatabaseMissing("orders", db.Values{"number": "40500"})

	orders.Store(t, browser, input).AssertValid()
	ada, err := model.Query[models.Customer]().WhereEq("email", "ada@example.com").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	client.AssertDatabaseHas("orders", db.Values{"number": "40500", "customer_id": ada.ID})
}

func denies(*models.Customer) auth.Ability[models.User] {
	return func(context.Context, *models.User) error { return auth.Deny("Not this customer.") }
}

func customersFor(view, update func(*models.Customer) auth.Ability[models.User], create func() auth.Ability[models.User]) *halogen.Resource[models.Customer, models.User] {
	return shop.Customers().Policy(halogen.Policy[models.Customer, models.User]{
		ViewAny: policies.ViewAnyCustomers, View: view, Create: create, Update: update, Delete: policies.DeleteCustomer,
	})
}

func TestAUserWhoMayNotUpdateTheCustomerSeesThemReadOnlyAndStillSavesTheOrder(t *testing.T) {
	open := openAnOrder(t, plainOrders(), customersFor(policies.UpdateCustomer, denies, policies.CreateCustomer))
	before := open.customer()
	open.page.AssertFormFieldReadOnly("customer.email")

	input := open.page.Submitted()
	input["number"] = "40501"
	input["customer"].(map[string]any)["email"] = "someone@example.com"
	open.save(input, "").AssertValid()
	if order := open.Find[models.Order](open.order.ID); order.Number != "40501" {
		t.Errorf("the order's number is %s", order.Number)
	}
	if after := open.customer(); after.Email != before.Email {
		t.Errorf("the customer's email is %s", after.Email)
	}
}

func TestAUserWhoMayNotViewTheCustomerDoesntSeeThem(t *testing.T) {
	open := openAnOrder(t, plainOrders(), customersFor(denies, denies, policies.CreateCustomer))
	open.page.AssertFormFieldExists("number").AssertFormFieldDoesNotExist("customer")
	open.browser.Get("/admin/orders/" + open.order.Number + "/edit").AssertPropMissing("record.customer")
	open.save(map[string]any{"number": "40502"}, "").AssertValid()

	// Every order has a customer, so a user who may make none can't make an order either.
	nobody := func() auth.Ability[models.User] { return denies(nil) }
	client := serve(t, plainOrders().Form(section.OrderCustomerForm), customersFor(policies.UpdateCustomer, policies.UpdateCustomer, nobody))
	staff := client.Create(factories.User.State(factories.Staff))
	browser := client.ActingAs(&staff)
	browser.Get("/admin/orders/create").AssertForbidden()
	browser.PostJSON("/admin/orders", map[string]any{"number": "40503"}).AssertForbidden()
}

func TestTheFieldsOfACustomerInTheTrashAreLeftOut(t *testing.T) {
	policy := allowed[models.Customer]()
	policy.Restore, policy.ForceDelete = policy.Update, policy.Update
	customers := shop.Customers().Policy(policy).
		SoftDeletes(func(c *models.Customer) **time.Time { return &c.DeletedAt })
	open := openAnOrder(t, plainOrders(), customers)
	input := open.page.Submitted()
	before := open.customer()
	if err := model.Update(open.Context(), &before, db.Values{"deleted_at": time.Now().UTC()}); err != nil {
		t.Fatal(err)
	}

	edit := open.browser.Get("/admin/orders/" + open.order.Number + "/edit").AssertOK().AssertPropMissing("record.customer")
	halogentest.ReadFormPage(t, edit).AssertFormFieldExists("number").AssertFormFieldDoesNotExist("customer")
	input["number"] = "40504"
	input["customer"].(map[string]any)["email"] = "someone@example.com"
	open.save(input, "").AssertValid()
	open.AssertDatabaseMissing("customers", db.Values{"email": "someone@example.com"})
	open.AssertDatabaseHas("orders", db.Values{"id": open.order.ID, "number": "40504", "customer_id": before.ID})
}

func TestASaveOverACustomerWhomTheOrderNoLongerHasWritesNeither(t *testing.T) {
	// The page's version holds the customer, and the values name them where a save runs over any.
	for name, versioned := range map[string]bool{"over the page's version": true, "over any version": false} {
		t.Run(name, func(t *testing.T) {
			open := openAnOrder(t, plainOrders(), shop.Customers())
			other := open.Create(factories.Customer)
			if _, err := db.Table("orders").Where("id", "=", open.order.ID).Update(open.Context(), db.Values{"customer_id": other.ID}); err != nil {
				t.Fatal(err)
			}
			input := open.page.Submitted()
			input["customer"].(map[string]any)["email"] = "someone@example.com"
			var version schema.RecordVersion
			if versioned {
				version = open.version
			}
			open.save(input, version).AssertFlash("conflict.theirs.customer.id", other.ID)
			open.AssertDatabaseMissing("customers", db.Values{"email": "someone@example.com"})
		})
	}
}

// A buyer is a customer with the one order that a has_one relates.
type buyer struct {
	ID        int64     `json:"id"`
	Name      string    `json:"name"`
	Purchase  *purchase `json:"purchase,omitzero" model:"has_one,foreign_key=customer_id"`
	UpdatedAt time.Time `json:"updated_at"`
}

type purchase struct {
	ID              int64           `json:"id"`
	CustomerID      int64           `json:"customer_id"`
	Number          string          `json:"number"`
	Total           numeric.Decimal `json:"total"`
	ShippingCountry string          `json:"shipping_country"`
	PlacedAt        time.Time       `json:"placed_at"`
	CreatedAt       time.Time       `json:"created_at"`
	UpdatedAt       time.Time       `json:"updated_at"`
}

func (buyer) TableName() string { return "customers" }

func (purchase) TableName() string { return "orders" }

func allowed[M any]() halogen.Policy[M, models.User] {
	each := func(*M) auth.Ability[models.User] { return policies.ViewAnyCustomers() }

	return halogen.Policy[M, models.User]{ViewAny: policies.ViewAnyCustomers, Create: policies.ViewAnyCustomers, Update: each, Delete: each}
}

func TestAHasOnesRecordIsMadeOnceAndUpdatedAfter(t *testing.T) {
	buyers := panels.NewResource[buyer]().Policy(allowed[buyer]()).
		WithoutCreatePage().
		Form(func(b *buyer) *form.Form {
			return form.New(form.NewTextInput(&b.Name).Required(), form.NewFieldset("Purchase").Relationship(&b.Purchase, func(p *purchase) []form.Component {
				return []form.Component{form.NewTextInput(&p.Number).Required().Unique()}
			}))
		}).
		Table(func(b *buyer) *table.Table { return table.New(table.NewTextColumn(&b.Name)) })
	purchases := panels.NewResource[purchase]().Policy(allowed[purchase]()).
		Table(func(p *purchase) *table.Table { return table.New(table.NewTextColumn(&p.Number)) })
	client := serve(t, buyers, purchases)
	staff := client.Create(factories.User.State(factories.Staff))
	customer := client.Create(factories.Customer)
	edit := fmt.Sprintf("/admin/buyers/%d/edit", customer.ID)
	browser := client.ActingAs(&staff).Client.From(edit)
	orders := func() []models.Order {
		found, err := model.Query[models.Order]().WhereEq("customer_id", customer.ID).Get(client.Context())
		if err != nil {
			t.Fatal(err)
		}
		return found
	}

	for _, number := range []string{"40600", "40601"} {
		page := browser.Get(edit).AssertOK()
		input := halogentest.ReadFormPage(t, page).Submitted()
		input["purchase"].(map[string]any)["number"] = number
		halogentest.ResourceAt("/admin/buyers").SubmittedFrom(t, page).Update(t, browser, customer.ID, input).AssertValid()
		if found := orders(); len(found) != 1 || found[0].Number != number {
			t.Fatalf("the customer's orders are %+v, want the one %s", found, number)
		}
	}
}
