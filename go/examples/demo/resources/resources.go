// Package resources embeds The Forge's views and its Vietnamese messages of
// Halogen's, laid out as the Rust edition's resources directory is.
package resources

import (
	"embed"
	"io/fs"
)

//go:embed views
var files embed.FS

// Views are the views in resources/views.
var Views, _ = fs.Sub(files, "views")

// Vietnamese is the Vietnamese message of each of Halogen's, a copy of the
// Rust edition's resources/lang/halogen/vi.json, which the admin panel and
// the contributors' portal speak.
//
//go:embed lang/halogen/vi.json
var Vietnamese []byte
