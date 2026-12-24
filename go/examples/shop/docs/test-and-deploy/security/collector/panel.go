// Package admin holds the examples for docs/production/security.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel sends what its Content Security Policy refuses to a reporting service.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region production/security/report-to
		ContentSecurityPolicyReportTo("https://reports.example.com/csp")
	//#endregion production/security/report-to
}
