// Package lang embeds The Forge's translations, which CI copies from
// examples/forge/lang.
package lang

import "embed"

// Files are the languages' files, such as vi.json.
//
//go:embed *.json
var Files embed.FS
