// Package plugins contains the examples for docs/plugins/build-a-plugin.md.
package plugins

//#region extending/build-a-plugin/on-prune
import (
	"context"

	"go.laravel.com/date"
	"go.laravel.com/db"

	"halogenhq.dev/halogen"

	"shop/models"
)

// StockAlerts keeps the emails that it sent for 30 days.
type StockAlerts struct{}

func (StockAlerts) ID() string { return "stock-alerts" }

func (StockAlerts) Schema() int { return 1 }

func (StockAlerts) Register(panel *halogen.Panel[models.User]) {
	panel.OnPrune("stock alert emails", func(ctx context.Context) (int64, error) {
		return db.Table("stock_alert_emails").WhereLt("sent_at", date.Now(ctx).AddDate(0, 0, -30)).Delete(ctx)
	})
}

//#endregion extending/build-a-plugin/on-prune
