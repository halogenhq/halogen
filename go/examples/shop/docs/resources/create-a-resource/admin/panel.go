// Package admin holds what make:halogen-resource Customer --generate writes
// over Shop's customers, of the Go edition's page "Define and register a
// resource" (docs/go/resources/create-a-resource.md).
package admin

//#region resources/create-a-resource/4
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the admin panel at /admin, with the customers.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Resources(Customers())
}

//#endregion resources/create-a-resource/4

var panels = halogen.For[models.User]()

type (
	// Resource is a resource of the records M in this package's panel.
	Resource[M any] = halogen.Resource[M, models.User]
	// Policy is what the panel's users may do with the records M.
	Policy[M any] = halogen.Policy[M, models.User]
)
