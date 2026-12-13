// Package admin holds the panel with its files' limits of the Go edition's
// page "Panel configuration" (docs/go/panels/configuration.md).
package admin

//#region panels/configuration/3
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
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		MaxPendingUploadBytes(64 << 20).
		FilesDisk("local").
		ExportsRetention(48 * time.Hour)
}

//#endregion panels/configuration/3
