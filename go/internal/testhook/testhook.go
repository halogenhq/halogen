// Package testhook is what halogentest reads of a panel beyond its public
// API: what reaches a resource's records under another tenant, one row of an
// import written as its job writes it, and what the panel holds of its
// plugins. The root package sets the functions as it loads.
package testhook

import (
	"context"
	"encoding/json/jsontext"
	"reflect"

	"halogenhq.dev/halogen/schema"
)

// IsolationTargets is what reaches a resource's records in its panel
// besides its own pages, which halogentest.AssertTenantIsolation sends
// under a tenant with a record of another.
type IsolationTargets struct {
	// Options are the paths, under the panel's resources, of the options
	// endpoints of the relationship fields and filters that choose the
	// resource's records, such as /posts/fields/category_id/options.
	Options []string
	// Upload is the first file field of the resource's form, or "".
	Upload string
	// Relations are the names of the resource's relation managers.
	Relations []string
}

// InstalledPlugin is what a panel holds of one of its plugins, as
// halogentest.AssertPluginConforms reads it.
type InstalledPlugin struct {
	ID string
	// Type is the plugin's type, whose PkgPath names its module.
	Type reflect.Type
	// Schema is the schema version that the plugin's bundle was built for.
	Schema int
	// Modules are the plugin's asset modules.
	Modules []InstalledModule
	// Resources are the slugs of the resources that the plugin added, and
	// ResourceSchemas their schemas as JSON, before any user's narrowing.
	Resources       []string
	ResourceSchemas []jsontext.Value
	// RenderHooks are the render hooks that the plugin added.
	RenderHooks []schema.RenderHookComponent
	// Props are the props that the plugin's components receive, set once,
	// by the resources' schemas and the render hooks that it added.
	Props []ComponentProps
}

// InstalledModule is an asset module of a plugin.
type InstalledModule struct {
	// Name is the module's URL, or its namespace and path in its bundle.
	Name string
	// Renderer is the ID of the renderer that it is written for, "" for
	// custom elements.
	Renderer   string
	Components []string
	Pages      []string
}

// ComponentProps is the props that a component receives, set once.
type ComponentProps struct {
	Component string
	// Owner says what renders it, such as the bodyEnd render hook.
	Owner string
	Props jsontext.Value
}

var (
	// TenantIsolationTargets returns what reaches the records of resource,
	// a halogen.AnyResource, in the panel whose ID is panel in the
	// application of ctx.
	TenantIsolationTargets func(ctx context.Context, panel string, resource any) (IsolationTargets, error)
	// ImportRow writes one row of the import of the resource whose slug is
	// resource, in the panel whose ID is panel and under the tenant whose
	// route key is tenant, as user, a pointer to the panel's user, as a job
	// of the import's batch writes it: headers are the file's headers, cells
	// the row's, and mapping the header that each of the import's columns
	// reads. It reports whether it wrote the row, and else why not.
	ImportRow func(ctx context.Context, panel, tenant, resource string, user any, headers, cells []string, mapping map[string]string) (bool, string, error)
	// InstalledPlugins returns what panel, a *halogen.Panel, holds of each of
	// its plugins, in the order they were added, once its check has bound
	// their resources.
	InstalledPlugins func(panel any) []InstalledPlugin
)
