package samples

import (
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	shop "shop/admin"
	"shop/database/factories"
	columns "shop/docs/tables/relationship-columns/admin"
	"shop/models"
	"shop/policies"
)

func TestACountWithAConditionLeavesOutTheOtherOrdersAndSorts(t *testing.T) {
	client := client(t, completeOrders(halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
		Resources(shop.Customers().Table(columns.OpenOrdersTable), shop.Orders())))
	admin := client.Create(factories.User)
	busy := client.Create(factories.Customer)
	quiet := client.Create(factories.Customer)
	for _, status := range []models.OrderStatus{
		models.OrderStatusPending, models.OrderStatusPending, models.OrderStatusPending, models.OrderStatusPending,
		models.OrderStatusProcessing, models.OrderStatusDelivered, models.OrderStatusCancelled,
	} {
		client.Create(factories.Order, func(o *models.Order) { o.CustomerID, o.Status = busy.ID, status })
	}
	client.Create(factories.Order, func(o *models.Order) { o.CustomerID, o.Status = quiet.ID, models.OrderStatusShipped })

	type row struct {
		ID    int64 `json:"id"`
		Count int64 `json:"open_orders_count"`
	}
	for _, sort := range []string{"-open_orders_count", "open_orders_count"} {
		rows := client.ActingAs(&admin).Get("/admin/customers?per_page=100&sort=" + sort).AssertOK().Prop[[]row]("records.data")
		counts := map[int64]int64{}
		for _, r := range rows {
			counts[r.ID] = r.Count
		}
		if counts[busy.ID] != 5 || counts[quiet.ID] != 0 {
			t.Errorf("sorted by %s, the busy customer has %d open orders and the quiet one %d", sort, counts[busy.ID], counts[quiet.ID])
		}
		most := rows[0]
		if sort == "open_orders_count" {
			most = rows[len(rows)-1]
		}
		if most.ID != busy.ID {
			t.Errorf("sorted by %s, customer %d has the most open orders", sort, most.ID)
		}
	}
}
