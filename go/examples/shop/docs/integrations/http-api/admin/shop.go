package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/admin"
	"shop/models"
	"shop/policies"
)

// Resource is a resource of the records M in this package's panels.
type Resource[M any] = halogen.Resource[M, models.User]

type (
	// MarkAsShipped is Shop's own.
	MarkAsShipped = admin.MarkAsShipped
	// MarkSelectedAsShipped is Shop's own.
	MarkSelectedAsShipped = admin.MarkSelectedAsShipped
)

var (
	// AccessTokens is Shop's own.
	AccessTokens = admin.AccessTokens
	// Orders are Shop's own.
	Orders = admin.Orders
	// Customers are Shop's own.
	Customers = admin.Customers
	// OrderItems are Shop's own.
	OrderItems = admin.OrderItems
	// Categories are Shop's own.
	Categories = admin.Categories
	// Tags are Shop's own.
	Tags = admin.Tags
	// Notifications are Shop's own.
	Notifications = admin.Notifications
)

// Products are the products without a translatable field, which a panel boots
// without content locales.
func Products() *Resource[models.Product] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			View:    policies.ViewProduct,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).Required(),
				form.NewTextInput(&p.Slug).Required().Unique(),
				form.NewTextInput(&p.SKU).Required().Unique(),
				form.NewTextInput(&p.Price).Required().MinValue(0),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name), table.NewTextColumn(&p.Price))
		})
}
