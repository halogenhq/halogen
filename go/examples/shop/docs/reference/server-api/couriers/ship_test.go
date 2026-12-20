package couriers

import (
	"net/http"
	"testing"

	"go.laravel.com/model"
	"go.laravel.com/web"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestACouriersReportShipsTheOrderOnce(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	staff := client.Create(factories.User)
	order, err := model.Query[models.Order]().WhereEq("status", models.OrderStatusPending).First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	if err := Ship(ctx, &staff, order.Number); err != nil {
		t.Fatal(err)
	}
	if shipped := client.Find[models.Order](order.ID); shipped.Status != models.OrderStatusShipped {
		t.Errorf("the order is %s", shipped.Status)
	}
	if err := Ship(ctx, &staff, order.Number); err == nil {
		t.Error("a shipped order shipped again")
	}
	if err := Ship(ctx, &staff, "none"); web.StatusOf(err) != http.StatusNotFound {
		t.Errorf("an unknown order answers %v", err)
	}
}
