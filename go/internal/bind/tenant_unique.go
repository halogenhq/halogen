package bind

import (
	"context"
	"reflect"

	"halogenhq.dev/halogen/internal/rows"
)

type tenantUniqueKey struct{}

// WithTenantUnique returns ctx in a request of a panel whose scope gives,
// for a model, the narrowing to the request's tenant's records of a unique
// rule over one of its columns, or nil when no tenant owns the model's
// records.
func WithTenantUnique(ctx context.Context, scope func(ctx context.Context, model reflect.Type) func(query rows.Rows) rows.Rows) context.Context {
	return context.WithValue(ctx, tenantUniqueKey{}, scope)
}

// TenantUnique returns the narrowing of a unique rule over a column of model
// to the tenant of ctx's request, as WithTenantUnique's scope gives it, or
// nil.
func TenantUnique(ctx context.Context, model reflect.Type) func(query rows.Rows) rows.Rows {
	scope, ok := ctx.Value(tenantUniqueKey{}).(func(ctx context.Context, model reflect.Type) func(query rows.Rows) rows.Rows)
	if !ok {
		return nil
	}

	return scope(ctx, model)
}
