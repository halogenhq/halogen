package settings

import (
	"context"
	"errors"
	"fmt"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/tenancy"
)

// Store returns the application's group S as a schema page's store, which
// Page.Store takes. The page's form starts from the group's row, and its save
// writes it after a check of the row's revision, so that a save that another
// overtook merges in the form rather than overwriting it.
//
// Under a panel with tenants, this is still the application's group, which
// every tenant shares, so the page's policy admits the application's own
// staff alone, never a tenant's admin.
func Store[S Group, U auth.Authenticatable]() halogen.PageStore[S, U] {
	return store[S, U]{tenant: func(context.Context) (string, error) { return "", nil }}
}

// TenantStore returns the group S of the panel's tenant as a schema page's
// store, so that each tenant has values of its own. K is the type of the
// tenant's key, such as int64, which the panel hands a plugin in place of
// the tenant's model. A tenant's group starts from the struct's Defaults,
// whatever the application's group holds. A request under no tenant is an
// error, and reads and writes no group.
func TenantStore[S Group, U auth.Authenticatable, K TenantKey]() halogen.PageStore[S, U] {
	return store[S, U]{tenant: func(ctx context.Context) (string, error) {
		key, ok := tenancy.Key[K](ctx)
		if !ok {
			return "", errors.New("the settings' page has no tenant, which a TenantStore reads its group under")
		}

		return fmt.Sprint(key), nil
	}}
}

type store[S Group, U auth.Authenticatable] struct {
	tenant func(ctx context.Context) (string, error)
}

func (s store[S, U]) Mount(ctx context.Context, _ *U) (*S, error) {
	tenant, err := s.tenant(ctx)
	if err != nil {
		return nil, err
	}

	return mount[S](ctx, tenant)
}

func (s store[S, U]) Version(ctx context.Context, _ *U) (string, error) {
	tenant, err := s.tenant(ctx)
	if err != nil {
		return "", err
	}

	return version(ctx, groupName[S](), tenant)
}

func (s store[S, U]) Save(ctx context.Context, _ *U, group S) error {
	tenant, err := s.tenant(ctx)
	if err != nil {
		return err
	}

	return save(ctx, tenant, &group)
}
