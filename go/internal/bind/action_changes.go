package bind

import (
	"context"
	"encoding/json/jsontext"
	"slices"
	"sync"
)

// ActionChange is what an action's run on one record reports that it changed
// of the record beyond its form's fields, with its label in the run's locale.
type ActionChange struct {
	Name, Label string
	Old, New    jsontext.Value
	// Secret is whether the values are a secret, which the run's event masks.
	Secret bool
}

// ActionChanges are the changes that a run on one record reports.
type ActionChanges struct {
	mu      sync.Mutex
	changes []ActionChange
}

type actionChangesKey struct{}

// ReportingChanges returns ctx, on which the run on one record reports its
// changes to changes.
func ReportingChanges(ctx context.Context, changes *ActionChanges) context.Context {
	return context.WithValue(ctx, actionChangesKey{}, changes)
}

// ReportChange adds change to those of the run on ctx, and reports false
// outside a run on one record.
func ReportChange(ctx context.Context, change ActionChange) bool {
	changes, ok := ctx.Value(actionChangesKey{}).(*ActionChanges)
	if !ok {
		return false
	}
	changes.mu.Lock()
	defer changes.mu.Unlock()
	changes.changes = append(changes.changes, change)

	return true
}

// List returns the changes in the order the run reported them.
func (c *ActionChanges) List() []ActionChange {
	c.mu.Lock()
	defer c.mu.Unlock()

	return slices.Clone(c.changes)
}
