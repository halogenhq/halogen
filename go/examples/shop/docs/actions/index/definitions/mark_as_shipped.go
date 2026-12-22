package admin

import (
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	shop "shop/admin"
	"shop/models"
)

// MarkAsShipped hands an order to the carrier.
type MarkAsShipped struct{ shop.MarkAsShipped }

//#region actions/index/key-bindings

// Definition ships the order when the user presses Ctrl+Shift+S, or ⌘⇧S.
func (MarkAsShipped) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Icon(schema.IconTruck).
		KeyBindings(action.NewKeyBinding(action.KeyS).Primary().Shift())
}

//#endregion actions/index/key-bindings
