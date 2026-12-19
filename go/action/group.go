package action

import (
	"errors"
	"fmt"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/schema"
)

// Item is an action of a resource's pages, or a group of them, such as an
// *action.RecordAction, an *action.ActionGroup or the built-in
// action.NewEditAction(), which the resource binds over its model when the
// panel registers.
type Item interface {
	actionBinder
}

// Their own names keep the binder's and the bindings' types out of the
// documentation.
type (
	actionBinder       = bind.ActionBinder
	actionBinding      = bind.ActionBinding
	formActionBinding  = bind.FormActionBinding[*form.State]
	panelActionBinding = bind.PanelActionBinding
)

// ActionGroup is a group of actions behind one trigger, a menu unless
// ButtonGroup shows them side by side. A group inside a group is a labelled
// section of its menu.
type ActionGroup struct {
	actionBinding
	trigger[*ActionGroup]

	items             []Item
	dropdownPlacement schema.DropdownPlacement
	dropdownWidth     schema.Width
	maxHeight         int64
	buttonGroup       bool
}

// NewActionGroup returns a group of items, actions or groups:
//
//	action.NewActionGroup(action.NewEditAction(), action.NewDeleteAction())
func NewActionGroup(items ...Item) *ActionGroup {
	g := &ActionGroup{items: items}
	g.self, g.actionBinding = g, g.bindAction

	return g
}

// DropdownPlacement sets where the menu opens beside its trigger.
func (g *ActionGroup) DropdownPlacement(placement schema.DropdownPlacement) *ActionGroup {
	g.dropdownPlacement = placement

	return g
}

// DropdownWidth sets how wide the menu is at most.
func (g *ActionGroup) DropdownWidth(width schema.Width) *ActionGroup {
	g.dropdownWidth = width

	return g
}

// MaxHeight sets how tall the menu is at most, in pixels, past which it
// scrolls.
func (g *ActionGroup) MaxHeight(pixels int64) *ActionGroup {
	g.maxHeight = pixels

	return g
}

// ButtonGroup shows the group's actions side by side as one group of
// buttons, rather than in a menu.
func (g *ActionGroup) ButtonGroup() *ActionGroup {
	g.buttonGroup = true

	return g
}

func (g *ActionGroup) bindAction(target bind.ActionTarget) (bind.ActionItem, error) {
	var action schema.Action
	g.apply(&action, "")
	group := &bind.ActionGroup{Schema: schema.ActionGroup{
		Badge:             action.Badge,
		ButtonGroup:       optional.Of(g.buttonGroup),
		Color:             action.Color,
		DropdownPlacement: g.dropdownPlacement,
		DropdownWidth:     g.dropdownWidth,
		Icon:              action.Icon,
		IconPosition:      action.IconPosition,
		Label:             optional.Of(action.Label),
		LabeledFrom:       action.LabeledFrom,
		Outlined:          action.Outlined,
		Size:              action.Size,
		Tooltip:           action.Tooltip,
		View:              action.View,
	}}
	if g.maxHeight > 0 {
		group.Schema.MaxHeight = &g.maxHeight
	}
	if g.catalogLabel != nil {
		group.LabelFunc = g.catalogLabel.Message
	}
	if g.tooltipKey != nil {
		group.TooltipFunc = g.tooltipKey.Message
	}
	var problems []error
	for i, item := range g.items {
		bound, err := item.BindAction(target)
		if err != nil {
			problems = append(problems, fmt.Errorf("the group's action %d: %w", i+1, err))
			continue
		}
		group.Items = append(group.Items, bound)
	}

	return bind.ActionItem{Group: group}, errors.Join(problems...)
}
