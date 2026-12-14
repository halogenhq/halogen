package halogen

import (
	"context"
	"fmt"
	"net/http"
	"reflect"

	"go.laravel.com/inertia"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/tenancy"
)

// billingSlug is the billing route's path segment under a tenant unless
// TenantBillingRouteSlug sets another.
const billingSlug = "billing"

// TenantBillingProvider gives the tenants billing through the host's
// provider, as Filament's tenantBillingProvider: the billing page at
// {panel}/{tenant}/billing, which the provider answers, as with a redirect
// to its portal, and a Billing item in the tenant menu. With
// RequiresTenantSubscription, the provider also says whether a tenant is
// subscribed. Halogen bundles no payment client (see
// tenancy.BillingProvider).
//
//	panel.TenantBillingProvider(Subscriptions{}).RequiresTenantSubscription()
//
// The panel fails to boot without Tenant, and when the provider bills
// another model than the panel's tenants.
func (p *Panel[U]) TenantBillingProvider[T any](provider tenancy.BillingProvider[T]) *Panel[U] {
	p.checks.sets("TenantBillingProvider")
	p.tenantOptions.billing = providedBilling[T]{provider: provider}

	return p
}

// TenantBillingRouteSlug puts the billing page at slug under the tenant,
// billing unless set, as Filament's tenantBillingRouteSlug. The panel fails
// to boot when slug isn't one path segment of letters, digits, - and _, or
// is a resource's or a page's.
func (p *Panel[U]) TenantBillingRouteSlug(slug string) *Panel[U] {
	p.checks.sets("TenantBillingRouteSlug")
	if !isSegment(slug) {
		p.checks.problem(fmt.Errorf("the tenants' billing route slug %q isn't one path segment of letters, digits, - and _", slug))
	}
	p.tenantOptions.billingSlug = slug

	return p
}

// RequiresTenantSubscription requires a subscription of the tenant, as the
// billing provider tells it, before its pages and writes, as Filament's
// requiresTenantSubscription. An Inertia visit or a form's write under a
// tenant that isn't subscribed gets a 303 to the billing page with a toast,
// and a request that expects JSON a 402, and nothing runs. The billing
// page, the logout, the user's and the tenant's profiles and the tenant
// menu's actions stay open. A resource's or a page's
// WithoutTenantSubscription keeps it open, and its
// RequiresTenantSubscription requires one in a panel that doesn't. The
// panel fails to boot without a TenantBillingProvider.
func (p *Panel[U]) RequiresTenantSubscription() *Panel[U] {
	p.tenantOptions.requires = true

	return p
}

// billingSlug returns the billing route's path segment under a tenant.
func (p *Panel[U]) billingSlug() string {
	if p.tenantOptions.billingSlug != "" {
		return p.tenantOptions.billingSlug
	}

	return billingSlug
}

// tenantBilling is a panel's billing provider, its tenants' type erased: it
// reads the tenant that identifyTenant found.
type tenantBilling interface {
	// model returns the provider's tenants' model.
	model() reflect.Type
	// billing answers the billing page of r's tenant.
	billing(r *web.Request) *web.Response
	// isSubscribed reports whether ctx's tenant is subscribed.
	isSubscribed(ctx context.Context) (bool, error)
}

type providedBilling[T any] struct {
	provider tenancy.BillingProvider[T]
}

func (b providedBilling[T]) model() reflect.Type {
	return reflect.TypeFor[T]()
}

// record returns the tenant that ctx's request found, or a 404 outside a
// tenant of the type T.
func (b providedBilling[T]) record(ctx context.Context) (*T, error) {
	current, _ := tenantOf(ctx)
	record, ok := current.Record.(*T)
	if !ok {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}

	return record, nil
}

func (b providedBilling[T]) billing(r *web.Request) *web.Response {
	record, err := b.record(r)
	if err != nil {
		return web.Fail(err)
	}

	return b.provider.Billing(r, record)
}

func (b providedBilling[T]) isSubscribed(ctx context.Context) (bool, error) {
	record, err := b.record(ctx)
	if err != nil {
		return false, err
	}

	return b.provider.IsSubscribed(ctx, record)
}

// showBilling answers the tenant's billing page, GET
// {panel}/{tenant}/billing: the provider's response, and for an Inertia
// visit that it redirects, the same place through a full page load, since a
// provider's portal is no page of the panel.
func (p *Panel[U]) showBilling(r *web.Request) *web.Response {
	res := p.tenantOptions.billing.billing(r)
	location := res.Header.Get("Location")
	if location != "" && res.Status >= 300 && res.Status < 400 && r.Header.Get("X-Inertia") != "" {
		return inertia.Location(location)
	}

	return res
}

