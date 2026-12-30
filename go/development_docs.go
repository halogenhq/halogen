//go:build halogen_dev_mcp

package halogen

import (
	"embed"
	"io/fs"

	"halogenhq.dev/halogen/internal/development"
)

//go:embed docs
var docs embed.FS

func init() {
	development.Docs = func() (fs.FS, error) { return fs.Sub(docs, "docs") }
}
