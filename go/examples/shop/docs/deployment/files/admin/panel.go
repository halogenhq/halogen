package admin

//#region deployment/files/3
import (
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel configures the shop's admin area.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		FilesDisk("local")
}

//#endregion deployment/files/3

//#region deployment/files/5

// LimitUploads caps the team's pending uploads per person.
func LimitUploads(panel *halogen.Panel[models.User]) {
	panel.MaxPendingUploadBytes(200 * 1024 * 1024)
}

//#endregion deployment/files/5

//#region deployment/files/6

// KeepReports keeps exports and failed import rows for thirty days.
func KeepReports(panel *halogen.Panel[models.User]) {
	panel.ExportsRetention(30 * 24 * time.Hour)
}

//#endregion deployment/files/6

var panels = halogen.For[models.User]()
