// Package admin holds a panel of the Go edition's page "Configure Content
// Security Policy" (docs/go/deployment/csp.md).
package admin

//#region deployment/csp/5
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the admin panel, whose Content Security Policy sends what it
// would refuse to the panel's log, and refuses nothing.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		ContentSecurityPolicy(func(csp *halogen.ContentSecurityPolicy) *halogen.ContentSecurityPolicy {
			return csp.ReportOnly().ReportToPanel()
		})
}

//#endregion deployment/csp/5
