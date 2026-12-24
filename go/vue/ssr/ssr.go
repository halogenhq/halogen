// Package ssr embeds the module that renders Vue's pages on the server, some
// 3.8 MB, which only an application that imports the package then holds:
//
//	halogen.NewPanel("admin", policies.ViewPanel).
//		Renderer(vue.New()).
//		SSR(ssr.Module())
//
// dist is CI's copy of packages/vue's dist/ssr.
package ssr

import _ "embed"

//go:embed dist/ssr.js
var module []byte

// Module returns the module, which halogen:ssr writes to the application's
// bootstrap/ssr for Node to run.
func Module() []byte {
	return module
}
