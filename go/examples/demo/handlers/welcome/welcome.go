// Package welcome holds the magazine's home page, where a writer's login
// falls back and where the magazine's login sends a logged-in visitor.
package welcome

import "go.laravel.com/web"

// Show answers the home page, which draws no panel.
func Show(*web.Request) *web.Response {
	return web.View("welcome", nil)
}
