package bind

import (
	"context"
	"reflect"
)

// tenantUniqueKey is the context key of the panel's tenant scopes of a
// unique rule over a model's column.
type tenantUniqueKey struct{}

// WithTenantUnique returns ctx in a request of a panel whose scope gives,
// for a model, the narrowing to the request's tenant's records of a unique
// rule over one of its columns, a func(*model.Builder[M]) *model.Builder[M],
// or nil when no tenant owns the model's records.
func WithTenantUnique(ctx context.Context, scope func(ctx context.Context, model reflect.Type) any) context.Context {
	return context.WithValue(ctx, tenantUniqueKey{}, scope)
}

// TenantUnique returns the narrowing of a unique rule over a column of model
// to the tenant of ctx's request, as WithTenantUnique's scope gives it, or
// nil.
func TenantUnique(ctx context.Context, model reflect.Type) any {
	scope, ok := ctx.Value(tenantUniqueKey{}).(func(ctx context.Context, model reflect.Type) any)
	if !ok {
		return nil
	}

	return scope(ctx, model)
}
