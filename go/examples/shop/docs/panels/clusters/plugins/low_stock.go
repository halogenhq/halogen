// Package plugins holds a plugin whose resource the panel files in its
// cluster, of the Go edition's page "Group resources in a cluster"
// (docs/go/panels/clusters.md).
package plugins

//#region panels/clusters/4
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// LowStock lists the active products that run low, in the cluster that the
// panel gives it.
type LowStock struct {
	cluster *halogen.Cluster
}

// Cluster files the list in the panel's cluster c.
func (l *LowStock) Cluster(c *halogen.Cluster) *LowStock {
	l.cluster = c

	return l
}

func (*LowStock) ID() string { return "low-stock" }

func (*LowStock) Schema() int { return 1 }

func (l *LowStock) Register(panel *halogen.Panel[models.User]) {
	resource := halogen.For[models.User]().NewResource[models.Product]().
		Slug("low-stock").
		Policy(halogen.Policy[models.Product, models.User]{
			Owner:   "LowStockPolicy",
			ViewAny: policies.CreateProduct,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		WithoutCreatePage().
		WithoutEditPage().
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name), table.NewTextColumn(&p.Stock))
		})
	if l.cluster != nil {
		resource.Cluster(l.cluster)
	}
	panel.Resources(resource)
}

//#endregion panels/clusters/4
