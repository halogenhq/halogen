package action

import (
	"context"
	"fmt"
	"reflect"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/signature"
	"halogenhq.dev/halogen/schema"
)

// The actions that a panel's ResourcesFunc adds to every resource, such as
// a plugin's "Pin" or "Sync translations": typed by the panel's user rather
// than by one resource's model, each over the resource it runs on, under
// that resource's policy. Their definitions are over struct{}, so their
// VisibleFunc and DisabledFunc receive &struct{}{}.

// ResourceAbility is an ability of a resource's policy that takes no
// record, which an action that a panel adds to every resource's header
// needs.
type ResourceAbility string

// The abilities of a resource's policy that take no record.
const (
	ResourceAbilityViewAny ResourceAbility = "view_any"
	ResourceAbilityCreate  ResourceAbility = "create"
	ResourceAbilityExport  ResourceAbility = "export"
	ResourceAbilityImport  ResourceAbility = "import"
)

// PanelResource is an action in the list's header of every resource that
// it is added to, which runs on no record, for the user U, with the input I
// that its modal collects. Each resource's policy decides who sees and runs
// it, through its Ability, and an Authorize of its own may deny more:
//
//	func (SyncTranslations) Authorize(ctx context.Context, user *models.User, slug string) error
//
// Each method receives the resource by its slug, such as "posts".
type PanelResource[U, I any] interface {
	// Definition sets how the action shows and what its modal collects.
	Definition(d *Definition[struct{}, I]) *Definition[struct{}, I]
	// Handle runs the action on the resource identified by slug, with
	// the modal's validated input. No record is locked for it, so it opens a
	// transaction of its own when its writes need one.
	Handle(ctx context.Context, user *U, slug string, input I) (*Result, error)
}

type panelAuthorizer[U any] interface {
	Authorize(ctx context.Context, user *U, slug string) error
}

// PanelRecord is an action on each row of the lists of the resources that
// it is added to, which runs on the record by its route key. Each
// resource's policy decides on which records a user sees and runs it,
// through its Ability.
type PanelRecord[U, I any] interface {
	// Definition sets how the action shows and what its modal collects.
	Definition(d *Definition[struct{}, I]) *Definition[struct{}, I]
	// Handle runs the action on the record whose route key is key, of the
	// resource identified by slug, with the modal's validated input.
	Handle(ctx context.Context, user *U, slug, key string, input I) (*Result, error)
}

// PanelBulk is an action on the selected rows of the lists of the resources
// that it is added to, which runs on each record that the resource's policy
// allows it on, through its Ability.
type PanelBulk[U, I any] interface {
	// Definition sets how the action shows and what its modal collects once
	// for every record.
	Definition(d *Definition[struct{}, I]) *Definition[struct{}, I]
	// Handle runs the action on the record whose route key is key, of the
	// resource identified by slug. It returns Skip or Fail to tell why it
	// didn't run on the record.
	Handle(ctx context.Context, user *U, slug, key string, input I) error
}

// PanelResourceAction is a PanelResource that a panel adds to its
// resources' headers.
type PanelResourceAction[U, I any] struct {
	actionBinding
	trigger[*PanelResourceAction[U, I]]
	modal[*PanelResourceAction[U, I]]

	action  PanelResource[U, I]
	ability ResourceAbility
}

// NewPanelResourceAction returns the header action that action declares,
// which a user sees and runs where the resource's policy allows ViewAny
// unless Ability names another.
func NewPanelResourceAction[U, I any](action PanelResource[U, I]) *PanelResourceAction[U, I] {
	a := &PanelResourceAction[U, I]{action: action, ability: ResourceAbilityViewAny}
	a.trigger.self, a.modal.self, a.actionBinding = a, a, bind.PlacedAction(a.bindAction)

	return a
}

// Ability sets the ability of each resource's policy that a user needs to
// see and run the action.
func (a *PanelResourceAction[U, I]) Ability(ability ResourceAbility) *PanelResourceAction[U, I] {
	a.ability = ability

	return a
}

