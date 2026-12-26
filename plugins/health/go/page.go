package health

import (
	"context"
	"strconv"

	spatie "github.com/spatie/laravel-health-go"
	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/lang"
	"go.laravel.com/rate"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ability"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"
)

func healthPage[U User](view ability.Ability[U]) *halogen.Page[struct{}, U] {
	return halogen.NewPage[struct{}]("Health", view).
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
// does, five times a minute at most for each user, since each run calls every
// check.
type RunHealthChecks[U User] struct{}

// Definition labels the action and limits its runs.
func (RunHealthChecks[U]) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Run checks").Icon(schema.IconRefreshCw).RateLimit(rate.PerMinute(5))
}

// Authorize lets the users who run the checks run them.
func (RunHealthChecks[U]) Authorize(ctx context.Context, user *U) error {
	return runsChecks(ctx, user)
}

// Handle runs the checks, unless they're paused. A panel with
// DatabaseTransactions runs the action in one, where a failed query would
// fail every check after it and lose the results, so they run once it
// commits. Without one they run at once. After the commit an error reaches no
// response, so a run that fails is reported, and its toast says so.
func (RunHealthChecks[U]) Handle(ctx context.Context, _ *U, _ struct{}) (*action.Result, error) {
	err := db.AfterCommit(ctx, func(ctx context.Context) error {
		snapshot, err := spatie.From(ctx).Run(ctx, spatie.RunOptions{})
		if err != nil {
			laravel.Report(ctx, err)

			return halogen.NewNotification(lang.Get(ctx, "The checks didn't finish.")).
				Body(lang.Get(ctx, "The log has the error.")).
				Status(schema.StatusDanger).
				Send(ctx)
		}

		return toast(ctx, snapshot).Send(ctx)
	})
	if err != nil {
		return nil, err
	}

	return action.None(), nil
}

func toast(ctx context.Context, snapshot *spatie.Snapshot) *halogen.Notification {
	if snapshot == nil {
		return halogen.NewNotification(lang.Get(ctx, "The checks are paused.")).
			Body(lang.Get(ctx, "They run again when the pause ends, or after health:resume.")).
			Status(schema.StatusWarning)
	}
	if count := len(problems(*snapshot)); count > 0 {
		return halogen.NewNotification(lang.Choice(ctx, count, ":count check needs attention.", ":count checks need attention.")).Status(schema.StatusWarning)
	}

	return halogen.NewNotification(lang.Get(ctx, "All checks pass.")).Status(schema.StatusSuccess)
}
