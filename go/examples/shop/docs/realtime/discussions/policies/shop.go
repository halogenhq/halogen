package policies

import (
	"go.laravel.com/auth"

	"shop/models"
	shop "shop/policies"
)

// The orders' abilities are Shop's own, as a reader's policies package
// holds them beside the discussions'.

func ViewAnyOrders() auth.Ability[models.User] { return shop.ViewAnyOrders() }

func CreateOrder() auth.Ability[models.User] { return shop.CreateOrder() }

func UpdateOrder(order *models.Order) auth.Ability[models.User] { return shop.UpdateOrder(order) }

func DeleteOrder(order *models.Order) auth.Ability[models.User] { return shop.DeleteOrder(order) }

func ShareOrderViews() auth.Ability[models.User] { return shop.ShareOrderViews() }
