// Package renderers chooses what draws The Forge's panels: React, or the
// renderer that the environment's FORGE_RENDERER names, on which the browser
// suite runs the same Forge.
package renderers

import (
	"os"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	reactssr "halogenhq.dev/halogen/react/ssr"
	"halogenhq.dev/halogen/svelte"
	sveltessr "halogenhq.dev/halogen/svelte/ssr"
	"halogenhq.dev/halogen/vue"
	vuessr "halogenhq.dev/halogen/vue/ssr"
)

// Choice is a renderer with what The Forge builds for it.
type Choice struct {
	Renderer interface {
		halogen.Renderer
		halogen.ModuleTarget
	}
	// SSR renders the panels' pages on the server.
	SSR []byte
	// Extensions is the URL of the asset module with The Forge's own
	// components, written for the renderer.
	Extensions string
	// Theme is the URL of the renderer's stylesheet, compiled with the
	// utilities of those components.
	Theme string
}

// Chosen returns the renderer that FORGE_RENDERER names, React by default. It
// panics on a name that it doesn't know.
func Chosen() Choice {
	switch name := os.Getenv("FORGE_RENDERER"); name {
	case "", react.ID:
		return Choice{react.New(), reactssr.Module(), "/build/halogen-extensions/extensions.js", "/build/halogen/theme.css"}
	case vue.ID:
		return Choice{vue.New(), vuessr.Module(), "/build/vue/halogen-extensions/extensions.js", "/build/vue/halogen/theme.css"}
	case svelte.ID:
		return Choice{svelte.New(), sveltessr.Module(), "/build/svelte/halogen-extensions/extensions.js", "/build/svelte/halogen/theme.css"}
	default:
		panic("FORGE_RENDERER is " + name + ": use react, vue or svelte")
	}
}
