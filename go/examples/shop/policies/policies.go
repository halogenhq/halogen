// Package policies says what each member of the shop's team may do: the
// whole team enters the admin panel, reads the catalog and the store's
// settings, looks after the customers and takes and ships their orders, and
// an admin alone changes the catalog and the settings, deletes a customer or
// an order, and restores a customer from the trash or deletes one for good.
package policies

//#region getting-started/tutorial/set-up-8
import (
	"context"

	"go.laravel.com/auth"

	"shop/models"
)

// ViewPanel lets the whole team into the admin panel.
func ViewPanel() auth.Ability[models.User] {
	return everyone
}

func everyone(context.Context, *models.User) error {
	return nil
}

//#endregion getting-started/tutorial/set-up-8

// ViewProduct lets the whole team read a product.
func ViewProduct(*models.Product) auth.Ability[models.User] {
	return everyone
}

//#region infolists/entry-basics/9

// ViewProductCost lets an admin see what the shop pays for its products.
func ViewProductCost() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

//#endregion infolists/entry-basics/9

//#region resources/drafts-and-publishing/ability

// PublishProduct lets an admin put a product on sale.
func PublishProduct() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

//#endregion resources/drafts-and-publishing/ability

//#region getting-started/tutorial/roles-2

// ViewAnyProducts lets the whole team list the products.
func ViewAnyProducts() auth.Ability[models.User] {
	return everyone
}

// CreateProduct lets an admin add a product.
func CreateProduct() auth.Ability[models.User] {
	return keepsCatalog
}

// UpdateProduct lets an admin change a product.
func UpdateProduct(*models.Product) auth.Ability[models.User] {
	return keepsCatalog
}

// DeleteProduct lets an admin delete a product.
func DeleteProduct(*models.Product) auth.Ability[models.User] {
	return keepsCatalog
}

//#endregion getting-started/tutorial/roles-2

//#region resources/soft-deletes/trashed-filter-3

// RestoreProduct lets an admin return a product to the catalog.
func RestoreProduct(*models.Product) auth.Ability[models.User] {
	return keepsCatalog
}

// ForceDeleteProduct lets an admin permanently remove a deleted product.
func ForceDeleteProduct(*models.Product) auth.Ability[models.User] {
	return keepsCatalog
}

//#endregion resources/soft-deletes/trashed-filter-3

//#region getting-started/tutorial/roles-1

func keepsCatalog(_ context.Context, user *models.User) error {
	if user.Role == models.RoleAdmin {
		return nil
	}

	return auth.Deny("Only an admin changes the catalog.")
}

// ViewAnyCategories lets the whole team list the categories.
func ViewAnyCategories() auth.Ability[models.User] {
	return everyone
}

// CreateCategory lets an admin add a category.
func CreateCategory() auth.Ability[models.User] {
	return keepsCatalog
}

// UpdateCategory lets an admin change a category.
func UpdateCategory(*models.Category) auth.Ability[models.User] {
	return keepsCatalog
}

// DeleteCategory lets an admin delete a category.
func DeleteCategory(*models.Category) auth.Ability[models.User] {
	return keepsCatalog
}

//#endregion getting-started/tutorial/roles-1

//#region tables/reordering/2

// ReorderCategories lets admins arrange the store's menu.
func ReorderCategories() auth.Ability[models.User] {
	return keepsCatalog
}

//#endregion tables/reordering/2

// ViewAnyTags lets the whole team list the tags.
func ViewAnyTags() auth.Ability[models.User] {
	return everyone
}

// CreateTag lets an admin add a tag.
func CreateTag() auth.Ability[models.User] {
	return keepsCatalog
}

// UpdateTag lets an admin change a tag.
func UpdateTag(*models.Tag) auth.Ability[models.User] {
	return keepsCatalog
}

// DeleteTag lets an admin delete a tag.
func DeleteTag(*models.Tag) auth.Ability[models.User] {
	return keepsCatalog
}

//#region resources/soft-deletes/2

//#region getting-started/tutorial-orders/customers-2

// ViewAnyCustomers lets the whole team list the customers.
func ViewAnyCustomers() auth.Ability[models.User] {
	return everyone
}

// CreateCustomer lets the whole team add a customer.
func CreateCustomer() auth.Ability[models.User] {
	return everyone
}

// UpdateCustomer lets the whole team change a customer.
func UpdateCustomer(*models.Customer) auth.Ability[models.User] {
	return everyone
}

// DeleteCustomer lets an admin delete a customer.
func DeleteCustomer(*models.Customer) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role == models.RoleAdmin {
			return nil
		}

		return auth.Deny("Only an admin deletes a customer.")
	}
}

//#endregion getting-started/tutorial-orders/customers-2

// RestoreCustomer lets an admin take a customer out of the trash.
func RestoreCustomer(*models.Customer) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role == models.RoleAdmin {
			return nil
		}

		return auth.Deny("Only an admin restores a customer.")
	}
}

// ForceDeleteCustomer lets an admin delete a customer for good.
func ForceDeleteCustomer(*models.Customer) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role == models.RoleAdmin {
			return nil
		}

		return auth.Deny("Only an admin deletes a customer for good.")
	}
}

//#endregion resources/soft-deletes/2

//#region tables/saved-views/4

// ShareOrderViews lets admins share their order queues with the team.
func ShareOrderViews() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

//#endregion tables/saved-views/4

//#region getting-started/tutorial-orders/3

// ViewAnyOrders lets the whole team list the orders.
func ViewAnyOrders() auth.Ability[models.User] {
	return everyone
}

// CreateOrder lets the whole team take an order.
func CreateOrder() auth.Ability[models.User] {
	return everyone
}

// UpdateOrder lets the whole team change an order.
func UpdateOrder(*models.Order) auth.Ability[models.User] {
	return everyone
}

// DeleteOrder lets an admin delete an order.
func DeleteOrder(*models.Order) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role == models.RoleAdmin {
			return nil
		}

		return auth.Deny("Only an admin deletes an order.")
	}
}

//#endregion getting-started/tutorial-orders/3

//#region getting-started/tutorial-actions/1

// ShipOrder lets the whole team hand an order to the carrier, once it has
// been paid for or packed.
func ShipOrder(order *models.Order) auth.Ability[models.User] {
	return func(context.Context, *models.User) error {
		if order.Status.IsOpen() {
			return nil
		}

		return auth.Deny("Only a pending or processing order ships.")
	}
}

//#endregion getting-started/tutorial-actions/1

//#region getting-started/tutorial-orders/view-page-3

// ViewAnyOrderItems lets the whole team list the orders' lines.
func ViewAnyOrderItems() auth.Ability[models.User] {
	return everyone
}

// CreateOrderItem lets the whole team add a line to an order.
func CreateOrderItem() auth.Ability[models.User] {
	return everyone
}

// UpdateOrderItem lets the whole team change an order's line.
func UpdateOrderItem(*models.OrderItem) auth.Ability[models.User] {
	return everyone
}

// DeleteOrderItem lets the whole team delete an order's line.
func DeleteOrderItem(*models.OrderItem) auth.Ability[models.User] {
	return everyone
}

//#endregion getting-started/tutorial-orders/view-page-3

// UpdateSettings lets an admin change the store's settings, which the whole
// team reads.
func UpdateSettings() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role == models.RoleAdmin {
			return nil
		}

		return auth.Deny("Only an admin changes the store's settings.")
	}
}
