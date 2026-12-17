package settings

import (
	"context"
	"fmt"
)

// Group is a group of settings: a struct of the application's, which a
// schema page edits through [Store] and its own code reads with [Load]. Its
// Group method, on the value, names the group, such as payments.
//
// The group is one row of the halogen_settings table, whose values are the
// struct's JSON. A field that the row doesn't hold, at any depth, keeps its
// value from the struct's Defaults method, or its zero value without one, so
// a field that a release adds needs no migration, and a value that the struct
// no longer declares stays in the row. A form.Secret is stored encrypted with
// the application's key.
//
// [Load] reads the group from the application's cache, through the
// framework's memo store, and the database only when the cache lacks it. A
// page's [Store] reads the row itself, since its save is checked against the
// row's revision.
type Group interface {
	Group() string
}

// TenantKey is the key of a tenant, an integer or a string, such as a
// publication's ID.
type TenantKey interface {
	~int | ~int8 | ~int16 | ~int32 | ~int64 | ~uint | ~uint8 | ~uint16 | ~uint32 | ~uint64 | ~string
}

// Load returns the application's group S.
func Load[S Group](ctx context.Context) (*S, error) {
	return load[S](ctx, "")
}

// LoadTenant returns the group S of the tenant whose key is tenant.
func LoadTenant[S Group, K TenantKey](ctx context.Context, tenant K) (*S, error) {
	return load[S](ctx, fmt.Sprint(tenant))
}

// Save saves the application's group.
func Save[S Group](ctx context.Context, group *S) error {
	return save(ctx, "", group)
}

// SaveTenant saves the group of the tenant whose key is tenant.
func SaveTenant[S Group, K TenantKey](ctx context.Context, tenant K, group *S) error {
	return save(ctx, fmt.Sprint(tenant), group)
}

// defaults returns the group's Defaults, or its zero value without them.
func defaults[S Group]() S {
	var group S
	if defaulted, ok := any(group).(interface{ Defaults() S }); ok {
		return defaulted.Defaults()
	}

	return group
}

func groupName[S Group]() string {
	var group S

	return group.Group()
}
