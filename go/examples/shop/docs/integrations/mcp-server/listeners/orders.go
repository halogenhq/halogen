// Package listeners holds the examples for docs/ai-and-api/mcp-server.md.
package listeners

//#region integrations/mcp-server/tool-called
import (
	"context"
	"log/slog"

	laravel "go.laravel.com"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
)

// All registers Shop's listeners.
var All = []laravel.Listener{laravel.Listen(ReportLargeRead)}

// ReportLargeRead tells the team of an AI app that reached many orders at once.
func ReportLargeRead(ctx context.Context, e halogen.AIToolCalled) error {
	if e.Origin.Kind == schema.ActivityOriginKindMCP && e.Resource == "orders" && e.Records > 20 {
		slog.WarnContext(ctx, "An AI app reached many orders", "app", e.Origin.Client, "user", e.Actor, "records", e.Records)
	}
	return nil
}

//#endregion integrations/mcp-server/tool-called
