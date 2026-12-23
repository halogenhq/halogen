package admin

import (
	"context"
	"os"
	"time"

	"go.laravel.com/process"
	"go.laravel.com/rate"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"demo/models"
)

// ResetDemo puts a public deployment's data back to the seed, for a visitor
// who wants to start over. A deployment offers it by naming the command
// that does so in DEMO_RESET_COMMAND.
type ResetDemo struct {
	command string
}

// resetDemo returns the action of the deployment whose DEMO_RESET_COMMAND
// names a command, and false on any other.
func resetDemo() (ResetDemo, bool) {
	command := os.Getenv("DEMO_RESET_COMMAND")

	return ResetDemo{command: command}, command != ""
}

// Definition asks the visitor to confirm, and says what they lose.
func (ResetDemo) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Reset the demo").PastLabel("Reset the demo's data").
		Icon(schema.IconRotateCcw).
		Color(schema.ColorDanger).
		RequiresConfirmation().
		ModalDescription("Every visitor's changes and uploads are deleted, the sample data comes back, and everyone signs in again.").
		RateLimit(rate.PerMinute(1))
}

// Authorize offers the reset to every visitor.
func (ResetDemo) Authorize(context.Context, *models.User) error {
	return nil
}

// Handle runs the deployment's command.
func (a ResetDemo) Handle(ctx context.Context, _ *models.User, _ struct{}) (*action.Result, error) {
	// The reset runs to its end when the visitor leaves the page meanwhile.
	if _, err := process.Timeout(5*time.Minute).EnsureSuccessful().Run(context.WithoutCancel(ctx), a.command); err != nil {
		return nil, err
	}

	// The page that the visitor was on may show a record that is gone, so
	// their next login opens the panel's home.
	return action.None().Redirect("/admin"), nil
}
