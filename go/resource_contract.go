package halogen

import (
	"go.laravel.com/auth"
	"go.laravel.com/pagination"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// PanelResource is a resource that a panel of the users of type U lists:
// what NewResource and NewStoreResource return, whatever their model or
// store. Only they implement it, so a panel refuses a resource of another
// user type at compile time.
type PanelResource[U auth.Authenticatable] interface {
	// Labels returns the resource's slug, the segment of its URLs, and its
	// labels, whose In reads a catalog's in a request's locale.
	Labels() Labels
	hostDeclared
	panelResource(*Panel[U]) *resource
	BindResourceItem() bind.NavigationTarget
	BindParentItem() bind.NavigationTarget
}

func (r *Resource[M, U]) panelResource(*Panel[U]) *resource {
	return r.engine
}

func (r *Resource[M, U]) declared() any { return r.engine }

// BindResourceItem returns the resource as a navigation item names it.
func (r *Resource[M, U]) BindResourceItem() bind.NavigationTarget {
	return bind.NavigationTarget{Member: r.engine}
}

// BindParentItem returns the resource as a navigation item's parent names it.
func (r *Resource[M, U]) BindParentItem() bind.NavigationTarget {
	return bind.NavigationTarget{Member: r.engine}
}

// hostDeclared is what a host names a resource or a page by where a setter takes one of any type.
type hostDeclared interface {
	declared() any
}

func engineOf(value any) any {
	if value, ok := value.(hostDeclared); ok {
		return value.declared()
	}

	return value
}

func runtimeOf(value any) (*resource, bool) {
	resource, ok := engineOf(value).(*resource)

	return resource, ok
}

type recordList struct {
	scroll           pagination.ScrollMetadata
	Records          schema.Records
	Rows             []any
	FilterIndicators map[string][]schema.FilterIndicator
	SearchCapped     bool
	// The icons that the columns' functions give the cells of the page's records.
	CellIcons []schema.Icon
}
