package admin

import (
	"halogenhq.dev/halogen"

	reports "shop/docs/widgets/dashboards/reports"
	"shop/models"
)

// ReadReports lets the admins read the reports, as the reader's package holds it.
var ReadReports = reports.ReadReports

var panels = halogen.For[models.User]()
