package plugins

import (
	"halogenhq.dev/halogen"

	"shop/models"
)

// StockAlerts is the plugin whose settings Install reads.
type StockAlerts struct{}

func (*StockAlerts) ID() string { return "stock-alerts" }

func (*StockAlerts) Schema() int { return 1 }

func (*StockAlerts) Register(*halogen.Panel[models.User]) {}
