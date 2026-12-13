// Package plugins holds the Stock alerts plugin's settings of the Go
// edition's page "Plugin registration and lifecycle"
// (docs/go/plugins/reference.md).
package plugins

//#region plugins/reference/4
import (
	"fmt"

	laravel "go.laravel.com"
)

// Settings are what the deployment decides of the plugin.
type Settings struct {
	// Threshold is the number of units that an active product has fewer of
	// in stock when it runs low.
	Threshold int
}

// Install reads the threshold from STOCK_ALERTS_THRESHOLD, 10 units unless
// the deployment sets it.
func (*StockAlerts) Install(app *laravel.Registrar) error {
	threshold := app.Env().Int("STOCK_ALERTS_THRESHOLD", 10)
	if threshold < 1 {
		return fmt.Errorf("STOCK_ALERTS_THRESHOLD is %d, but a product runs low below a number of units, such as 10", threshold)
	}
	app.Services(&Settings{Threshold: threshold})

	return nil
}

//#endregion plugins/reference/4
