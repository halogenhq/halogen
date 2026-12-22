package halogen

import (
	"context"
	"errors"

	"go.laravel.com/config"
	"go.laravel.com/lang"

	"halogenhq.dev/halogen/internal/doctor"
	"halogenhq.dev/halogen/internal/ssr"
)

// SSR renders the panel's pages on the server, through Inertia's server-side
// rendering (https://inertiajs.com/server-side-rendering), so that the first
// document holds the page's rows and fields rather than the panel's painted
// shell. It takes a Node process beside the application: set
// INERTIA_SSR=true, run halogen:ssr on each deploy and keep
// node bootstrap/ssr/app.js running.
//
// The dashboard, the schema pages, the resources' pages and the activity log
// render there. The guest pages, the error page and the host's own pages
// don't, nor does a component of the host's or a plugin's, whose place the
// browser fills. A page that the server can't render falls back to the
// shell, which the browser draws the page over.
//
// The renderer's package of its own gives module, which only an application
// that renders on the server then embeds, as halogenhq.dev/halogen/react/ssr
// does for React:
//
//	panel.Renderer(react.New()).SSR(ssr.Module())
//
// It is one ES module that runs on Node with no other package, and reads
// halogen.json beside itself, where halogen:ssr writes messages, the catalog
// at each panel.catalogUrl, and versions, the asset version of each panel. It
// exports serve({ host, port }), which starts Inertia's SSR server on
// 127.0.0.1:13714 unless told otherwise, and render(page), which answers
// Inertia's { head, body }, or null for a page that it leaves to the browser.
//
// Register refuses an empty module.
func (p *Panel[U]) SSR(module []byte) *Panel[U] {
	p.engine.checks.sets("SSR")
	if len(module) == 0 {
		p.engine.checks.problem(errors.New("SSR has no module to render the pages with: give it the renderer's, as in SSR(ssr.Module())"))
	}
	p.engine.ssr = module

	return p
}

// ServerRendering returns what the SSR server renders the panel's pages with,
// which halogen:ssr writes, and false for a panel without SSR. The application
// has registered the panel.
func (p *panel) ServerRendering(ctx context.Context) (ssr.Rendering, bool) {
	if len(p.ssr) == 0 {
		return ssr.Rendering{}, false
	}
	messages := map[string]map[string]string{}
	for _, locale := range p.languages.translator.Locales() {
		messages[p.catalogURLOf(ctx, locale)] = p.languages.translator.Catalog(lang.WithLocale(ctx, locale))
	}

	return ssr.Rendering{Bundle: p.ssr, Messages: messages, Version: p.version}, true
}

func (p *panel) ssrFindings(ctx context.Context) []doctor.Finding {
	cfg := config.From(ctx)
	rendering, ok := p.ServerRendering(ctx)
	if !ok || !cfg.Inertia.SSR {
		return nil
	}
	var panels ssr.Panels
	panels.Add(rendering.Messages, rendering.Version)
	if ssr.IsWritten(cfg.App.BasePath, rendering.Bundle, panels) {
		return nil
	}

	return []doctor.Finding{doctor.Advice("`bootstrap/ssr` lacks this build's pages, which SSR renders on the server, so the browser draws them: run `halogen:ssr`, then start its server again.")}
}
