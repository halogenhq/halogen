package halogen

import (
	"fmt"
	"reflect"

	laravel "go.laravel.com"
	"go.laravel.com/auth"

	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/schema"
)

// Plugin adds resources, pages, navigation items, render hooks, widgets,
// asset modules and the sources of the Content Security Policy that its
// content needs to the panels whose users are U, under an ID of its own:
//
//	type Redirects struct{ group i18n.Label }
//
//	func New() *Redirects { return &Redirects{} }
//
//	func (r *Redirects) NavigationGroup[T i18n.Words](group T) *Redirects {
//		r.group = i18n.LabelOf(group)
//		return r
//	}
//
//	func (*Redirects) ID() string { return "redirects" }
//
//	func (*Redirects) Schema() int { return 1 }
//
//	func (r *Redirects) Register(panel *halogen.Panel[models.User]) {
//		panel.Resources(redirects().NavigationGroup(r.group))
//	}
//
// The value is the plugin's own builder, one per panel: what the
// application decides in code, such as the group that files the plugin's
// items. What the deployment decides is the plugin's configuration, which
// it reads from the environment in its Install, as a Laravel for Go package
// does. A host installs it with go get and the panel's Plugins alone.
type Plugin[U auth.Authenticatable] interface {
	// ID returns the plugin's ID, unique among the panel's plugins, in kebab
	// case, such as redirects.
	ID() string
	// Schema returns the version of the schema that the plugin's prebuilt
	// bundle was built for, the version of the @halogenhq/core that built
	// it: a plugin whose bundle predates a schema change never draws a page.
	Schema() int
	// Register adds what the plugin brings to panel with the panel's own
	// setters, as Plugins adds it. It adds to the host's settings with the
	// setters that add, such as Resources, NavigationGroups, RenderHooks and
	// ContentSecurityPolicy, and sets a setting of one value, such as
	// Density, only where the host leaves it: the panel fails to boot,
	// naming the plugin, when the host or another plugin set it too.
	Register(panel *Panel[U])
}

type anyPlugin interface {
	ID() string
	Schema() int
}

// PluginInstaller is a plugin that brings the application what reaches past
// its panels: its configuration, read from the environment, its
// migrations, listeners, jobs, commands and services. The panel that first
// adds the plugin calls Install once per application, as its Register runs,
// so that two panels that add it never register a migration or a listener
// twice:
//
//	func (r *Redirects) Install(app *laravel.Registrar) error {
//		status := app.Env().Int("REDIRECTS_STATUS", 301)
//		if status < 300 || status > 399 {
//			return fmt.Errorf("REDIRECTS_STATUS is %d: set a redirect's status", status)
//		}
//		app.Services(&Config{Status: status})
//		app.Migrations(migrations...)
//		app.Listeners(prune{})
//		return nil
//	}
//
// The plugin's pages, handlers and jobs then read the configuration with
// laravel.ServicesOf, and its value with PluginOf. An error stops the
// application's startup, naming the panel and the plugin. A problem that app
// itself finds, such as a services type that another package has, names the
// panel alone, unless Install registers through app.Packages, with a package
// of the plugin's own.
type PluginInstaller interface {
	Install(app *laravel.Registrar) error
}

// Plugins adds plugins to the panel, in their order, each registering what
// it brings at once, as Filament's plugin does. The panel fails to boot,
// naming the plugin, when two plugins share an ID, when a plugin is added
// twice, when its ID isn't in kebab case or it was built for another schema
// version, which keeps it from adding anything, and with any problem of what
// it adds. Its Register then installs each PluginInstaller in the
// application.
func (p *Panel[U]) Plugins(plugins ...Plugin[U]) *Panel[U] {
	for _, plugin := range plugins {
		p.engine.install(plugin, func() { plugin.Register(p) })
	}

	return p
}

func (p *panel) install(plugin anyPlugin, register func()) {
	id, name := plugin.ID(), reflect.TypeOf(plugin).String()
	for _, other := range p.checks.plugins {
		if other.id != id {
			continue
		}
		if other.name == name {
			p.checks.problem(fmt.Errorf("the %s plugin (%s) is added twice: add it once", id, name))
		} else {
			p.checks.problem(fmt.Errorf("the plugins %s and %s share the ID %s: give each its own", other.name, name, id))
		}
		return
	}
	if !names.IsKebab(id) {
		p.checks.problem(fmt.Errorf("the plugin %s's ID %q isn't in kebab case: use lowercase letters and digits between single dashes, such as redirects", name, id))
		return
	}
	p.checks.plugins = append(p.checks.plugins, installedPlugin{id: id, name: name, value: plugin, schema: plugin.Schema()})
	index := len(p.checks.plugins) - 1
	if built := plugin.Schema(); built != schema.VersionNumber {
		p.checks.problem(fmt.Errorf("the %s plugin (%s) was built for schema version %d, but this Halogen's is version %d: update it to a release built for version %d", id, name, built, schema.VersionNumber, schema.VersionNumber))
		return
	}
	installed := &p.checks.plugins[index]
	installed.resources[0], installed.hooks[0], installed.pages[0] = len(p.resources), len(p.renderHooks), len(p.customPages)
	outer := p.checks.plugin
	p.checks.plugin = &installedPlugin{id: id}
	register()
	p.checks.plugin = outer
	installed = &p.checks.plugins[index]
	installed.resources[1], installed.hooks[1], installed.pages[1] = len(p.resources), len(p.renderHooks), len(p.customPages)
}

// HasPlugin reports whether the panel added a plugin of type P, as a plugin
// that builds on another checks for it.
func (p *Panel[U]) HasPlugin[P any]() bool {
	_, ok := pluginIn[P](p.engine.pluginValues())

	return ok
}

// PluginIDs returns the IDs of the panel's plugins, in the order they were
// added.
func (p *Panel[U]) PluginIDs() []string {
	return p.engine.pluginIDs()
}

func (p *panel) pluginIDs() []string {
	ids := make([]string, 0, len(p.checks.plugins))
	for _, plugin := range p.checks.plugins {
		ids = append(ids, plugin.id)
	}

	return ids
}

func (p *panel) pluginValues() []any {
	values := make([]any, 0, len(p.checks.plugins))
	for _, plugin := range p.checks.plugins {
		values = append(values, plugin.value)
	}

	return values
}

func pluginIn[P any](values []any) (P, bool) {
	for _, value := range values {
		if plugin, ok := value.(P); ok {
			return plugin, true
		}
	}
	var none P

	return none, false
}
