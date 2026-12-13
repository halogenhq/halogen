// Package admin holds the panel with its readiness probe, of the Go
// edition's page "Check a release with halogen:doctor"
// (docs/go/deployment/doctor.md).
package admin

//#region deployment/doctor/18
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel answers /admin/ready with the doctor's checks.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		ReadinessRoute()
}

//#endregion deployment/doctor/18
