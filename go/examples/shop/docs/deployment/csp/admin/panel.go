// Package admin holds a panel of the Go edition's page "Configure Content
// Security Policy" (docs/go/deployment/csp.md).
package admin

//#region deployment/csp/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the admin panel, whose Content Security Policy allows the
// images of the shop's CDN.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		ContentSecurityPolicy(func(csp *halogen.ContentSecurityPolicy) *halogen.ContentSecurityPolicy {
			return csp.Add(halogen.DirectiveImgSrc, "https://cdn.shop.example.com")
		})
}

//#endregion deployment/csp/1
