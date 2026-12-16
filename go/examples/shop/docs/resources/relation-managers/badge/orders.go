// Package admin holds the badge of the customers' orders manager of the Go
// edition's page "Relation managers" (docs/go/resources/relation-managers.md).
package admin

import (
	"context"
	"strconv"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region resources/relation-managers/8

// OrdersBadge counts the customer's orders on the manager's tab, and shows
// nothing for a customer without one.
func OrdersBadge(ctx context.Context, c *models.Customer) (*schema.NavigationBadge, error) {
	orders, err := model.Query[models.Order]().Where("customer_id", "=", c.ID).Count(ctx)
	if err != nil || orders == 0 {
		return nil, err
	}

	return &schema.NavigationBadge{Label: strconv.Itoa(orders)}, nil
}

//#endregion resources/relation-managers/8

// OrdersManager shows OrdersBadge on its tab.
func OrdersManager() *halogen.RelationManager[models.Customer, models.Order, models.User] {
	return panels.NewRelationManager(func(c *models.Customer) *[]models.Order { return &c.Orders }).
		BadgeFunc(OrdersBadge).
		Form(func(o *models.Order) *form.Form { return form.New(form.NewTextInput(&o.Number)) }).
		Table(func(o *models.Order) *table.Table { return table.New(table.NewTextColumn(&o.Number)) })
}

var panels = halogen.For[models.User]()
