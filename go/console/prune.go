package console

import (
	"context"
	"fmt"
	"time"

	"go.laravel.com/console"
)

// pruneCommand is halogen:prune, which deletes the stale files of each of the
// application's panels at once, as each panel's hourly task does: the
// uploads that no save took, and the files of the exports and imports older
// than the panel's ExportsRetention, with the old rows of its stores, such as
// the access tokens that expired or were revoked more than a day ago. One run
// goes at a time on every server that shares the application's cache store:
// another says that it is already running and stops.
type pruneCommand struct{}

// Name returns the command's name.
func (*pruneCommand) Name() string { return "halogen:prune" }

// Description returns the command's summary.
func (*pruneCommand) Description() string {
	return "Delete the panels' stale uploads and their old exports' and imports' files"
}

// Isolation holds the command's lock on every run, past the longest prune, so
// that a run which a crash stopped keeps the next one off for a few hours at
// most.
func (*pruneCommand) Isolation([]string) console.Isolation {
	return console.Isolation{Always: true, ExpiresAfter: 6 * time.Hour}
}

// Run prunes each panel's files and prints how many it deleted.
func (*pruneCommand) Run(ctx context.Context, c *console.Console) error {
	panels := panelsOf(ctx)
	if len(panels) == 0 {
		return console.Usagef("no panel to prune: list the application's panels among its packages in bootstrap/app.go")
	}
	deleted := 0
	for _, panel := range panels {
		pruned, err := panel.Prune(ctx)
		deleted += pruned
		if err != nil {
			return fmt.Errorf("the %s panel: %w", panel.ID(), err)
		}
	}
	c.Successf("Deleted %d stale files.", deleted)

	return nil
}
