// Package tenant carries the tenant of a panel's request, and of the jobs
// and workflows that the request dispatches, between Halogen's packages:
// package halogen identifies it, and package tenancy reads it for the host.
package tenant

import (
	"context"
	"fmt"
	"strconv"
	"strings"

	"go.laravel.com/log"
)

// Hidden, since Laravel for Go's queued jobs and workflows carry them (queue/payload.go), as Rust's tenancy::KEY does.
const (
	keyValue     = "halogen.tenant"
	currentValue = "halogen.tenant_current"
	routingValue = "halogen.tenant_routing"
)

// Current is the request's tenant as the panel shows it.
type Current struct {
	// Key is the tenant's key, which the records it owns hold.
	Key any `json:"key"`
	// Segment is the tenant's route key, or its slug attribute: its segment
	// of the panel's URLs, or its label of a tenant domain's host.
	Segment string `json:"segment"`
	// Model is the tenants' model's type name, which Key checks.
	Model     string  `json:"model"`
	Name      string  `json:"name"`
	AvatarURL *string `json:"avatarUrl,omitzero"`
	// Record is the tenant that the request found, a pointer to the model,
	// which a job's context doesn't carry.
	Record any `json:"-"`
}

// ID returns how a credential's grant names the tenant whose model is called
// model and whose key is key, such as Publication:1. The model tells it from a
// tenant of another panel that keeps its credentials in the same table.
func ID(model string, key any) string {
	_, name, qualified := strings.Cut(model, ".")
	if !qualified {
		name = model
	}

	return fmt.Sprintf("%s:%s", name, KeyText(key))
}

// KeyText returns key as a URL and a form write it.
func KeyText(key any) string {
	switch key := key.(type) {
	case string:
		return key
	case []byte:
		return string(key)
	case float64:
		// A job's context reads a numeric key from its payload's JSON as a float, which %v would write as 1e+06.
		return strconv.FormatFloat(key, 'f', -1, 64)
	}

	return fmt.Sprint(key)
}

// ID returns how a credential's grant names the tenant.
func (c Current) ID() string { return ID(c.Model, c.Key) }

// Routing is how the request's panel routes its tenants, so that a tenant's
// URL is built without the panel.
type Routing struct {
	// Panel is the panel's ID, which names its routes.
	Panel string `json:"panel"`
	// Path is the panel's path, such as /admin.
	Path      string `json:"path"`
	Prefix    string `json:"prefix,omitzero"`
	Attribute string `json:"attribute,omitzero"`
	// Domain is the host that each tenant answers on, such as
	// {tenant}.example.com, when the panel has a tenant domain.
	Domain string `json:"domain,omitzero"`
}

type contextKey struct{}

type identified struct {
	current Current
	routing Routing
}

// With returns ctx under current, a tenant of the panel that routes its
// tenants as routing: the request's code reads it with Of, and the jobs that
// ctx dispatches carry its key, its Current and its Routing.
func With(ctx context.Context, current Current, routing Routing) context.Context {
	ctx = context.WithValue(ctx, contextKey{}, identified{current: current, routing: routing})
	ctx = log.WithHidden(ctx, keyValue, current.Key)
	ctx = log.WithHidden(ctx, currentValue, current)

	return log.WithHidden(ctx, routingValue, routing)
}

// WithRouting returns ctx in a request of a panel that routes its tenants as
// routing, under no tenant, such as the page that registers one: RoutingOf
// reads it, and the jobs that ctx dispatches carry it.
func WithRouting(ctx context.Context, routing Routing) context.Context {
	return log.WithHidden(ctx, routingValue, routing)
}

// Without returns ctx under no tenant.
func Without(ctx context.Context) context.Context {
	ctx = context.WithValue(ctx, contextKey{}, nil)

	return log.WithoutHidden(ctx, keyValue, currentValue, routingValue)
}

// Of returns the tenant of ctx's request, or of the request that dispatched
// ctx's job.
func Of(ctx context.Context) (Current, bool) {
	if found, ok := ctx.Value(contextKey{}).(identified); ok {
		return found.current, true
	}
	current, ok := log.Hidden[Current](ctx, currentValue)
	if !ok {
		return Current{}, false
	}
	key, ok := log.Hidden[any](ctx, keyValue)
	if !ok || key == nil {
		return Current{}, false
	}
	current.Key = key

	return current, true
}

// RoutingOf returns how the panel of ctx's request, or of the request that
// dispatched ctx's job, routes its tenants, when it has some.
func RoutingOf(ctx context.Context) (Routing, bool) {
	if found, ok := ctx.Value(contextKey{}).(identified); ok {
		return found.routing, true
	}

	return log.Hidden[Routing](ctx, routingValue)
}

// Key returns the key of ctx's tenant as a K: the request's own, or the
// value that a job's context carries as JSON, which decodes into K. A tenant
// that the request names and hasn't found yet, as the shared props have it,
// has no key.
func Key[K any](ctx context.Context) (K, bool) {
	if found, ok := ctx.Value(contextKey{}).(identified); ok {
		if found.current.Key == nil {
			var none K
			return none, false
		}
		key, isK := found.current.Key.(K)
		if isK {
			return key, true
		}
	}

	return log.Hidden[K](ctx, keyValue)
}
