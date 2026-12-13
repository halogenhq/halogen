package halogen

import (
	"fmt"
	"io/fs"
	"net/url"
	"os"
	"slices"
	"strings"

	"go.laravel.com/routing"
)

// PanelInfo gives a boot callback the final identity and mount point of its panel.
type PanelInfo struct {
	ID        string
	Path      string
	BrandName string
	// Renderer is the renderer that draws the panel, nil for none.
	Renderer Renderer
}

// Info returns the panel's identity, mount point and renderer as its
// builder has them, which the generators read the renderer from.
func (p *Panel[U]) Info() PanelInfo {
	return PanelInfo{ID: p.id, Path: p.path, BrandName: p.brandName, Renderer: p.renderer}
}

// PluginBooter is a plugin with work to do after the panel passes its checks.
type PluginBooter interface {
	Boot(PanelInfo) error
}

// PluginSettings is a plugin with required deployment settings. CheckSettings
// reports missing or invalid settings both at registration and in panel tests.
type PluginSettings interface {
	CheckSettings() error
}

type panelExtensions struct {
	boot               []func(PanelInfo) error
	routes, members    []func(*routing.Router)
	stylesheets, links []string
}

// OnBoot runs after the installed plugins boot. An error stops registration.
func (p *Panel[U]) OnBoot(boot func(PanelInfo) error) *Panel[U] {
	p.extensions.boot = append(p.extensions.boot, boot)
	return p
}

func (p *Panel[U]) bootExtensions() error {
	info := p.Info()
	for _, plugin := range p.checks.plugins {
		if b, ok := plugin.value.(PluginBooter); ok {
			if err := b.Boot(info); err != nil {
				return fmt.Errorf("halogen: the %s panel's %s plugin: %w", p.id, plugin.id, err)
			}
		}
	}
	for _, boot := range p.extensions.boot {
		if err := boot(info); err != nil {
			return fmt.Errorf("halogen: the %s panel: %w", p.id, err)
		}
	}
	return nil
}

// Routes adds routes for guests and members under the panel's path and middleware.
func (p *Panel[U]) Routes(register func(*routing.Router)) *Panel[U] {
	p.extensions.routes = append(p.extensions.routes, register)
	return p
}

// AuthenticatedRoutes adds routes behind the same gates as the panel's pages.
func (p *Panel[U]) AuthenticatedRoutes(register func(*routing.Router)) *Panel[U] {
	p.extensions.members = append(p.extensions.members, register)
	return p
}

func (p *Panel[U]) extensionRoutes(route, member *routing.Router) {
	for _, register := range p.extensions.routes {
		route.Group(register)
	}
	for _, register := range p.extensions.members {
		member.Group(register)
	}
}

// Stylesheet loads a local stylesheet or one from an allowed origin after the asset modules' styles.
func (p *Panel[U]) Stylesheet(path string) *Panel[U] {
	p.extensions.stylesheets = append(p.extensions.stylesheets, path)
	return p
}

func (p *Panel[U]) extensionProblems() []error {
	var problems []error
	for _, plugin := range p.checks.plugins {
		if settings, ok := plugin.value.(PluginSettings); ok {
			if err := settings.CheckSettings(); err != nil {
				problems = append(problems, fmt.Errorf("halogen: the %s panel's %s plugin settings: %w", p.id, plugin.id, err))
			}
		}
	}
	for _, path := range p.extensions.stylesheets {
		link, err := url.Parse(path)
		if err == nil && !strings.Contains(path, "\\") && link.User == nil {
			if strings.HasPrefix(path, "/") && fs.ValidPath(path[1:]) && !strings.ContainsAny(path, "?#") {
				continue
			}
			if (link.Scheme == "https" || link.Scheme == "http") && link.Host != "" && slices.Contains(p.csp.sources[DirectiveStyleSrc], link.Scheme+"://"+link.Host) {
				continue
			}
		}
		problems = append(problems, fmt.Errorf("halogen: the %s panel's stylesheet %q needs a path in the public directory or an origin allowed by style-src", p.id, path))
	}
	return problems
}

func (p *Panel[U]) loadStylesheets(public string) error {
	p.extensions.links = nil
	for _, path := range p.extensions.stylesheets {
		link := path
		if strings.HasPrefix(path, "/") {
			content, err := fs.ReadFile(os.DirFS(public), path[1:])
			if err != nil {
				return fmt.Errorf("halogen: the %s panel's stylesheet %s: %w", p.id, path, err)
			}
			link += "?id=" + contentHash(content)
		}
		p.extensions.links = append(p.extensions.links, link)
	}
	return nil
}

func (p *Panel[U]) stylesheetLinks(modules []string) []string {
	var links []string
	for _, link := range append(modules, p.extensions.links...) {
		if !slices.Contains(links, link) {
			links = append(links, link)
		}
	}
	return links
}
