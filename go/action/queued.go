package action

import (
	"fmt"

	"halogenhq.dev/halogen/internal/bind"
)

// Queued runs the action on the queue, after the request: the run goes back
// at once with a toast that says so, a bulk run's selection is frozen and
// run in jobs of 100 records, or an Atomic action's in one job and one
// transaction, each job checks the panel's access, the tenant and each
// record's Authorize again, and the user learns how it went in a database
// notification, so the panel needs DatabaseNotifications. The pages show
// the user's runs with their progress, and let them cancel one.
func (d *Definition[M, I]) Queued() *Definition[M, I] {
	d.queued = true

	return d
}

// bindQueued marks action as one that runs on the queue, or returns why it
// can't: a run that ends after the request can't answer it with a file, or
// show its outcome on the row at once.
func (d *Definition[M, I]) bindQueued(action *bind.Action) error {
	if !d.queued {
		return nil
	}
	if d.downloads || d.optimistic != nil || d.optimisticFunc != nil || d.undoable {
		return fmt.Errorf("the action %s runs on the queue, after the request: it can't download a file, show its outcome at once or offer an undo", action.Schema.Name)
	}
	action.Schema.Queued = new(true)

	return nil
}
