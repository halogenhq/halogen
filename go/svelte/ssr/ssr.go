// Package ssr embeds the module that renders Svelte's pages on the server, some
// 2.6 MB, which only an application that imports the package then holds:
//
//	halogen.NewPanel("admin", policies.ViewPanel).
//		Renderer(svelte.New()).
//		SSR(ssr.Module())
//
// dist is CI's copy of packages/svelte's dist/ssr.
package ssr

import _ "embed"

//go:embed dist/ssr.js
var module []byte

// Module returns the module, which halogen:ssr writes to the application's
// bootstrap/ssr for Node to run.
func Module() []byte {
	return module
}
