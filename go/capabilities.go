package halogen

import (
	"context"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/schema"
)

// A resource's capabilities are interfaces, one for each of the capability
// traits of Halogen's Rust edition, which a panel reads a resource through:
// a resource of any model is an [AnyResource], and a capability that not
// every resource has, such as [ResourceWrites], is one that its type may
// implement, which the panel finds with a type assertion. *[Resource]
// implements them all over a model; an application may implement them
// itself over something that isn't one.
//
// A record crosses them as an any, which holds the resource's *M. Go has no
// overloading, so a builder's setter owns a concept's name, such as Slug,
// and a capability reads it through another method, such as Labels.

// AnyResource is a resource of any model, as a panel holds it.
type AnyResource interface {
	ResourceIdentity
	ResourceNavigation
	ResourceSchema
	ResourceReads
	ResourceAuthorization
	// Boot resolves the resource's form and table over its model, once, and
	// returns every problem of its configuration, such as a field that isn't
	// a column of its model.
	Boot() error
}

// ResourceIdentity is what names a resource and its records.
type ResourceIdentity interface {
	// Labels returns the resource's slug, the segment of its URLs, and its
	// labels.
	Labels() Labels
	// RouteKeyName returns the column whose value is a record's segment in
	// the resource's URLs.
	RouteKeyName() string
	// RouteKey returns the record's segment in the resource's URLs.
	RouteKey(record any) (string, error)
}

// ResourceNavigation is how a resource shows in its panel's navigation.
type ResourceNavigation interface {
	// NavigationItem returns the resource's item in the navigation of the
	// panel whose pages are under base, such as /admin.
	NavigationItem(base string) schema.NavigationItem
}

// ResourceSchema is the schema that a resource's pages draw.
type ResourceSchema interface {
	// Declared returns the resource's schema: its labels, form and table.
	Declared() schema.Resource
}

// ResourceReads is how a resource reads its records.
type ResourceReads interface {
	// Query returns the list's query that r's query string asks for, within
	// what the table allows: its search, sort, page and page size.
	Query(r *web.Request) schema.TableQuery
	// Index returns the page of records that query asks for, which r's URL
	// carries, and the records themselves.
	Index(r *web.Request, query schema.TableQuery) (Listing, error)
	// Find returns the record whose route key is the route parameter param,
	// or an error that answers 404 when there's none.
	Find(r *web.Request, param string) (any, error)
	// Attributes returns the record's attributes, by their columns, as a page
	// sends them.
	Attributes(record any) (schema.ResourceRecord, error)
}

// Listing is a page of a resource's records: as the list's records prop
// sends them, and as the resource reads them.
type Listing struct {
	Records schema.Paginator
	Rows    []any
}

// ResourceWrites is how a resource writes its records, from a form's
// request. A resource without it is read-only.
type ResourceWrites interface {
	// Store validates the request's input, creates a record from the form's
	// fields that the create page writes, and returns it. A validation
	// failure is a *web.InputError.
	Store(r *web.Request) (any, error)
	// Update validates the request's input and writes the form's fields that
	// the edit page writes to record.
	Update(r *web.Request, record any) error
	// Delete deletes record.
	Delete(ctx context.Context, record any) error
}

// ResourceAuthorization is what the logged-in user may do with a resource,
// each check reading the user from ctx. A check returns nil when the user
// may, the policy's *auth.Denial when it denies them, with the status and
// message that the request answers with, such as auth.DenyAsNotFound()'s
// 404 for a record the user mustn't know of, or the error that the policy
// failed with.
type ResourceAuthorization interface {
	// AuthorizeViewAny checks whether the user may list the resource's
	// records.
	AuthorizeViewAny(ctx context.Context) error
	// AuthorizeCreate checks whether the user may create a record.
	AuthorizeCreate(ctx context.Context) error
	// Authorize checks whether the user may view, update or delete record.
	Authorize(ctx context.Context, ability schema.RecordAbility, record any) error
}
