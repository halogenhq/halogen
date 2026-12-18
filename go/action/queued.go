package action

import (
	"fmt"
	"time"

	"halogenhq.dev/halogen/internal/bind"
)

// longestTimeout is the day that a queued run is kept for.
const longestTimeout = 24 * time.Hour

// Queued runs the action on the queue, after the request: the run goes back
// at once with a toast that says so, a bulk run's selection is frozen and
// run in jobs of 100 records, or an Atomic action's in one job and one
// transaction, and an action on one record or on none of a list's or a
// page's header runs as one job. Each job runs once, for at most a minute
// unless Timeout says otherwise, and checks the panel's access, the tenant
// and each record's Authorize again. The user learns how it went in a
// database notification, so the panel needs DatabaseNotifications, and the
// page reloads what it shows once a run that it followed ends. The pages
// show the user's runs with their progress, and let them cancel one.
func (d *Definition[M, I]) Queued() *Definition[M, I] {
	d.queued = true

	return d
}

// Queue runs the action on the queue as Queued does, on the queue name, such
// as "backups", so that a worker of its own takes its runs, as
// `queue:work --queue=backups` does, and they wait for no other job.
func (d *Definition[M, I]) Queue(name string) *Definition[M, I] {
	d.queued = true
	d.queue = name

	return d
}

// Timeout is how long each job of a Queued run may take, such as six hours
// for a backup, rather than a minute. A job that takes longer stops, its
// records fail as out of time, and the run's notification says that it
// didn't finish. It takes from a second to a day, which a queued run is kept
// for.
func (d *Definition[M, I]) Timeout(length time.Duration) *Definition[M, I] {
	d.timeout = length

	return d
}

// WithoutOverlapping runs one Queued run of the action at a time in each
// panel and tenant, as Laravel's WithoutOverlapping does: while one is queued
// or running, the action answers its user that it is running already, and
// runs nothing.
func (d *Definition[M, I]) WithoutOverlapping() *Definition[M, I] {
	d.withoutOverlapping = true

	return d
}

// A run that ends after the request can't answer it with a file, or show its outcome on the row at once.
func (d *Definition[M, I]) bindQueued(action *bind.Action) error {
	if !d.queued {
		if d.timeout != 0 || d.withoutOverlapping {
			return fmt.Errorf("the action %s has a Timeout or runs WithoutOverlapping, which only a run on the queue has: add Queued", action.Schema.Name)
		}
		return nil
	}
	if d.downloads || d.optimistic != nil || d.optimisticFunc != nil || d.undoable {
		return fmt.Errorf("the action %s runs on the queue, after the request: it can't download a file, show its outcome at once or offer an undo", action.Schema.Name)
	}
	if d.timeout != 0 && (d.timeout < time.Second || d.timeout > longestTimeout) {
		return fmt.Errorf("the action %s's Timeout of %s is shorter than a second or longer than a day, which a queued run is kept for", action.Schema.Name, d.timeout)
	}
	action.Schema.Queued = new(true)
	action.Queue, action.Timeout, action.WithoutOverlapping = d.queue, d.timeout, d.withoutOverlapping

	return nil
}
