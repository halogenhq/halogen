package halogen

import (
	"context"
	"errors"
	"fmt"
	"net/http"

	"go.laravel.com/auth"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/schema"
)

// SourceResource lists a source's rows under a panel path. The source owns tenant scoping.
type SourceResource[R any, U auth.Authenticatable] struct {
	*SourceTable[R, U]
	labels     Labels
	access     func() auth.Ability[U]
	navigation resourceNavigation
}

// NewSourceResource exposes a read-only list to users who pass access.
func NewSourceResource[R any, U auth.Authenticatable](labels Labels, access func() auth.Ability[U], table *SourceTable[R, U]) *SourceResource[R, U] {
	return &SourceResource[R, U]{SourceTable: table, labels: labels, access: access}
}

// Boot checks the table's claims against its source.
func (r *SourceResource[R, U]) Boot() error {
	if r.access == nil {
		return errors.New("a source resource needs a list ability")
	}
	return r.problem
}

// Labels returns the list's slug and labels.
func (r *SourceResource[R, U]) Labels() Labels { return r.labels }

// NavigationIcon sets the list's sidebar icon.
func (r *SourceResource[R, U]) NavigationIcon(icon schema.Icon) *SourceResource[R, U] {
	r.navigation.icon = icon
	return r
}

// NavigationGroup places the list under the named sidebar group.
func (r *SourceResource[R, U]) NavigationGroup(group string) *SourceResource[R, U] {
	r.navigation.group = group
	return r
}

// NavigationSort orders the list in the sidebar.
func (r *SourceResource[R, U]) NavigationSort(sort int) *SourceResource[R, U] {
	r.navigation.sort = new(int64(sort))
	return r
}

// NavigationItem returns the link to the list, in the locale of ctx.
func (r *SourceResource[R, U]) NavigationItem(ctx context.Context, base string) schema.NavigationItem {
	url := base + "/" + r.labels.Slug
	return schema.NavigationItem{URL: url, ActivePattern: url + "*", Label: r.labels.In(ctx).NavigationLabel, Icon: r.navigation.icon, Sort: r.navigation.sort}
}

// NavigationPlace returns the list's sidebar group.
func (r *SourceResource[R, U]) NavigationPlace() NavigationPlace {
	return NavigationPlace{Group: r.navigation.group}
}

// HasTenantOwnership reports that the source scopes its own rows.
func (*SourceResource[R, U]) HasTenantOwnership() bool { return true }

// Declared returns the schema visible to the user.
func (r *SourceResource[R, U]) Declared(ctx context.Context) (schema.Resource, error) {
	return r.declared(ctx, r.labels)
}

// AuthorizeViewAny checks whether the user may open the list.
func (r *SourceResource[R, U]) AuthorizeViewAny(ctx context.Context) error {
	return authorizeWith(ctx, r.access)
}

// Index reads the page requested by the list.
func (r *SourceResource[R, U]) Index(req *web.Request, q schema.TableQuery) (Listing, error) {
	return r.read(req, q, "page")
}

// RouteKeyName returns the row's key column.
func (r *SourceResource[R, U]) RouteKeyName() string { return r.key }

// RecordKey returns the value of the row's key.
func (r *SourceResource[R, U]) RecordKey(record any) (any, error) { return columnValue(record, r.key) }

// RouteKey returns the key as text.
func (r *SourceResource[R, U]) RouteKey(record any) (string, error) {
	key, err := r.RecordKey(record)
	return fmt.Sprint(key), err
}

// IsSimple reports whether the list offers modal writes.
func (*SourceResource[R, U]) IsSimple() bool { return false }

// AuthorizeCreate denies creation through the list.
func (*SourceResource[R, U]) AuthorizeCreate(context.Context) error { return auth.Allow(false) }

// Authorize denies individual record operations.
func (*SourceResource[R, U]) Authorize(context.Context, schema.RecordAbility, any) error {
	return auth.Allow(false)
}

// Find returns a 404 because a table source only lists rows.
func (*SourceResource[R, U]) Find(context.Context, string) (any, error) {
	return nil, web.Errorf(http.StatusNotFound, "Not Found")
}

// Attributes returns a 404 because the list has no record page.
func (*SourceResource[R, U]) Attributes(context.Context, any) (schema.ResourceRecord, error) {
	return nil, web.Errorf(http.StatusNotFound, "Not Found")
}

// TabCounts returns no counts for a source table.
func (*SourceResource[R, U]) TabCounts(context.Context) (map[string]int64, error) { return nil, nil }
