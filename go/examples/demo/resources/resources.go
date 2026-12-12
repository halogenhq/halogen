// Package resources embeds The Forge's views.
package resources

import (
	"embed"
	"io/fs"
)

//go:embed views
var files embed.FS

// Views are the views in resources/views.
var Views, _ = fs.Sub(files, "views")