func (a *PanelResourceAction[U, I]) bindAction(target bind.ActionTarget) (bind.ActionItem, error) {
	resource, err := panelTarget(target)
	if err != nil {
		return bind.ActionItem{}, err
	}
	bound, err := bindPanelWide[U, I](target, a.action, a.action.Definition, "header")
	if err != nil {
		return bind.ActionItem{}, err
	}
	a.trigger.apply(&bound.Schema, "")
	a.bindLabel(bound)
	a.modal.apply(bound)
	bound.Kind = bind.ActionPage
	bound.Schema.ResourceAction = new(true)
	bound.Ability = string(a.ability)
	if problem := signature.Mismatch[panelAuthorizer[U]](a.action, "Authorize(ctx context.Context, user *"+reflect.TypeFor[U]().String()+", slug string) error"); problem != "" {
		return bind.ActionItem{}, fmt.Errorf("the panel's header action %s has %s", bound.Schema.Name, problem)
	}
	if own, ok := a.action.(panelAuthorizer[U]); ok {
		bound.Type = bind.TypeOf(a.action)
		bound.Authorizes(false, func(ctx context.Context, user *U, _ any) error { return own.Authorize(ctx, user, resource.Slug) })
	}
	bound.Handle = func(ctx context.Context, _ any, input any) (*bind.Result, error) {
		result, err := a.action.Handle(ctx, auth.User[U](ctx), resource.Slug, input.(I))
		return result.bound(ctx), err
	}

	return bind.ActionItem{Action: bound}, nil
}

// PanelRecordAction is a PanelRecord that a panel adds to its resources'
// rows or record pages' headers.
type PanelRecordAction[U, I any] struct {
	actionBinding
	trigger[*PanelRecordAction[U, I]]
	modal[*PanelRecordAction[U, I]]

	action  PanelRecord[U, I]
	ability schema.RecordAbility
}

// NewPanelRecordAction returns the record action that action declares,
// which a user sees and runs on the records that the resource's policy
// lets them update unless Ability names another ability.
func NewPanelRecordAction[U, I any](action PanelRecord[U, I]) *PanelRecordAction[U, I] {
	a := &PanelRecordAction[U, I]{action: action, ability: schema.RecordAbilityUpdate}
	a.trigger.self, a.modal.self, a.actionBinding = a, a, bind.PlacedAction(a.bindAction)

	return a
}

// Ability sets the ability of the resource's policy over the record that a
// user needs to see and run the action: view, update or delete.
func (a *PanelRecordAction[U, I]) Ability(ability schema.RecordAbility) *PanelRecordAction[U, I] {
	a.ability = ability

	return a
}

func (a *PanelRecordAction[U, I]) bindAction(target bind.ActionTarget) (bind.ActionItem, error) {
	resource, err := panelTarget(target)
	if err != nil {
		return bind.ActionItem{}, err
	}
	bound, err := bindPanelWide[U, I](target, a.action, a.action.Definition, "record")
	if err != nil {
		return bind.ActionItem{}, err
	}
	a.trigger.apply(&bound.Schema, "")
	a.bindLabel(bound)
	a.modal.apply(bound)
	bound.Kind = bind.ActionRecord
	bound.Ability = string(a.ability)
	bound.Handle = func(ctx context.Context, record any, input any) (*bind.Result, error) {
		key, err := resource.RouteKey(record)
		if err != nil {
			return nil, err
		}
		result, err := a.action.Handle(ctx, auth.User[U](ctx), resource.Slug, key, input.(I))
		return result.bound(ctx), err
	}

	return bind.ActionItem{Action: bound}, nil
}

// PanelBulkAction is a PanelBulk that a panel adds to its resources'
// toolbars.
type PanelBulkAction[U, I any] struct {
	actionBinding
	trigger[*PanelBulkAction[U, I]]
	modal[*PanelBulkAction[U, I]]

	action  PanelBulk[U, I]
	ability schema.RecordAbility
}

// NewPanelBulkAction returns the bulk action that action declares, which
// runs on each selected record that the resource's policy lets the user
// update unless Ability names another ability.
func NewPanelBulkAction[U, I any](action PanelBulk[U, I]) *PanelBulkAction[U, I] {
	a := &PanelBulkAction[U, I]{action: action, ability: schema.RecordAbilityUpdate}
	a.trigger.self, a.modal.self, a.actionBinding = a, a, bind.PlacedAction(a.bindAction)

	return a
}

// Ability sets the ability of the resource's policy over a record that the
// action needs to run on it: view, update or delete.
func (a *PanelBulkAction[U, I]) Ability(ability schema.RecordAbility) *PanelBulkAction[U, I] {
	a.ability = ability

	return a
}

