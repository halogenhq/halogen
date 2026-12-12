package admin

//#region tables/query-builder/1
import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

func orderSegment(o *models.Order) *table.QueryBuilder {
	var statuses []schema.SelectOption
	for _, status := range models.OrderStatuses {
		statuses = append(statuses, form.Option(string(status), status.Label()))
	}
	return table.NewQueryBuilder().Label("Segment").Constraints(
		table.NewTextConstraint(&o.ShippingCountry).Label("Ships to"),
		table.NewSelectConstraint(&o.Status).Options(statuses...),
		table.NewDateConstraint(&o.PlacedAt).Label("Placed"),
		table.NewDateConstraint(&o.ShippedAt).Label("Shipped"),
		table.NewBooleanConstraint(&o.GiftWrap),
		table.NewRelationshipConstraint(&o.Items),
	)
}

//#endregion tables/query-builder/1
