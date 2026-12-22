// Package admin holds the phone orders manager of the page "Managing
// Relationships" (docs/resources/managing-relationships.md), which associates an
// order with the teammate who took it.
package admin

//#region resources/managing-relationships/associate
import (
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// Teammate is a member of the team, with the orders they took by phone.
type Teammate struct {
	model.Model

	ID   int64  `json:"id"`
	Name string `json:"name"`

	PhoneOrders []models.Order `json:"phone_orders,omitzero" model:"has_many,foreign_key=user_id"`
}

// TableName returns the table that holds the team.
func (Teammate) TableName() string { return "users" }

// PhoneOrdersManager hands an order to the teammate who took it.
func PhoneOrdersManager() *halogen.RelationManager[Teammate, models.Order, models.User] {
	return panels.NewRelationManager(func(t *Teammate) *[]models.Order { return &t.PhoneOrders }).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&o.Number).Searchable(),
				table.NewTextColumn(&o.Total).Money("USD"),
			)
		}).
		HeaderActions(action.NewAssociateAction()).
		RecordActions(action.NewDissociateAction()).
		ToolbarActions(action.NewDissociateBulkAction())
}

//#endregion resources/managing-relationships/associate
