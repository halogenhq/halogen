package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel configures the shop's admin area.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region test-and-deploy/workers/files-3
		FilesDisk("local")
	//#endregion test-and-deploy/workers/files-3
}

//#region test-and-deploy/workers/files-5

// LimitUploads caps the team's pending uploads per person.
func LimitUploads(panel *halogen.Panel[models.User]) {
	panel.MaxPendingUploadBytes(200 * 1024 * 1024)
}

//#endregion test-and-deploy/workers/files-5

var panels = halogen.For[models.User]()