// subscriptionGate returns the middleware that keeps a tenant whose
// subscription the billing provider doesn't confirm out of a route that
// needs one, when required reports that r's does: the request never reaches
// its handler, so a write runs nothing. A request that expects JSON gets a
// 402, and any other a 303 to the tenant's billing page with a warning toast
// that says why. Without a billing provider, it lets every request through.
func (p *Panel[U]) subscriptionGate(required func(r *web.Request) bool) web.Middleware {
	return web.MiddlewareFunc(func(r *web.Request, next web.Next) *web.Response {
		billing := p.tenantOptions.billing
		if billing == nil || !required(r) {
			return next(r)
		}
		subscribed, err := billing.isSubscribed(r)
		if err != nil {
			return web.Fail(err)
		}
		if subscribed {
			return next(r)
		}
		current, _ := tenantOf(r)
		message := p.trans(r, "tenancy.billing.unsubscribed", map[string]string{"tenant": current.Name})
		if r.ExpectsJSON() {
			return web.Fail(web.Errorf(http.StatusPaymentRequired, "%s", message))
		}
		if err := NewNotification(message).Status(schema.StatusWarning).Send(r); err != nil {
			return web.Fail(err)
		}
		url, err := p.tenantURL(r, current.Segment, "/"+p.billingSlug())
		if err != nil {
			return web.Fail(err)
		}

		return web.Redirect(url).WithStatus(http.StatusSeeOther)
	})
}

// requiresSubscription reports whether a resource or a page whose own
// requirement is own, nil to follow the panel's, needs the tenant's
// subscription.
func (p *Panel[U]) requiresSubscription(own *bool) bool {
	if own != nil {
		return *own
	}

	return p.tenantOptions.requires
}

// panelGate returns the middleware of the routes that need the tenant's
// subscription in a panel that requires one, such as the dashboard's.
func (p *Panel[U]) panelGate() web.Middleware {
	return p.subscriptionGate(func(*web.Request) bool { return p.tenantOptions.requires })
}

// pageGate returns the middleware of page's routes, which need the tenant's
// subscription when the page requires it, or the panel does and the page
// doesn't say otherwise. The tenant's profile stays open.
func (p *Panel[U]) pageGate(page any) web.Middleware {
	own := subscriptionOf(page)
	return p.subscriptionGate(func(*web.Request) bool {
		return page != any(p.tenantOptions.profile) && page != any(p.profile) && p.requiresSubscription(own)
	})
}

// resourceGate returns the middleware of resource's routes, which need the
// tenant's subscription when any resource that the route reaches requires
// it: the resource, its parent's when nested, the nested resource whose
// create or View page the route answers under the resource's record, the
// related resource of the relation manager that the route's {relation}
// names, and on the routes of its form's fields, {field}, the related
// resources of its relationships, whose records their options and option
// forms read and write.
func (p *Panel[U]) resourceGate(resource AnyResource) web.Middleware {
	return p.subscriptionGate(func(r *web.Request) bool {
		reached := []AnyResource{resource}
		if parent := parentOf(resource); parent != nil {
			reached = append(reached, parent)
		}
		// The routes that childRoutes shares with the nested resources name
		// the child in {child} or {downloads}.
		for _, segment := range []string{r.PathValue("child"), r.PathValue("downloads")} {
			if child := p.nestedChild(resource, segment); segment != "" && child != nil {
				reached = append(reached, child)
			}
		}
		if relation := r.PathValue("relation"); relation != "" {
			if managed, ok := resource.(interface{ relationManagers() []registeredManager }); ok {
				for _, entry := range managed.relationManagers() {
					if entry.manager.name() != relation {
						continue
					}
					if related, ok := p.resourceOf(entry.manager.relatedModel()); ok {
						reached = append(reached, related)
					}
				}
			}
		}
		if r.PathValue("field") != "" {
			if relating, ok := resource.(interface{ relatedModels() []reflect.Type }); ok {
				for _, model := range relating.relatedModels() {
					if related, ok := p.resourceOf(model); ok {
						reached = append(reached, related)
					}
				}
			}
		}
		for _, reachedResource := range reached {
			if p.requiresSubscription(subscriptionOf(reachedResource)) {
				return true
			}
		}
		return false
	})
}

// subscriptionOf returns what a resource or a page says of the tenant's
// subscription: true with RequiresTenantSubscription, false with
// WithoutTenantSubscription, and nil to follow the panel.
func subscriptionOf(item any) *bool {
	if subscribing, ok := item.(interface{ tenantSubscription() *bool }); ok {
		return subscribing.tenantSubscription()
	}

	return nil
}
