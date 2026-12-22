// Package admin contains the examples for docs/customization/render-hooks.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// PriceNoteProps is what the price note receives.
type PriceNoteProps struct {
	Text string `json:"text"`
}

// PriceNote returns the render hook in which the PriceNote component of the
// asset module renders.
func PriceNote(hook schema.RenderHook) *halogen.RenderHook[models.User] {
	return panels.NewRenderHook(hook, "PriceNote")
}
