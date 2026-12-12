package console

import (
	"context"
	"fmt"

	"go.laravel.com/auth"
	"go.laravel.com/console"

	"halogenhq.dev/halogen"
)

// Prune is halogen:prune, which deletes the stale files of each panel that
// the application lists in Commands at once, as each panel's hourly task
// does: the uploads that no save took, and the files of the exports and
// imports older than the panel's ExportsRetention.
type Prune[U auth.Authenticatable] struct {
	panels []*halogen.Panel[U]
}

// Name returns the command's name.
func (*Prune[U]) Name() string { return "halogen:prune" }

// Description returns the command's summary.
func (*Prune[U]) Description() string {
	return "Delete the panels' stale uploads and their old exports' and imports' files"
}

// Run prunes each panel's files and prints how many it deleted.
func (p *Prune[U]) Run(ctx context.Context, c *console.Console) error {
	if len(p.panels) == 0 {
		return console.Usagef("no panel to prune: list the application's panels in console.Commands, as console.Commands[models.User](admin.Panel())")
	}
	deleted := 0
	for _, panel := range p.panels {
		pruned, err := panel.Prune(ctx)
		deleted += pruned
		if err != nil {
			return fmt.Errorf("the %s panel: %w", panel.ID(), err)
		}
	}
	c.Successf("Deleted %d stale files.", deleted)

	return nil
}
