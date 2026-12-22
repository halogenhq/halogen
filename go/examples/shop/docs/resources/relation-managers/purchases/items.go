// Package admin holds the customers' purchases manager of the page "Relation
// managers" (docs/resources/managing-relationships.md), which lists the items of
// a customer's orders through them.
package admin

import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region resources/relation-managers/customer-items

// ItemsManager lists what a customer bought, through their orders.
func ItemsManager() *halogen.RelationManager[models.Customer, models.OrderItem, models.User] {
	return panels.NewRelationManager(func(c *models.Customer) *[]models.OrderItem { return &c.Items }).
		Form(func(i *models.OrderItem) *form.Form {
			return form.New(form.NewTextInput(&i.Quantity).Required().MinValue(1))
		}).
		Table(func(i *models.OrderItem) *table.Table {
			return table.New(
				table.NewRelationshipTextColumn(&i.Product, "name").Label("Product").Searchable(),
				table.NewRelationshipTextColumn(&i.Order, "number").Label("Order").Prefix("#"),
				table.NewTextColumn(&i.Quantity).Numeric(0),
				table.NewTextColumn(&i.UnitPrice).Money("USD"),
			)
		}).
		RecordActions(action.NewViewAction())
}

//#endregion resources/relation-managers/customer-items

// AddingItemsManager creates an item in the order that its form names.
func AddingItemsManager() *halogen.RelationManager[models.Customer, models.OrderItem, models.User] {
	return ItemsManager().
		//#region resources/managing-relationships/create-through
		Form(func(i *models.OrderItem) *form.Form {
			return form.New(
				form.NewSelect(&i.OrderID).Relationship(&i.Order, "number").Required(),
				form.NewSelect(&i.ProductID).Relationship(&i.Product, "name").Required(),
				form.NewTextInput(&i.Quantity).Required().MinValue(1),
				form.NewTextInput(&i.UnitPrice).Required(),
			)
		}).
		HeaderActions(action.NewCreateAction()).
		CreateRecordFunc(func(ctx context.Context, i *models.OrderItem) (*models.OrderItem, error) {
			return i, model.Create(ctx, i)
		})
	//#endregion resources/managing-relationships/create-through
}

var panels = halogen.For[models.User]()
