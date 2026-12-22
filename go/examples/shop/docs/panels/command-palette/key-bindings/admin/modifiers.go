package admin

import (
	"halogenhq.dev/halogen/action"

	"shop/models"
)

func alternatives(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.
		//#region panels/command-palette/key-bindings-modifiers
		KeyBindings(
			action.NewKeyBinding(action.KeyS).Shift(),
			action.NewKeyBinding(action.KeyEnter).Primary().Alt(),
		)
	//#endregion panels/command-palette/key-bindings-modifiers
}

var _ = alternatives
