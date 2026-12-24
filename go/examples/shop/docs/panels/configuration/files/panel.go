// Package admin holds the panel with its files' limits for
// docs/reference/panel-methods.md.
package admin

import (
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel keeps 64 MiB of each user's unsaved uploads on the private local
// disk, and its exports for two days.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/configuration/3
		MaxPendingUploadBytes(64 << 20).
		FilesDisk("local").
		ExportsRetention(48 * time.Hour)
	//#endregion panels/configuration/3
}
