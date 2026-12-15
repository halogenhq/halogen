package halogen

import (
	"context"

	"go.laravel.com/pagination"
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
	// labels, whose In reads a catalog's in a request's locale.
	Labels() Labels
	// RouteKeyName returns the column whose value is a record's segment in
	// the resource's URLs.
	RouteKeyName() string
	// RouteKey returns the record's segment in the resource's URLs.
	RouteKey(record any) (string, error)
	// RecordKey returns the record's key, as the write events carry it.
	RecordKey(record any) (any, error)
	// IsSimple reports whether the resource creates and edits its records in
	// its list's modal, with no create or edit page.
	IsSimple() bool
}

// ResourceNavigation is how a resource shows in its panel's navigation.
type ResourceNavigation interface {
	// NavigationItem returns the resource's item in the navigation of the
	// panel whose pages are under base, such as /admin, with its label in
	// the locale of ctx.
	NavigationItem(ctx context.Context, base string) schema.NavigationItem
}

// ResourceSchema is the schema that a resource's pages draw.
type ResourceSchema interface {
	// Declared returns the resource's schema, its labels, form and table,
	// as the user on ctx sees it: without the fields that they may not see,
	// and with those that they may not change read-only.
	Declared(ctx context.Context) (schema.Resource, error)
}

// ResourceReads is how a resource reads its records, each read within the
// resource's scope: the records of the request's tenant that its query
// function keeps for the user.
type ResourceReads interface {
	// Query returns the list's query that r's query string asks for, within
	// what the table allows: its search, sort, page and page size.
	Query(r *web.Request) schema.TableQuery
	// Index returns the page of records that query asks for, which r's URL
	// carries, and the records themselves.
	Index(r *web.Request, query schema.TableQuery) (recordList, error)
	// Find returns the record whose route key is key, or an error that
	// answers 404 when the scope holds none.
	Find(ctx context.Context, key string) (any, error)
	// TabCounts returns how many records each tab that counts them keeps,
	// by tab.
	TabCounts(ctx context.Context) (map[string]int64, error)
	// Attributes returns the record as its edit and View pages receive it
	// for the user on ctx: its route key and the form's fields that they may
	// see, by their columns, and its version.
	Attributes(ctx context.Context, record any) (schema.ResourceRecord, error)
}

// recordList is a page of a resource's records: as the list's records prop
// sends them, each with its route key and its table's columns, and as the
// resource reads them, with the chips that say what its filters keep and
// whether a search engine found more records than the list reads.
type recordList struct {
	scroll           pagination.ScrollMetadata
	Records          schema.Records
	Rows             []any
	FilterIndicators map[string][]schema.FilterIndicator
	SearchCapped     bool
}

// ResourceWrites is how a resource writes its records, from a form's
// request. A resource without it is read-only.
type ResourceWrites interface {
	// Store validates the request's input, creates a record from the form's
	// fields that the create page writes, and returns it. A validation
	// failure is a *web.InputError.
	Store(r *web.Request) (any, error)
	// Update validates the request's input and writes the form's fields that
	// the edit page writes to record. A save from a version of the record
	// that another save overtook writes nothing and fails with a
	// *ConflictError, and a save of a locked form fails with a 409 and the
	// reason.
	Update(r *web.Request, record any) error
	// Delete deletes record.
	Delete(ctx context.Context, record any) error
	// FormLocked returns why record's form is locked for the user on ctx,
	// which the edit page shows above its read-only fields, or "" when it
	// isn't.
	FormLocked(ctx context.Context, record any) (string, error)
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
