package halogen

import (
	"crypto/sha256"
	"encoding/hex"
	"fmt"
	"io/fs"
)

// Renderer draws a panel's pages in the browser from the schema and props
// that the panel sends: a bundle that a renderer's package embeds, such as
// react.New() of halogenhq.dev/halogen/react. The application lists the
// renderer in laravel.Options.Packages, which serves its bundle at
// /vendor/halogen-<id>/, and the panel's pages load it from there.
type Renderer interface {
	// ID names the renderer, such as "react", and its bundle's vendor
	// namespace, halogen-react.
	ID() string
	// Assets returns the built bundle: app.js, app.css, fonts.css and Vite's
	// manifest.json, beside the chunks they load.
	Assets() fs.FS
}

// bundleFiles are the files of a renderer's bundle that a page loads, whose
// content says which build of the bundle it is.
var bundleFiles = []string{"app.js", "app.css", "fonts.css", "manifest.json"}

// vendorNamespace returns the namespace that the application serves the
// renderer's bundle under.
func vendorNamespace(renderer Renderer) string {
	return "halogen-" + renderer.ID()
}

// bundleVersion returns the content hash of the renderer's bundle, the
// panel's Inertia asset version: a deploy that changes the bundle reloads
// the pages that browsers have open.
func bundleVersion(renderer Renderer) (string, error) {
	hash := sha256.New()
	for _, name := range bundleFiles {
		content, err := fs.ReadFile(renderer.Assets(), name)
		if err != nil {
			return "", fmt.Errorf("its bundle has no %s: %w", name, err)
		}
		hash.Write(content)
	}

	return hex.EncodeToString(hash.Sum(nil))[:16], nil
}
