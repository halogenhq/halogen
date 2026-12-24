// Package admin holds the examples for docs/production/health-checks.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel answers /admin/ready with the doctor's checks.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region test-and-deploy/doctor/18
		ReadinessRoute()
	//#endregion test-and-deploy/doctor/18
}
