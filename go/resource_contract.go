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
	// labels, whose In reads them in a request's language.
	Labels() Labels
	declared() any
	panelResource(*Panel[U]) *resource
	resourceItemBinder
	parentItemBinder
}

func (r *Resource[M, U]) panelResource(*Panel[U]) *resource {
	return r.engine
}

func (r *Resource[M, U]) declared() any { return r.engine }

// What a navigation item names a resource or a page by.
type (
	resourceMember struct {
		resourceItem
		parentItem
	}
	pageMember struct {
		pageItem
		parentItem
	}
)

func resourceMemberOf(engine *resource) resourceMember {
	return resourceMember{bind.ResourceItemOf(engine), bind.ParentItemOf(engine)}
}

func pageMemberOf(engine any) pageMember {
	return pageMember{bind.PageItemOf(engine), bind.ParentItemOf(engine)}
}

// Their own names keep the bindings' and the binders' types out of the
// documentation.
type (
	resourceItem       = bind.ResourceItemBinding
	pageItem           = bind.PageItemBinding
	parentItem         = bind.ParentItemBinding
	clusterItem        = bind.ClusterItemBinding
	resourceItemBinder = bind.ResourceItemBinder
	pageItemBinder     = bind.PageItemBinder
	parentItemBinder   = bind.ParentItemBinder
)

// What a host names a resource or a page by where a setter takes one of any type.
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
	FilterForms      map[string]schema.FilterForm
	FilterIndicators map[string][]schema.FilterIndicator
	SearchCapped     bool
	BoardColumns     []schema.BoardColumnRecords
	PlannerRows      []schema.PlannerRow
	// What each record stands under, or nil for a list that isn't a tree as it is asked.
	Parents schema.RecordParents
	// The icons that the columns' functions give the cells of the page's records.
	CellIcons []schema.Icon
}
