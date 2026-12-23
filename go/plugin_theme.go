package halogen

import (
	"fmt"
	"io/fs"
	"slices"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/view"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/assets"
	"halogenhq.dev/halogen/internal/bundle"
	"halogenhq.dev/halogen/internal/csp"
	"halogenhq.dev/halogen/internal/stylesheet"
	"halogenhq.dev/halogen/schema"
)

const themeStylesheet = "theme.css"

// Theme is a theme that a Go module ships: a stylesheet of overrides of the
// design tokens under :root, .dark and each [data-halogen-density], with
// rules on the frozen data-halogen-* hooks, and the fonts and images that
// it loads, all embedded in the module, which a panel layers over the
// renderer's stylesheet with ThemePreset:
//
//	//go:embed all:dist
//	var dist embed.FS
//
//	func Soft() *halogen.Theme {
//		files, _ := fs.Sub(dist, "dist")
//		return halogen.NewTheme("soft-theme", 3, files).Density(schema.DensityCompact).
//			Colors(halogen.NewColors().Primary("#7c3aed"))
//	}
//
// A theme brings no components and no script.
type Theme struct {
	id       string
	contract int
	files    fs.FS
	density  schema.Density
	colors   *Colors
}

// NewTheme returns the theme id, a plain name of its own such as
// soft-theme, which targets the version contract of the theme contract: the
// design tokens that it may set and the frozen data-halogen-* hooks that
// its rules may select. Write the version as a literal, such as 1, since the
// panel's Register refuses a theme for another version than its own.
//
// The files hold theme.css, its stylesheet, and the fonts, images and
// stylesheets that it loads by paths relative to it. The panel serves them
// at /vendor/<id>/, and fails to boot when the theme loads a file that they
// lack, one of the application's public directory, or one of an origin that
// the panel's Content Security Policy doesn't allow.
func NewTheme(id string, contract int, files fs.FS) *Theme {
	return &Theme{id: id, contract: contract, files: files}
}

// Density sets the panel's density, unless the panel sets one with its
// Density.
func (t *Theme) Density(density schema.Density) *Theme {
	t.density = density

	return t
}

// Colors sets the colors that the theme derives from its brand colors,
// which apply after its stylesheet and before the panel's own Colors, each
// of which replaces the theme's.
func (t *Theme) Colors(colors *Colors) *Theme {
	t.colors = colors

	return t
}

// ThemePreset layers theme over the renderer's stylesheet, or the host's
// Theme, in the order the panel adds its presets, before the panel's own
// colors and fonts. A preset added twice layers once.
func (p *Panel[U]) ThemePreset(theme *Theme) *Panel[U] {
	if !slices.ContainsFunc(p.engine.presets, func(other *Theme) bool { return other == theme || other.id == theme.id }) {
		p.engine.presets = append(p.engine.presets, theme)
	}
	if theme.colors != nil {
		for _, problem := range theme.colors.problems {
			p.engine.checks.problem(fmt.Errorf("the %s theme's colors: %w", theme.id, problem))
		}
	}

	return p
}

// What keeps a panel whose policy has sources from drawing the theme, and the stylesheets that it loads.
func (t *Theme) read(sources map[string][]string) ([]*stylesheet.Sheet, []string) {
	var problems []string
	if !bundle.IsPlainName(t.id) || t.id == "halogen" || strings.HasPrefix(t.id, "halogen-") {
		problems = append(problems, fmt.Sprintf("its ID %q isn't a plain name of its own, such as soft-theme: name it after its module, outside Halogen's halogen and its renderers' halogen-<id>", t.id))
	}
	if t.contract != bundle.ThemeContract {
		fix := fmt.Sprintf("update the theme to its release for version %d", bundle.ThemeContract)
		if t.contract > bundle.ThemeContract {
			fix = fmt.Sprintf("update Halogen to a release that draws version %d, or take the theme's release for version %d", t.contract, bundle.ThemeContract)
		}
		problems = append(problems, fmt.Sprintf("it targets version %d of the theme contract, but this Halogen draws version %d: %s", t.contract, bundle.ThemeContract, fix))
	}
	if t.files == nil || !bundle.HasFile(t.files, themeStylesheet) {
		return nil, append(problems, fmt.Sprintf("its files have no %s: embed the directory that holds it", themeStylesheet))
	}
	sheets, unserved := stylesheet.Read(t.files, themeStylesheet, func(directive, url string) bool { return csp.Allows(sources, directive, url) })

	return sheets, append(problems, unserved...)
}

func (p *panel) themeProblems() []error {
	var problems []error
	for _, theme := range p.presets {
		_, own := theme.read(p.csp.sources)
		for _, problem := range own {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's theme %s: %s", p.id, theme.id, problem))
		}
		if slices.ContainsFunc(p.look.modules, func(module *AssetModule) bool { return module.isEmbedded() && module.namespace == theme.id }) {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's theme %s takes the namespace of an asset module: give one of them another", p.id, theme.id))
		}
	}

	return problems
}

// The presets' colors go under the panel's own, and their density only where the panel sets none.
func (p *panel) registerThemes(app *laravel.Registrar) ([]string, error) {
	hashes := make([]string, 0, len(p.presets))
	var colors []*Colors
	for _, theme := range p.presets {
		sheets, _ := theme.read(p.csp.sources)
		for _, sheet := range sheets {
			content, err := fs.ReadFile(theme.files, sheet.Path)
			if err != nil {
				return nil, fmt.Errorf("halogen: the %s panel's theme %s: %w", p.id, theme.id, err)
			}
			hashes = append(hashes, bundle.ContentHash(content))
		}
		assets.Serve(app, theme.id, "theme", theme.files)
		if theme.colors != nil {
			colors = append(colors, theme.colors)
		}
		if theme.density != "" && !p.checks.isSet("Density") {
			p.shell.brand.Density = theme.density
		}
	}
	if len(colors) > 0 {
		p.look.colors = layeredColors(append(colors, p.look.colors)...)
	}

	return hashes, nil
}

func (p *panel) themeLinks(r *web.Request) []string {
	links := make([]string, 0, len(p.presets))
	for _, theme := range p.presets {
		links = append(links, view.VendorAsset(r, theme.id, themeStylesheet))
	}

	return links
}

func layeredColors(layers ...*Colors) *Colors {
	layered := NewColors()
	for _, layer := range layers {
		if layer == nil {
			continue
		}
		for i, name := range layer.names {
			if at := slices.Index(layered.names, name); at >= 0 {
				layered.names, layered.palettes = slices.Delete(layered.names, at, at+1), slices.Delete(layered.palettes, at, at+1)
			}
			layered.names, layered.palettes = append(layered.names, name), append(layered.palettes, layer.palettes[i])
		}
	}

	return layered
}
