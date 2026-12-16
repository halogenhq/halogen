package console

import (
	"context"
	"fmt"

	"go.laravel.com/console"
)

// Prune is halogen:prune, which deletes the stale files of each of the
// application's panels at once, as each panel's hourly task does: the uploads that no save took, and the files of the exports and
// imports older than the panel's ExportsRetention.
type Prune struct{}

// Name returns the command's name.
func (*Prune) Name() string { return "halogen:prune" }

// Description returns the command's summary.
func (*Prune) Description() string {
	return "Delete the panels' stale uploads and their old exports' and imports' files"
}

// Run prunes each panel's files and prints how many it deleted.
func (*Prune) Run(ctx context.Context, c *console.Console) error {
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
