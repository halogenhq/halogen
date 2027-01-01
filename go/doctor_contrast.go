package halogen

import (
	"context"
	"io/fs"
	"os"
	"strings"

	"go.laravel.com/config"

	"halogenhq.dev/halogen/internal/stylesheet"
	"halogenhq.dev/halogen/internal/themecheck"
	"halogenhq.dev/halogen/schema"
)

// The pairs that the panel's own look makes hard to read, or none where it draws the renderer's. A stylesheet on another
// origin isn't read.
func (p *panel) hardToRead(ctx context.Context) []string {
	if p.renderer == nil {
		return nil
	}
	public := os.DirFS(config.From(ctx).App.PublicPath())
	var linked []*stylesheet.Sheet
	link := func(files fs.FS, path string) {
		if content, err := fs.ReadFile(files, strings.TrimPrefix(path, "/")); err == nil {
			linked = append(linked, stylesheet.Parse(path, string(content)))
		}
	}
	for _, module := range p.loadedModules() {
		files := public
		if module.isEmbedded() {
			files = module.files
		}
		for _, path := range module.stylesheets {
			link(files, path)
		}
	}
	for _, path := range p.extensions.stylesheets {
		if strings.HasPrefix(path, "/") {
			link(public, path)
		}
	}
	colors := p.look.colors
	if p.look.theme == "" && len(p.presets) == 0 && len(linked) == 0 && colors == nil {
		return nil
	}
	files, path := p.rendererBundle.Assets, "app.css"
	if p.look.theme != "" {
		files, path = public, strings.TrimPrefix(p.look.theme, "/")
	}
	var sheets []*stylesheet.Sheet
	if content, err := fs.ReadFile(files, path); err == nil {
		sheets = append(sheets, stylesheet.Parse(path, string(content)))
	}
	for _, theme := range p.presets {
		own, _ := theme.read(p.csp.sources)
		sheets = append(sheets, own...)
	}
	sheets = append(sheets, linked...)
	modes := []schema.ThemeMode{schema.ThemeModeLight, schema.ThemeModeDark}
	if p.look.withoutSwitcher && (p.look.defaultMode == schema.ThemeModeLight || p.look.defaultMode == schema.ThemeModeDark) {
		modes = []schema.ThemeMode{p.look.defaultMode}
	}
	if colors == nil {
		colors = NewColors()
	}

	return themecheck.Contrast(sheets, tokensOf(colors, false), tokensOf(colors, true), modes...)
}
