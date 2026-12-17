package health

import (
	"context"
	"fmt"
	"log/slog"
	"strconv"

	spatie "github.com/spatie/laravel-health-go"
	"go.laravel.com/db"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"
)

func healthPage[U User]() *halogen.Page[struct{}, U] {
	return halogen.NewPage[struct{}]("Health", View[U]).
		AccessAbility("HealthPolicy::view").
		Slug("health").
		NavigationIcon(schema.IconHeartPulse).
		NavigationBadgeFunc(badge[U]).
		HeaderActions(action.NewPageAction(RunHealthChecks[U]{})).
		HeaderWidgets(widgets.New(HealthChecks[U]{})).
		Table(runsTable[U]())
}

// The number of checks that need attention.
func badge[U User](ctx context.Context, _ *U) (*schema.NavigationBadge, error) {
	latest, err := spatie.From(ctx).Latest(ctx)
	if err != nil || latest == nil {
		return nil, err
	}
	count := len(problems(*latest))
	if count == 0 {
		return nil, nil
	}

	return &schema.NavigationBadge{Label: strconv.Itoa(count), Color: schema.ColorDanger}, nil
}

// RunHealthChecks runs every check and keeps its results, as health:check
// does.
type RunHealthChecks[U User] struct{}

// Definition labels the action.
func (RunHealthChecks[U]) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Run checks").Icon(schema.IconRefreshCw)
}

// Authorize lets the users who run the checks run them.
func (RunHealthChecks[U]) Authorize(ctx context.Context, user *U) error {
	return Run[U]()(ctx, user)
}

// Handle runs the checks, unless they're paused. A panel with
// DatabaseTransactions runs the action in one, where a failed query would
// fail every check after it and lose the results, so they run once it
// commits. Without one they run at once.
func (RunHealthChecks[U]) Handle(ctx context.Context, _ *U, _ struct{}) (*action.Result, error) {
	err := db.AfterCommit(ctx, func(ctx context.Context) error {
		snapshot, err := spatie.From(ctx).Run(ctx, spatie.RunOptions{})
		if err != nil {
			// After the commit an error reaches the log alone.
			slog.ErrorContext(ctx, "health: the checks didn't finish", "error", err)

			return halogen.NewNotification("The checks didn't finish.").
				Body("The log has the error.").
				Status(schema.StatusDanger).
				Send(ctx)
		}

		return toast(snapshot).Send(ctx)
	})
	if err != nil {
		return nil, err
	}

	return action.None(), nil
}

func toast(snapshot *spatie.Snapshot) *halogen.Notification {
	if snapshot == nil {
		return halogen.NewNotification("The checks are paused.").
			Body("They run again when the pause ends, or after health:resume.").
			Status(schema.StatusWarning)
	}
	switch count := len(problems(*snapshot)); count {
	case 0:
		return halogen.NewNotification("All checks pass.").Status(schema.StatusSuccess)
	case 1:
		return halogen.NewNotification("1 check needs attention.").Status(schema.StatusWarning)
	default:
		return halogen.NewNotification(fmt.Sprintf("%d checks need attention.", count)).Status(schema.StatusWarning)
	}
}
