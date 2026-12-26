package action

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/rows"
)

// RowPatch is the values that a row shows at once while an optimistic run
// goes to the server, by the fields of its record:
//
//	action.NewRowPatch().Set(&p.Status, models.CommentApproved)
type RowPatch struct {
	fields []any
	values []any
}

// NewRowPatch returns a patch that changes nothing.
func NewRowPatch() *RowPatch {
	return &RowPatch{}
}

// Set shows value in the column of field, a pointer to a field of the
// record that the patch's function receives.
func (p *RowPatch) Set[V any](field *V, value V) *RowPatch {
	p.fields, p.values = append(p.fields, field), append(p.values, value)

	return p
}

func (p *RowPatch) columns(probe *bind.Probe) (map[string]jsontext.Value, error) {
	if p == nil || len(p.fields) == 0 {
		return nil, errors.New("the patch sets no value: Set at least one")
	}
	values := make(map[string]jsontext.Value, len(p.fields))
	for i, ptr := range p.fields {
		field, err := probe.Resolve(ptr)
		if err != nil {
			return nil, err
		}
		if values[field.Column], err = json.Marshal(p.values[i]); err != nil {
			return nil, fmt.Errorf("the %s column's value: %w", field.Column, err)
		}
	}

	return values, nil
}

// Optimistic shows the run's outcome at once, before the server answers, in
// the row of each record that it runs on: patch's values, the same on every
// record, which is what the action writes, such as an approved comment's
// status:
//
//	d.Optimistic(func(c *models.Comment) *action.RowPatch {
//		return action.NewRowPatch().Set(&c.Status, models.CommentApproved)
//	})
//
// A record action's row and every selected row of a bulk action show it,
// and a modal closes as the run starts. A run that the server refuses puts
// the rows back and shows the refusal's toast; a run that goes through shows
// each record as saved. The patch doesn't read the record, so the run
// carries no version unless RequiresVersion asks for one. Only an action
// without input shows its outcome at once.
func (d *Definition[M, I]) Optimistic(patch func(p *M) *RowPatch) *Definition[M, I] {
	d.optimistic, d.optimisticFunc = patch, nil

	return d
}

// OptimisticFunc shows the run's outcome in the record's row at once,
// before the server answers, as patch gives it from the record as its row
// showed it, such as a flag that the action turns over:
//
//	d.OptimisticFunc(func(post *models.Post) *action.RowPatch {
//		return action.NewRowPatch().Set(&post.Featured, !post.Featured)
//	})
//
// The run carries the row's version, as RequiresVersion has it, so a patch
// never stands for a record that someone else changed. Only a record action
// without input has one row to read it from.
func (d *Definition[M, I]) OptimisticFunc(patch func(record *M) *RowPatch) *Definition[M, I] {
	d.optimisticFunc, d.optimistic = patch, nil
	d.requiresVersion = true

	return d
}

// Atomic runs the bulk action on every selected record or on none: the
// records run in one transaction, and a record whose Handle fails, with a
// Fail or any other error, rolls them all back. A Skip still skips its
// record alone.
func (d *Definition[M, I]) Atomic() *Definition[M, I] {
	d.atomic = true

	return d
}

// WithoutDatabaseTransactions runs the action outside the transaction that
// the panel's DatabaseTransactions opens for it. An action that calls a
// service, such as a payment gateway or a search engine, takes it: a
// transaction would hold its connection and its locks for the length of the
// call, and couldn't take the call back. An error then rolls back nothing
// that Handle wrote, so it opens a transaction of its own around the writes
// that belong together.
//
// A record is read and authorized again right before Handle when the action
// requires its version or offers an undo, as with a transaction, but stays
// unlocked while it runs. A page's, the user menu's, a record's and a bulk
// action take it. The panel fails to boot when an Atomic action does, or one
// that runs in no transaction anyway: a resource's on no record, or a form's.
func (d *Definition[M, I]) WithoutDatabaseTransactions() *Definition[M, I] {
	d.withoutTransactions = true

	return d
}

func (d *Definition[M, I]) bindOptimistic(action *bind.Action) error {
	if d.optimistic == nil && d.optimisticFunc == nil {
		return nil
	}
	if d.schema != nil {
		return fmt.Errorf("the %s action has fields, whose errors keep its modal open, so it can't show its outcome at once: drop its Optimistic", action.Schema.Name)
	}
	if d.optimistic != nil {
		probe, p := bind.NewProbe[M]()
		values, err := bind.Declared(func() (map[string]jsontext.Value, error) { return d.optimistic(p).columns(probe) })
		if err != nil {
			return callsite.Within("the "+action.Schema.Name+" action's optimistic patch", err)
		}
		action.Schema.Optimistic = values
		return nil
	}
	patch, name := d.optimisticFunc, action.Schema.Name
	action.Optimistic = func(_ context.Context, record any) (map[string]jsontext.Value, error) {
		typed := rows.As[M](record)
		values, err := patch(typed).columns(bind.ProbeOf(typed))
		if err != nil {
			return nil, fmt.Errorf("halogen: the %s action's optimistic patch: %w", name, err)
		}
		return values, nil
	}

	return nil
}
