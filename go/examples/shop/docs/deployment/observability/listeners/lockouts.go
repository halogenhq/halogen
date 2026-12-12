// Package listeners holds the audit example for "Trace requests and audit security".
package listeners

//#region deployment/observability/3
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

//#endregion deployment/observability/3
