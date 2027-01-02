package halogen

import (
	"context"
	"errors"
	"fmt"
	"io/fs"
	"net/url"
	"os"
	"slices"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/routing"

	"halogenhq.dev/halogen/internal/assets"
	"halogenhq.dev/halogen/internal/bundle"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/signature"
)

// PluginBooter is a plugin with work to do once the panel passes its
// checks, with the panel as its setters and its plugins made it, such as
// refusing a setting that the panel's path makes unsafe or requiring a
// plugin that it builds on. Boot runs for each panel that adds the plugin,
// as the panel registers, after its plugins installed. Only one panel's
// value installs, so app's Env and Config give every panel's value the
// deployment's settings. An error stops the application's startup.
type PluginBooter interface {
	Boot(app *laravel.Registrar, panel PanelInfo) error
}

// PluginSettings is a plugin whose value, configured in code, may be
// invalid: CheckSettings reports what is wrong with it, among the panel's
// boot problems, so that halogentest.AssertPanelBoots finds it too. A
// setting of the deployment's that is invalid is its Install's error.
type PluginSettings interface {
	CheckSettings() error
}

type panelExtensions struct {
	boot               []func(PanelInfo) error
	routes, members    []func(*routing.Router)
	stylesheets, links []string
	prune              []prunePart
}

type prunePart struct {
	name  string
	prune func(context.Context) (int64, error)
}

// OnBoot runs after the installed plugins boot. An error stops registration.
func (p *Panel[U]) OnBoot(boot func(PanelInfo) error) *Panel[U] {
	p.engine.extensions.boot = append(p.engine.extensions.boot, boot)
	return p
}

// OnPrune adds a part to the panel's Prune, which halogen:prune and the
// panel's hourly task run: prune deletes what is old and returns how many it
// deleted, and name says what they are, as in "webhook deliveries".
func (p *Panel[U]) OnPrune(name string, prune func(context.Context) (int64, error)) *Panel[U] {
	p.engine.extensions.prune = append(p.engine.extensions.prune, prunePart{name, prune})
	return p
}

func (p *panel) pruneExtensions(ctx context.Context, deleted func(name string, count int64)) error {
	var failed []error
	for _, part := range p.extensions.prune {
		count, err := part.prune(ctx)
		if err != nil {
			failed = append(failed, fmt.Errorf("the %s couldn't be deleted: %w", part.name, err))
			continue
		}
		deleted(part.name, count)
	}
	return errors.Join(failed...)
}

func (p *panel) bootExtensions(app *laravel.Registrar) error {
	info := p.Info()
	for _, plugin := range p.checks.plugins {
		if b, ok := plugin.value.(PluginBooter); ok {
			if err := b.Boot(app, info); err != nil {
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
	p.engine.extensions.routes = append(p.engine.extensions.routes, register)
	return p
}

// AuthenticatedRoutes adds routes behind the same gates as the panel's pages.
func (p *Panel[U]) AuthenticatedRoutes(register func(*routing.Router)) *Panel[U] {
	p.engine.extensions.members = append(p.engine.extensions.members, register)
	return p
}

func (p *panel) extensionRoutes(route, member *routing.Router) {
	for _, register := range p.extensions.routes {
		route.Group(register)
	}
	for _, register := range p.extensions.members {
		member.Group(register)
	}
}

// Stylesheet links the stylesheet at path from every page, after the asset
// modules' own: a path of the public directory, such as /build/print.css,
// which the page loads at its content hash and the panel serves compressed,
// as its Theme, or a URL of an origin that the panel's policy allows in
// style-src.
func (p *Panel[U]) Stylesheet(path string) *Panel[U] {
	p.engine.extensions.stylesheets = append(p.engine.extensions.stylesheets, path)
	return p
}

func (p *panel) extensionProblems() []error {
	problems := append(p.themeProblems(), p.iconSetProblems()...)
	for _, plugin := range p.checks.plugins {
		if settings, ok := plugin.value.(PluginSettings); ok {
			if err := settings.CheckSettings(); err != nil {
				problems = append(problems, callsite.Within(fmt.Sprintf("halogen: the %s panel's %s plugin settings", p.id, plugin.id), err))
			}
		}
		for _, problem := range []string{
			signature.Mismatch[PluginInstaller](plugin.value, "Install(app *laravel.Registrar) error"),
			signature.Mismatch[PluginBooter](plugin.value, "Boot(app *laravel.Registrar, panel halogen.PanelInfo) error"),
			signature.Mismatch[PluginSettings](plugin.value, "CheckSettings() error"),
		} {
			if problem != "" {
				problems = append(problems, fmt.Errorf("halogen: the %s panel's %s plugin has %s", p.id, plugin.id, problem))
			}
		}
	}
	for _, path := range p.extensions.stylesheets {
		link, err := url.Parse(path)
		if err == nil && !strings.Contains(path, "\\") && link.User == nil {
			if strings.HasPrefix(path, "/") && fs.ValidPath(path[1:]) && !strings.ContainsAny(path, "?#") {
				continue
			}
			if (link.Scheme == "https" || link.Scheme == "http") && link.Host != "" && slices.Contains(p.csp.sources[string(DirectiveStyleSrc)], link.Scheme+"://"+link.Host) {
				continue
			}
		}
		problems = append(problems, fmt.Errorf("halogen: the %s panel's stylesheet %q needs a path in the public directory or an origin allowed by style-src", p.id, path))
	}
	return problems
}

func (p *panel) loadStylesheets(public string) error {
	p.extensions.links = nil
	for _, path := range p.extensions.stylesheets {
		link := path
		if strings.HasPrefix(path, "/") {
			content, err := fs.ReadFile(os.DirFS(public), path[1:])
			if err != nil {
				return fmt.Errorf("halogen: the %s panel's stylesheet %s: %w", p.id, path, err)
			}
			link += "?id=" + bundle.ContentHash(content)
		}
		p.extensions.links = append(p.extensions.links, link)
	}
	return nil
}

func (p *panel) stylesheetLinks(ctx context.Context, modules []string) (moduleLinks, own []string) {
	for _, link := range modules {
		if !slices.Contains(moduleLinks, link) {
			moduleLinks = append(moduleLinks, link)
		}
	}
	for _, path := range p.extensions.links {
		if link := assets.CurrentURL(ctx, path); !slices.Contains(moduleLinks, link) && !slices.Contains(own, link) {
			own = append(own, link)
		}
	}
	return moduleLinks, own
}
