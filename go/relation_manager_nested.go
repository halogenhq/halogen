package halogen

import (
	"fmt"
	"reflect"
	"strings"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/schema"
)

// ResourceRelationManager is a relation manager over the records of a
// resource nested under the owner's, which NewResourceRelationManager
// returns.
type ResourceRelationManager struct {
	engine *relationManager
}

// NewResourceRelationManager returns the manager over the records of
// nested, a resource that ParentResource nests under the owner's resource:
// bound to an owner record, it is nested under that record, with its table,
// actions and policy, so the manager and the nested list show and do the
// same. Its tab takes the nested resource's navigation label and icon, and
// it is named for the nested resource's slug in snake case, as
// agenda_items. Its header creates a record and exports or imports when the
// nested resource does.
//
//	meetups.RelationManagers(halogen.NewResourceRelationManager(agenda))
func NewResourceRelationManager[M any, U auth.Authenticatable](nested *Resource[M, U]) *ResourceRelationManager {
	engine := nested.engine

	return &ResourceRelationManager{&relationManager{
		site:     callsite.Here(),
		of:       engine.model,
		declared: engine,
		nested:   engine,
		header:   []action.Item{createAction{}},
		bound:    map[*resource]*resource{},
	}}
}

// Eager sends the manager's table with the page, rather than when its tab
// shows it.
func (m *ResourceRelationManager) Eager() *ResourceRelationManager {
	m.engine.eager = true

	return m
}

// WithoutReadOnly gives the owner's View page every action of the manager, as
// RelationManager's does.
func (m *ResourceRelationManager) WithoutReadOnly() *ResourceRelationManager {
	m.engine.withoutReadOnly = true

	return m
}

// HiddenOn leaves the manager off the record's page of operation,
// schema.OperationEdit or schema.OperationView, as for records that the
// edit form writes already: its endpoints answer that page with a 404.
func (m *ResourceRelationManager) HiddenOn(operation schema.Operation) *ResourceRelationManager {
	m.engine.hide(operation)

	return m
}

func (m *ResourceRelationManager) registered() []registeredManager {
	return m.engine.registered()
}

func (m *relationManager) hide(operation schema.Operation) {
	switch operation {
	case schema.OperationEdit:
		m.hidden = recordEdit
	case schema.OperationView:
		m.hidden = recordView
	default:
		m.problems = append(m.problems, fmt.Errorf("HiddenOn(%q) hides nothing, since a relation manager shows on a record's edit and View pages alone: hide it on schema.OperationEdit or schema.OperationView", operation))
		return
	}
	m.hides = true
}

func (m *relationManager) isShownOn(page ownerPage) bool {
	return !m.hides || m.hidden != page
}

func (m *relationManager) nestedName() string {
	return strings.ReplaceAll(m.nested.labels.Slug, "-", "_")
}

func (m *relationManager) nestedOwner() reflect.Type {
	if parent := m.nested.parent(); parent != nil {
		return parent.modelType()
	}

	return nil
}

func (m *relationManager) resolveNested() []error {
	m.resolved = bind.Relation{Name: m.nestedName()}
	if !m.nested.isNested() {
		return []error{fmt.Errorf("the %s resource nests under no resource, so a relation manager can't list it: nest it with ParentResource", m.nested.labels.Slug)}
	}
	target := bind.ActionTarget{Probe: bind.ProbeOfNew(m.of.New()), Model: m.of.Type(), User: m.declared.users.Type()}
	m.headerSet = nil
	var problems []error
	for _, item := range append(m.header, m.defaultTransfers()...) {
		bound, err := item.BindAction(target)
		if err != nil {
			problems = append(problems, callsite.Within("its header actions", err))
			continue
		}
		m.headerSet = append(m.headerSet, bound)
	}

	return problems
}

// The panel's resource of the records is the nested resource itself, which each owner record binds as its pages do.
func (m *relationManager) bootNested(related *resource) error {
	if related != m.nested {
		return fmt.Errorf("the panel's resource of %s is %s, not the nested %s resource that the manager lists: register that one alone", m.of.Type().Name(), related.Labels().Slug, m.nested.labels.Slug)
	}
	m.bound[related] = related
	m.labelCreate(related.labels)

	return nil
}
