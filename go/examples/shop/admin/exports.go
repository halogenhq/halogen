package admin

import (
	"halogenhq.dev/halogen/export"

	"shop/models"
)

func ordersExport(*models.Order) *export.Exporter {
	return export.New()
}
