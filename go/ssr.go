package halogen

import (
	"context"
	"fmt"
	"io/fs"

	"go.laravel.com/config"

	"halogenhq.dev/halogen/internal/bundle"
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
// Register refuses a panel whose renderer's bundle has no ssr.js
// ([RendererBundle.Assets]).
func (p *Panel[U]) SSR() *Panel[U] {
	p.engine.ssr = true

	return p
}

// ServerRendering returns what the SSR server renders the panel's pages with,
// which halogen:ssr writes, and false for a panel without SSR. The application
// has registered the panel.
func (p *panel) ServerRendering() (ssr.Rendering, bool, error) {
	if !p.ssr {
		return ssr.Rendering{}, false, nil
	}
	content, err := fs.ReadFile(p.rendererBundle.Assets, ssr.File)
	if err != nil {
		return ssr.Rendering{}, false, err
	}
	messages := map[string]map[string]string{}
	for _, locale := range p.languages.translator.Locales() {
		messages[p.catalogURLOf(locale)] = p.languages.translator.Catalog(locale)
	}

	return ssr.Rendering{Bundle: content, Messages: messages, Version: p.version}, true, nil
}

func (p *panel) ssrProblems() []error {
	assets := p.rendererBundle.Assets
	if !p.ssr || assets == nil || bundle.HasFile(assets, ssr.File) {
		return nil
	}

	return []error{fmt.Errorf("halogen: the %s panel: the renderer %s's bundle has no %s, which SSR renders the pages with: update the renderer, or drop SSR", p.id, p.rendererBundle.ID, ssr.File)}
}

func (p *panel) ssrFindings(ctx context.Context) ([]doctor.Finding, error) {
	cfg := config.From(ctx)
	rendering, ok, err := p.ServerRendering()
	if !ok || !cfg.Inertia.SSR {
		return nil, err
	}
	var panels ssr.Panels
	panels.Add(rendering.Messages, rendering.Version)
	if ssr.IsWritten(cfg.App.BasePath, rendering.Bundle, panels) {
		return nil, nil
	}

	return []doctor.Finding{doctor.Advice("`bootstrap/ssr` lacks this build's pages, which SSR renders on the server, so the browser draws them: run `halogen:ssr`, then start its server again.")}, nil
}
