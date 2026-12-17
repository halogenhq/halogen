package admin

import (
	"context"

	"go.laravel.com/httpclient"
)

// deliveries is the loaded column's function on
// docs/go/tables/relationship-columns.md, which the loaded entry shares.
func deliveries(ctx context.Context, numbers []string) (map[string]string, error) {
	return httpclient.JSON(numbers).PostJSON[map[string]string](ctx, "https://api.carrier.example/tracking")
}