func (a *PanelBulkAction[U, I]) bindAction(target bind.ActionTarget) (bind.ActionItem, error) {
	resource, err := panelTarget(target)
	if err != nil {
		return bind.ActionItem{}, err
	}
	bound, err := bindPanelWide[U, I](target, a.action, a.action.Definition, "bulk")
	if err != nil {
		return bind.ActionItem{}, err
	}
	a.trigger.apply(&bound.Schema, "")
	a.bindLabel(bound)
	a.modal.apply(bound)
	bound.Kind = bind.ActionBulk
	bound.Schema.DeselectRecordsAfterCompletion = new(true)
	bound.Ability = string(a.ability)
	bound.NewInput = func() any { return new(I) }
	bound.Handle = func(ctx context.Context, record, input any) (*bind.Result, error) {
		key, err := resource.RouteKey(record)
		if err != nil {
			return nil, err
		}
		return nil, a.action.Handle(ctx, auth.User[U](ctx), resource.Slug, key, input.(I))
	}

	return bind.ActionItem{Action: bound}, nil
}

// What a panel gives an action of every resource in place of one resource.
func panelTarget(target bind.ActionTarget) (*bind.PanelResource, error) {
	if target.Resource == nil {
		return nil, fmt.Errorf("a panel-wide action runs on every resource of a panel: add it with the panel's ResourcesFunc, not to one resource")
	}

	return target.Resource, nil
}

// It runs on any model, so nothing may read one model's record, and VisibleFunc and DisabledFunc receive &struct{}{}.
func bindPanelWide[U, I any](target bind.ActionTarget, action any, define func(*Definition[struct{}, I]) *Definition[struct{}, I], kind string) (*bind.Action, error) {
	name := nameOf(action)
	if err := checkTarget[struct{}, U](bind.ActionTarget{User: target.User}, name); err != nil {
		return nil, err
	}
	definition := define(newDefinition[struct{}, I]())
	bound, err := definition.bind(name)
	if err != nil {
		return nil, err
	}
	switch {
	case definition.downloads:
		return nil, fmt.Errorf("the panel's %s action %s runs on every resource: only a resource's own record action downloads", kind, bound.Schema.Name)
	case definition.reveals:
		return nil, fmt.Errorf("the panel's %s action %s runs on every resource: only a resource's or a page's own action reveals values", kind, bound.Schema.Name)
	case definition.optimisticFunc != nil, bound.Optimistic != nil:
		return nil, fmt.Errorf("the panel's %s action %s runs on every resource, whose rows it can't patch: remove its optimistic patch", kind, bound.Schema.Name)
	case bound.Modal != nil:
		return nil, fmt.Errorf("the panel's %s action %s runs on any model, so its modal has no record to start from: set ModalHeading, ModalDescription and the fields' defaults instead", kind, bound.Schema.Name)
	case bound.Content != nil:
		return nil, fmt.Errorf("the panel's %s action %s runs on any model, so its modal shows no record's content: remove its Content", kind, bound.Schema.Name)
	case definition.style.isSet():
		return nil, fmt.Errorf("the panel's %s action %s runs on any model, so it has no one record for LabelFunc, IconFunc, ColorFunc, TooltipFunc or BadgeFunc: give it a Label, an Icon, a Color, a Tooltip or a CountBadge", kind, bound.Schema.Name)
	case definition.countBadge != nil:
		return nil, fmt.Errorf("the panel's %s action %s can't read its badge for each request with CountBadgeFunc: only a resource's or a page's own action on no record does, so give it a CountBadge", kind, bound.Schema.Name)
	case definition.atomic && kind != "bulk":
		return nil, fmt.Errorf("the panel's %s action %s doesn't run on a selection: only a bulk action runs atomically", kind, bound.Schema.Name)
	case kind == "header" && (definition.undoable || definition.requiresVersion):
		return nil, fmt.Errorf("the panel's header action %s runs on no record, so it has no changes to undo and no version to require", bound.Schema.Name)
	case kind == "header" && definition.queued:
		return nil, fmt.Errorf("the panel's header action %s runs during the request: only a resource's or a page's own action runs on the queue", bound.Schema.Name)
	}
	if kind == "header" && bound.WithoutTransactions {
		return nil, fmt.Errorf("the panel's header action %s runs in no transaction already: remove its WithoutDatabaseTransactions", bound.Schema.Name)
	}
	for _, check := range []*func(context.Context, any) bool{&bound.Visible, &bound.Disabled} {
		if holds := *check; holds != nil {
			*check = func(ctx context.Context, _ any) bool { return holds(ctx, &struct{}{}) }
		}
	}
	bound.Authorize = nil

	return bound, nil
}
