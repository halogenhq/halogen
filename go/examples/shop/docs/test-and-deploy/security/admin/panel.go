// Package admin holds the examples for docs/production/security.md.
package admin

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
		//#region test-and-deploy/security/csp-1
		ContentSecurityPolicy(halogen.DirectiveImgSrc, "https://cdn.shop.example.com")
	//#endregion test-and-deploy/security/csp-1
}
