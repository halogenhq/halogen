package samples

import (
	"testing"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"

	shop "shop/admin"
	"shop/database/factories"
	live "shop/docs/forms/expressions/live-fields/admin"
	"shop/models"
)

func TestTheCarrierFillsTheTrackingNumbersPrefix(t *testing.T) {
	client := serve(t, live.Orders().RecordActions(action.NewRecordAction(live.ShipWithCarrier{})), shop.Customers())
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order, func(o *models.Order) { o.Status = models.OrderStatusPending })
	browser := client.ActingAs(&staff).Client
	ship := "/admin/orders/" + order.Number + "/actions/ship-with-carrier"
	blank := map[string]any{"carrier": "", "tracking_number": ""}

	halogentest.ActionFormState(ship, blank).Set("carrier", "ups").Send(t, browser).AssertSet("tracking_number", "1Z")
	halogentest.ActionFormState(ship, blank).Set("carrier", "dhl").Send(t, browser).AssertNotSet("tracking_number")
}

func TestALinesProductFillsItsPriceAlone(t *testing.T) {
	client := serve(t, live.Orders().Form(live.ItemsForm), shop.OrderItems(), shop.Products(), shop.Categories(), shop.Tags())
	staff := client.Create(factories.User.State(factories.Staff))
	product := client.Create(factories.Product)
	line := map[string]any{"product_id": nil, "quantity": 1, "unit_price": ""}

	halogentest.ResourceAt("/admin/orders").
		FormState(map[string]any{"items": []any{line, line}}).
		Set("items.1.product_id", product.ID).
		Send(t, client.ActingAs(&staff).Client).
		AssertSet("items.1.unit_price", product.Price).
		AssertNotSet("items.0.unit_price")
}

func TestTheCustomersCountryFillsTheAddressesWithoutOne(t *testing.T) {
	customers := panels.NewResource[models.Customer]().Policy(allowed[models.Customer]()).
		Form(live.AddressesForm).
		Table(func(c *models.Customer) *table.Table { return table.New(table.NewTextColumn(&c.Name)) })
	client := serve(t, customers)
	staff := client.Create(factories.User.State(factories.Staff))
	addresses := []map[string]any{
		{"label": "Home", "street": "Unter den Linden 1", "city": "Berlin", "country": "Austria"},
		{"label": "Office", "street": "", "city": "", "country": ""},
	}

	halogentest.ResourceAt("/admin/customers").
		FormState(map[string]any{"addresses": addresses}).
		Set("country", "Germany").
		Send(t, client.ActingAs(&staff).Client).
		AssertSet("addresses.1.country", "Germany").
		AssertNotSet("addresses.0.country")
}
