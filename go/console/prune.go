package console

import (
	"context"
	"time"

	"go.laravel.com/console"
)

// pruneCommand is halogen:prune, which deletes the stale files of each of the
// application's panels at once, as each panel's hourly task does: the
// uploads that no save took, and the files of the exports and imports older
// than the panel's ExportsRetention, with the old rows of its stores, such as
// the access tokens that expired or were revoked more than a day ago, and
// what its OnPrune deletes. A part that fails is reported, the rest of the
// panels' is pruned, and the command exits with status 1. One run goes at a
// time on every server that shares the application's cache store: another says
// that it is already running and stops.
type pruneCommand struct{}

// Name returns the command's name.
func (*pruneCommand) Name() string { return "halogen:prune" }

// Description returns the command's summary.
func (*pruneCommand) Description() string {
	return "Delete the panels' stale uploads, their old exports' and imports' files and what their plugins no longer keep"
}

// Isolation holds the command's lock on every run, past the longest prune, so
// that a run which a crash stopped keeps the next one off for a few hours at
// most.
func (*pruneCommand) Isolation([]string) console.Isolation {
	return console.Isolation{Always: true, ExpiresAfter: 6 * time.Hour}
}

// Run prunes each panel's files and prints how many it deleted, with each
// part that failed.
func (*pruneCommand) Run(ctx context.Context, c *console.Console) error {
	panels := panelsOf(ctx)
	if len(panels) == 0 {
		return console.Usagef("no panel to prune: list the application's panels among its packages in bootstrap/app.go")
	}
	deleted, failed := 0, false
	for _, panel := range panels {
		pruned, err := panel.Prune(ctx, func(name string, count int64) {
			c.Successf("Deleted %d %s of the %s panel.", count, name, panel.ID())
		})
		deleted += pruned
		for _, err := range unjoined(err) {
			c.Errorf("The %s panel: %v", panel.ID(), err)
			failed = true
		}
	}
	if failed {
		c.Warnf("Deleted %d stale files, and left what failed above.", deleted)
		return console.Exit(1)
	}
	c.Successf("Deleted %d stale files.", deleted)

	return nil
}

// The errors that err joins, or err alone.
func unjoined(err error) []error {
	if joined, ok := err.(interface{ Unwrap() []error }); ok {
		return joined.Unwrap()
	}
	if err == nil {
		return nil
	}

	return []error{err}
}
