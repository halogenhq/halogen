// Package listeners holds the examples for docs/production/health-checks.md.
package listeners

//#region test-and-deploy/doctor/observability-3
import (
	"context"
	"log/slog"

	laravel "go.laravel.com"

	"halogenhq.dev/halogen"
)

// All registers Shop's security listeners.
var All = []laravel.Listener{laravel.Listen(ReportLockout)}

// ReportLockout flags lockouts for the team without copying the login into the alert.
func ReportLockout(ctx context.Context, e halogen.Lockout) error {
	slog.WarnContext(ctx, "Review login activity", "panel", e.Panel, "ip", e.IP)
	return nil
}

//#endregion test-and-deploy/doctor/observability-3
