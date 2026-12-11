// Package admin is The Forge's admin panel, where the magazine's staff run
// its titles: the newsroom's posts, sections and tags, as far as Halogen's Go
// edition declares them. The coverage map in the module's README names what
// the Rust edition's panel has that this one doesn't yet, with the phase that
// brings it.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"demo/models"
	"demo/policies"
)

// Panel returns the admin panel at /admin, which every staff member enters,
// named after the application, APP_NAME. Each title's pages are under its
// slug, as /admin/forge, and a staff member opens the titles they work for
// alone. The panel names each staff member with their role, which tells a
// section editor from a writer in the user menu.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		UserNameFunc(func(u *models.User) string { return u.Name + " (" + u.Role.Label() + ")" }).
		Tenant[models.Publication]().
		Resources(Posts(), Categories(), Tags())
}
