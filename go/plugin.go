package halogen

import (
	"fmt"
	"reflect"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/schema"
)

// Plugin adds resources, pages, navigation items, render hooks and the
// sources of the Content Security Policy that its content needs to the
// panels whose users are U, under an ID of its own:
//
//	type Redirects struct{ group string }
//
//	func (Redirects) ID() string { return "redirects" }
//
//	func (Redirects) Schema() int { return 1 }
//
//	func (r Redirects) Register(panel *halogen.Panel[models.User]) {
//		panel.Resources(redirects().NavigationGroup(r.group))
//	}
//
// The value is the plugin's own builder: what the application decides in
// code for one panel, such as the group that files the plugin's items. A
// plugin that brings settings of the deployment's, migrations, commands or
// services to the application is also a laravel.Package of its own, which
// the application lists beside the panel and which reads its settings from
// the environment in its Register, as Laravel for Go's packages do.
type Plugin[U auth.Authenticatable] interface {
	// ID returns the plugin's ID, unique among the panel's plugins, in kebab
	// case, such as redirects.
	ID() string
	// Schema returns the version of the schema that the plugin's prebuilt
	// bundle was built for, the version of the @halogenhq/core that built
	// it: a plugin whose bundle predates a schema change never draws a page.
	Schema() int
	// Register adds what the plugin brings to panel with the panel's own
	// setters, after the host's. It adds to the host's settings with the
	// setters that add, such as Resources, RenderHooks and
	// ContentSecurityPolicy.
	Register(panel *Panel[U])
}

// Plugins installs plugins in the panel, in their order, each adding what it
// brings at once. The panel fails to boot, naming the plugin, when two
// plugins share an ID, when a plugin is added twice, when its ID isn't in
// kebab case or it was built for another schema version, which keeps it
// from adding anything, and with any problem of what it adds.
func (p *Panel[U]) Plugins(plugins ...Plugin[U]) *Panel[U] {
	for _, plugin := range plugins {
		p.install(plugin)
	}

	return p
}

// install installs plugin, unless another plugin has its ID or it was built
// for another schema version, and notes what it adds as its.
func (p *Panel[U]) install(plugin Plugin[U]) {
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
	if !IsKebab(id) {
		p.checks.problem(fmt.Errorf("the plugin %s's ID %q isn't in kebab case: use lowercase letters and digits between single dashes, such as redirects", name, id))
		return
	}
	p.checks.plugins = append(p.checks.plugins, installedPlugin{id: id, name: name, value: plugin})
	index := len(p.checks.plugins) - 1
	if built := plugin.Schema(); built != schema.VersionNumber {
		p.checks.problem(fmt.Errorf("the %s plugin (%s) was built for schema version %d, but this Halogen's is version %d: update it to a release built for version %d", id, name, built, schema.VersionNumber, schema.VersionNumber))
		return
	}
	installed := &p.checks.plugins[index]
	installed.resources[0], installed.hooks[0], installed.pages[0] = len(p.resources), len(p.renderHooks), len(p.customPages)
	outer := p.checks.plugin
	p.checks.plugin = &installedPlugin{id: id}
	plugin.Register(p)
	p.checks.plugin = outer
	installed = &p.checks.plugins[index]
	installed.resources[1], installed.hooks[1], installed.pages[1] = len(p.resources), len(p.renderHooks), len(p.customPages)
}
