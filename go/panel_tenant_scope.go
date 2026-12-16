package halogen

import (
	"context"
	"fmt"
	"reflect"
)

// InTenant returns ctx inside the panel under tenant, a pointer to a record
// of the panel's tenants' model, for code that no request of the panel
// runs, such as a command or a test: the resources' ScopedQuery and URL
// helpers read the panel and the tenant from it as a request's handler does,
// and the jobs that it dispatches carry the tenant.
//
//	ctx, err := admin.InTenant(ctx, &forge)
//	pending, err := comments.ScopedQuery(ctx)
//
// It fails in a panel without tenants, and for a record of another model.
func (p *Panel[U]) InTenant(ctx context.Context, tenant any) (context.Context, error) {
	return p.engine.inTenant(ctx, tenant)
}

func (p *panel) inTenant(ctx context.Context, tenant any) (context.Context, error) {
	if p.tenancy == nil {
		return nil, fmt.Errorf("halogen: the %s panel has no tenants: name them with Tenant", p.id)
	}
	current, ok, err := p.tenancy.currentOf(tenant)
	if err != nil {
		return nil, err
	}
	if !ok {
		return nil, fmt.Errorf("halogen: the %s panel's tenants are *%s, not %s", p.id, p.tenancy.model(), reflect.TypeOf(tenant))
	}

	return p.withTenant(context.WithValue(ctx, panelKey{}, p), current), nil
}
