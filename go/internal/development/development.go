// Package development is what halogen:mcp reads of a panel beyond its
// public API: what its resources declare, and the schema that a page sends to
// a user. The root package sets its functions as it loads.
package development

import (
	"context"
	"io/fs"

	"halogenhq.dev/halogen/internal/doctor"
	"halogenhq.dev/halogen/schema"
)

// Panels returns the panels of the application of ctx, in the order it
// registered them.
var Panels func(ctx context.Context) []Panel

// Version returns the version of Halogen that the application was built
// with, or "" when the binary records none.
var Version func() string

// Docs returns the docs of this version, as scripts/docs.mjs writes them. It
// is nil in a build without the tag halogen_dev_mcp, which embeds none.
var Docs func() (fs.FS, error)

// Refusal is what a coding agent can put right in its call, in words for it.
type Refusal string

// Error returns the words.
func (r Refusal) Error() string { return string(r) }

// Panel is what the server reads of a panel.
type Panel struct {
	ID      string
	Summary func(ctx context.Context) Summary
	// Describe returns a resource as its code declares it, before any user's
	// policies narrow it.
	Describe func(ctx context.Context, resource string) (Description, error)
	// PageSchema returns what a page of a resource sends to the user whose key
	// is user.
	PageSchema func(ctx context.Context, resource, page, user string) (PageSchema, error)
	Checkup    func(ctx context.Context) (doctor.Report, error)
}

// Summary is a panel as list-resources lists it.
type Summary struct {
	ID        string     `json:"id"`
	Path      string     `json:"path"`
	Domain    string     `json:"domain,omitzero"`
	Renderer  string     `json:"renderer,omitzero"`
	Tenancy   bool       `json:"tenancy"`
	Plugins   []Plugin   `json:"plugins"`
	Resources []Resource `json:"resources"`
}

// Plugin is one of a panel's plugins.
type Plugin struct {
	ID      string  `json:"id"`
	Name    string  `json:"name"`
	Version *string `json:"version"`
}

// Resource is a resource as list-resources lists it.
type Resource struct {
	Slug             string            `json:"slug"`
	Model            string            `json:"model"`
	Label            string            `json:"label"`
	Pages            []string          `json:"pages"`
	Parent           string            `json:"parent,omitzero"`
	RelationManagers []RelationManager `json:"relationManagers"`
	Policy           []doctor.Policy   `json:"policy"`
	// AIAccess and APIAccess are what the resource opens to AI and to the
	// panel's HTTP API, nil when it opens nothing.
	AIAccess  *Access `json:"aiAccess,omitzero"`
	APIAccess *Access `json:"apiAccess,omitzero"`
}

// Access is what an interface opens of a resource, whatever the user's
// grant and policies.
type Access struct {
	// Operations are read, create, update and delete, those that it opens.
	Operations       []string `json:"operations"`
	Actions          []string `json:"actions"`
	BulkActions      []string `json:"bulkActions"`
	RelationManagers []string `json:"relationManagers"`
	ExcludedFields   []string `json:"excludedFields"`
}

// RelationManager is a relation manager of a resource.
type RelationManager struct {
	Name  string `json:"name"`
	Label string `json:"label"`
}

// Description is a resource as describe-resource describes it.
type Description struct {
	Panel         string             `json:"panel"`
	Resource      Resource           `json:"resource"`
	Schema        schema.Resource    `json:"schema"`
	HeaderActions HeaderActions      `json:"headerActions"`
	Widgets       []Widget           `json:"widgets"`
	Abilities     []ComponentAbility `json:"abilities"`
	JSONSchemas   JSONSchemas        `json:"jsonSchemas"`
}

// JSONSchemas are the JSON Schemas of what a resource takes, whoever sends it.
type JSONSchemas struct {
	Create  map[string]any `json:"create"`
	Update  map[string]any `json:"update"`
	Filters map[string]any `json:"filters"`
	// Actions and BulkActions are the input of each action that takes one, by
	// the action's name.
	Actions     map[string]map[string]any `json:"actions"`
	BulkActions map[string]map[string]any `json:"bulkActions"`
}

// HeaderActions are the actions in the header of each page.
type HeaderActions struct {
	Index  []schema.ActionItem `json:"index"`
	Create []schema.ActionItem `json:"create"`
	Edit   []schema.ActionItem `json:"edit"`
	View   []schema.ActionItem `json:"view"`
}

// Widget is a widget above or below a resource's pages.
type Widget struct {
	Name      string `json:"name"`
	Component string `json:"component"`
	Place     string `json:"place"`
}

// ComponentAbility is the policy's function that decides who sees or
// changes a field, a column or an entry.
type ComponentAbility struct {
	Component string `json:"component"`
	Name      string `json:"name"`
	Decides   string `json:"decides"`
	Method    string `json:"method"`
}

// PageSchema is what page-schema answers.
type PageSchema struct {
	Panel         string              `json:"panel"`
	Resource      string              `json:"resource"`
	Page          string              `json:"page"`
	Schema        schema.Resource     `json:"schema"`
	HeaderActions []schema.ActionItem `json:"headerActions"`
	// DefaultFuncColumns are the columns of the form's fields whose default
	// is the user's own.
	DefaultFuncColumns []string `json:"-"`
}
