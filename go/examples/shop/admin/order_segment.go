package admin

import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

func orderSegment(o *models.Order) *table.QueryBuilder {
	return table.NewQueryBuilder().Label("Segment").Constraints(
		table.NewTextConstraint(&o.ShippingCountry).Label("Ships to"),
		table.NewSelectConstraint(&o.Status).EnumOptions(models.OrderStatuses...),
		table.NewNumberConstraint(&o.Total),
		table.NewDateConstraint(&o.PlacedAt).Label("Placed"),
		table.NewDateConstraint(&o.ShippedAt).Label("Shipped"),
		table.NewBooleanConstraint(&o.GiftWrap),
		table.NewRelationshipConstraint(&o.Items),
	)
}
