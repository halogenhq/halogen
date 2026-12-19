package ai

import (
	"fmt"
	"reflect"

	"halogenhq.dev/halogen/internal/bind"
)

// Access is what a resource opens to AI, such as the clients of the panel's
// MCP server, which its AI function returns. A resource without one opens its
// reads alone.
type Access struct {
	aiAccessBinding

	exposure bind.Exposure
	excluded []any
}

// NewAccess returns an access that opens nothing, which keeps a resource out
// of every answer unless a setter opens something.
func NewAccess() *Access {
	return newAccess(bind.Exposure{})
}

func newAccess(exposure bind.Exposure) *Access {
	a := &Access{exposure: exposure}
	a.aiAccessBinding = a.bindAIAccess

	return a
}

// Its own name keeps the binding's type out of the documentation.
type aiAccessBinding = bind.AIAccessBinding

// NewReadAccess returns an access that opens the resource's reads: describing
// it, and listing, reading and searching its records.
//
//	resource.AI(func(p *models.Product) *ai.Access {
//		return ai.NewReadAccess().Update().WithoutFields(&p.Cost)
//	})
func NewReadAccess() *Access {
	return newAccess(bind.Exposure{Reads: true})
}

// Description says what the records are and when to use them, in the words
// that the model reads.
func (a *Access) Description(description string) *Access {
	a.exposure.Description = description

	return a
}

// Create opens the create page's write.
func (a *Access) Create() *Access {
	a.exposure.Creates = true

	return a
}

// Update opens the edit page's write.
func (a *Access) Update() *Access {
	a.exposure.Updates = true

	return a
}

// Delete opens the Delete action, which the user confirms. The resource must
// show it on a record.
func (a *Access) Delete() *Access {
	a.exposure.Deletes = true

	return a
}

// Action opens the action A, which the resource runs on a record or on none:
//
//	ai.NewReadAccess().Action[actions.Publish]()
func (a *Access) Action[A any]() *Access {
	a.exposure.Actions = bind.AddActionRef(a.exposure.Actions, bind.ActionRefOf(reflect.TypeFor[A]()))

	return a
}

// BulkAction opens the toolbar's bulk action A, on the records that a call
// names or that a filter matches.
func (a *Access) BulkAction[A any]() *Access {
	a.exposure.BulkActions = bind.AddActionRef(a.exposure.BulkActions, bind.ActionRefOf(reflect.TypeFor[A]()))

	return a
}

// WithoutFields keeps the columns that fields point to in the probe out of
// everything that AI reads, filters, sorts and writes, though the user
// sees them in the panel. What shows a relationship leaves with its foreign
// key, as the customer's name does with &p.CustomerID.
func (a *Access) WithoutFields(fields ...any) *Access {
	a.excluded = append(a.excluded, fields...)

	return a
}

func (a *Access) bindAIAccess(probe *bind.Probe) (bind.Exposure, error) {
	kept, err := probe.KeptOut(a.excluded)
	if err != nil {
		return bind.Exposure{}, fmt.Errorf("its WithoutFields: %w", err)
	}
	exposure := a.exposure
	exposure.KeptOut = kept

	return exposure, nil
}
