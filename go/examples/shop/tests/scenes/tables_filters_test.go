package scenes

import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

func orderFilter[F table.Filter](build func(o *models.Order) F) func() resource {
	return orderTable(func(o *models.Order) *table.Table {
		return table.New(table.NewTextColumn(&o.Number)).Filters(build(o))
	})
}

func productFilter[F table.Filter](build func(p *models.Product) F) func() resource {
	return productTable(func(p *models.Product) *table.Table {
		return table.New(table.NewTextColumn(&p.Name)).Filters(build(p))
	})
}

func customerFilter[F table.Filter](build func(c *models.Customer) F) func() resource {
	return customerTable(func(c *models.Customer) *table.Table {
		return table.New(table.NewTextColumn(&c.Name)).Filters(build(c))
	})
}

func ruled(constraint table.Constraint) *table.QueryBuilder {
	return table.NewQueryBuilder().Constraints(constraint)
}

// paged gives a table the page size of a scene that shows fewer records than a page holds by default.
func paged[M any](size int, build func(record *M) *table.Table) func(record *M) *table.Table {
	return func(record *M) *table.Table { return build(record).Paginated(size) }
}
