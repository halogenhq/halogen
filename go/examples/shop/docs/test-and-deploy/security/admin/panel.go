// Package admin holds the examples for docs/test-and-deploy/security.md.
package admin

//#region test-and-deploy/security/csp-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the admin panel, whose Content Security Policy allows the
// images of the shop's CDN.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		ContentSecurityPolicy(halogen.DirectiveImgSrc, "https://cdn.shop.example.com")
}

//#endregion test-and-deploy/security/csp-1
