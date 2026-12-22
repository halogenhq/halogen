package admin

//#region test-and-deploy/workers/files-6
import (
	"time"

	"halogenhq.dev/halogen"

	"shop/models"
)

// KeepReports keeps exports and failed import rows for thirty days.
func KeepReports(panel *halogen.Panel[models.User]) {
	panel.ExportsRetention(30 * 24 * time.Hour)
}

//#endregion test-and-deploy/workers/files-6
