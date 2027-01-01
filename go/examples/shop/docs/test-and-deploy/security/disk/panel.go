// Package admin holds the examples for docs/production/security.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel allows the addresses that serve the files of the shop's bucket.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region production/security/disk
		ContentSecurityPolicyDisk("s3")
	//#endregion production/security/disk
}
