// Package admin holds the examples for docs/test-and-deploy/security.md.
package admin

//#region test-and-deploy/security/csp-5
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the admin panel, whose Content Security Policy sends what it
// would refuse to the panel's log, and refuses nothing.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		ContentSecurityPolicyReportOnly().
		ContentSecurityPolicyReportToPanel()
}

//#endregion test-and-deploy/security/csp-5
