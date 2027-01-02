// Package testhook is what halogentest reads of a panel beyond its public
// API: what it reads of a resource, what reaches a resource's records under
// another tenant, one row of an import written as its job writes it, what
// the panel holds of its plugins, its users' access tokens, and a theme's
// stylesheets. The root package sets the functions as it loads.
package testhook

import (
	"context"
	"encoding/json/jsontext"
	"reflect"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/internal/stylesheet"
	"halogenhq.dev/halogen/schema"
)

// IsolationTargets is what reaches a resource's records in its panel
// besides its own pages, which halogentest.AssertTenantIsolation sends
// under a tenant with a record of another.
type IsolationTargets struct {
	// Options are the paths, under the panel's resources, of the options
	// endpoints of the relationship fields and filters that choose the
	// resource's records, such as /posts/fields/category_id/options, with
	// the parent of those that a polymorphic relationship's type names.
	Options []string
	// Lenses are the names of the resource's lenses.
	Lenses []string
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

// Theme is what halogentest.AssertThemeConforms reads of a theme.
type Theme struct {
	ID string
	// Contract is the version of the theme contract that the theme targets.
	Contract int
	// Problems are what keeps a panel with the default Content Security
	// Policy from drawing the theme.
	Problems []string
	// Stylesheets are its theme.css and those that it imports, each after
	// the ones that it imports itself.
	Stylesheets []*stylesheet.Sheet
	// Light and Dark are the tokens of the theme's Colors in each mode.
	Light, Dark []stylesheet.Declaration
}

// IconSet is what halogentest.AssertIconSetConforms reads of an icon set.
type IconSet struct {
	ID       string
	Drawings []byte
	Icons    map[schema.IconAlias]schema.Icon
}

// Resource is what halogentest reads of a resource beyond its public API.
type Resource struct {
	// Boot resolves the resource's form and table over its model, once,
	// and returns every problem of its configuration.
	Boot func() error
	// Declared returns the resource's schema as the user on ctx sees it.
	Declared func(ctx context.Context) (schema.Resource, error)
	// Query returns the list's query that r's query string asks for.
	Query func(r *web.Request) (schema.TableQuery, error)
	// Attributes returns the record as its edit and View pages receive it
	// for the user on ctx.
	Attributes func(ctx context.Context, record any) (schema.ResourceRecord, error)
	// IsSimple reports whether the resource creates and edits its records
	// in its list's modal.
	IsSimple func() bool
	// Pages reports which of its pages the resource has.
	Pages func() Pages
	// Parent returns the slug of the resource that the resource nests
	// under, and false for none.
	Parent           func() (string, bool)
	RouteKey         func(record any) (string, error)
	RecordKey        func(record any) (any, error)
	AuthorizeViewAny func(ctx context.Context) error
	AuthorizeCreate  func(ctx context.Context) error
	Authorize        func(ctx context.Context, ability schema.RecordAbility, record any) error
	// DefaultFuncColumns returns the columns of the form's fields whose
	// DefaultFunc computes their default for each request.
	DefaultFuncColumns func() []string
}

// Pages are the pages that a resource may leave out.
type Pages struct{ Create, View, Edit bool }

var (
	// ResourceOf returns what halogentest reads of resource, a value that
	// NewResource or halogen.NewStoreResource returned, and false
	// for any other value.
	ResourceOf func(resource any) (Resource, bool)
	// TenantIsolationTargets returns what reaches the records of resource,
	// a value that NewResource or halogen.NewStoreResource
	// returned, in the panel whose ID is panel in the application of ctx.
	TenantIsolationTargets func(ctx context.Context, panel string, resource any) (IsolationTargets, error)
	// DeclaredActions returns the names of every action that the panel of r
	// declares, whoever sees it, by the slug of what declares it, or nil for
	// a request of no panel.
	DeclaredActions func(r *web.Request) map[string][]string
	// ImportRow writes one row of the import of the resource whose slug is
	// resource, in the panel whose ID is panel and under the tenant whose
	// route key is tenant, as user, a pointer to the panel's user, as a job
	// of the import's batch writes it: headers are the file's headers, cells
	// the row's, and mapping the header that each of the import's columns
	// reads. It reports whether it wrote the row, and else why not.
	ImportRow func(ctx context.Context, panel, tenant, resource string, user any, headers, cells []string, mapping map[string]string, options any) (bool, string, error)
	// InstalledPlugins returns what panel, a *halogen.Panel, holds of each of
	// its plugins, in the order they were added, once its check has bound
	// their resources.
	InstalledPlugins func(panel any) []InstalledPlugin
	// CreateAccessToken creates a personal access token of the user whose key
	// is user, in the panel whose ID is panel.
	CreateAccessToken func(ctx context.Context, panel, user string, token ai.TokenOptions) (ai.CreatedAccessToken, error)
	// ThemeOf returns what halogentest reads of theme, a *halogen.Theme.
	ThemeOf func(theme any) Theme
	// IconSetOf returns what halogentest reads of set, a *halogen.IconSet.
	IconSetOf func(set any) IconSet
	// APIActionPath returns the path under the HTTP API of the panel whose
	// ID is panel at which the action of type action runs: a resource's
	// /{slug}/actions/{name}, or the panel's /actions/{name}.
	APIActionPath func(ctx context.Context, panel string, action reflect.Type) (string, error)
	// ResolveScreen resolves screen, a schema.Screen as JSON, in the panel
	// whose ID is panel and under the tenant whose route key is tenant, for
	// user, a pointer to the panel's user, as the assistant's show-screen
	// does: each part as the user sees it, and each fault with its path.
	ResolveScreen func(ctx context.Context, panel, tenant string, user any, screen jsontext.Value) (schema.ScreenView, []ScreenFault, error)
)

// ScreenFault is a fault of a screen, at the path of what it names.
type ScreenFault struct {
	Path, Message string
}
