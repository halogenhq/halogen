// Package styleguide holds the magazine's house style, which the staff
// panel's user menu opens for whoever writes and edits.
package styleguide

import "go.laravel.com/web"

// Show answers the house style's page, which draws no panel.
func Show(*web.Request) *web.Response {
	return web.View("style-guide", nil)
}
