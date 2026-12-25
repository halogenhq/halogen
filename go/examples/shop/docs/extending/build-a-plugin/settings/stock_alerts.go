// Package plugins contains the settings of docs/plugins/build-a-plugin.md and
// docs/reference/configuration.md.
package plugins

//#region extending/build-a-plugin/reference-4
//#region reference/configuration/1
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

//#endregion reference/configuration/1
//#endregion extending/build-a-plugin/reference-4
