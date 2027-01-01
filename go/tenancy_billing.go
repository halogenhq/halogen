package halogen

import (
	"context"
	"fmt"
	"net/http"
	"reflect"
	"slices"

	"go.laravel.com/inertia"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/panelsession"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/tenancy"
)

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
	p.engine.checks.sets("TenantBillingProvider")
	p.engine.tenantOptions.billing = providedBilling[T]{provider: provider}

	return p
}

// TenantBillingRouteSlug puts the billing page at slug under the tenant,
// billing unless set, as Filament's tenantBillingRouteSlug. The panel fails
// to boot when slug isn't one path segment of letters, digits, - and _, or
// is a resource's or a page's.
func (p *Panel[U]) TenantBillingRouteSlug(slug string) *Panel[U] {
	p.engine.checks.sets("TenantBillingRouteSlug")
	if !isSegment(slug) {
		p.engine.checks.problem(fmt.Errorf("the tenants' billing route slug %q isn't one path segment of letters, digits, - and _: choose one, such as billing", slug))
	}
	p.engine.tenantOptions.billingSlug = slug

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
	p.engine.tenantOptions.requires = true

	return p
}

func (p *panel) billingSlug() string {
	if p.tenantOptions.billingSlug != "" {
		return p.tenantOptions.billingSlug
	}

	return billingSlug
}

type tenantBilling interface {
	model() reflect.Type
	billing(r *web.Request) *web.Response
	isSubscribed(ctx context.Context) (bool, error)
}

type providedBilling[T any] struct {
	provider tenancy.BillingProvider[T]
}

func (b providedBilling[T]) model() reflect.Type {
	return reflect.TypeFor[T]()
}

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

// A provider's portal is no page of the panel, so an Inertia visit loads it in full.
func (p *panel) showBilling(r *web.Request) *web.Response {
	res := p.tenantOptions.billing.billing(r)
	location := res.Header.Get("Location")
	if location != "" && res.Status >= 300 && res.Status < 400 && r.Header.Get("X-Inertia") != "" {
		return inertia.Location(location)
	}

	return res
}

// Without a billing provider it lets every request through.
func (p *panel) subscriptionGate(required func(r *web.Request) bool) web.Middleware {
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
		if page := panelsession.WholePage(r); page != nil {
			return page
		}
		if r.ExpectsJSON() || panelsession.IsReadOnly(r) {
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

// A nil own follows the panel's.
func (p *panel) requiresSubscription(own *bool) bool {
	if own != nil {
		return *own
	}

	return p.tenantOptions.requires
}

func (p *panel) panelGate() web.Middleware {
	return p.subscriptionGate(func(*web.Request) bool { return p.tenantOptions.requires })
}

// The tenant's profile stays open.
func (p *panel) pageGate(page any) web.Middleware {
	own := subscriptionOf(page)
	return p.subscriptionGate(func(*web.Request) bool {
		return page != any(p.tenantOptions.profile) && page != any(p.profile) && p.requiresSubscription(own)
	})
}

// A route needs the subscription when any resource that it reaches does: a parent, a nested or a related one.
func (p *panel) resourceGate(gated *resource) web.Middleware {
	return p.subscriptionGate(func(r *web.Request) bool {
		reached := []*resource{gated}
		if parent := gated.parent(); parent != nil {
			reached = append(reached, parent)
		}
		// The routes that childRoutes shares with the nested resources name
		// the child in {child} or {downloads}.
		for _, segment := range []string{r.PathValue("child"), r.PathValue("downloads")} {
			if child := p.nestedChild(gated, segment); segment != "" && child != nil {
				reached = append(reached, child)
			}
		}
		if related := p.relatedBy(gated, r.PathValue("relation")); related != nil {
			reached = append(reached, related)
		}
		if r.PathValue("field") != "" {
			for _, model := range gated.relatedModels() {
				if related, ok := p.resourceOf(model); ok {
					reached = append(reached, related)
				}
			}
		}

		return p.needsSubscription(reached...)
	})
}

// Nil follows the panel.
func subscriptionOf(item any) *bool {
	if subscribing, ok := item.(subscriptionHolder); ok {
		return subscribing.tenantSubscription()
	}

	return nil
}

type subscriptionHolder interface {
	tenantSubscription() *bool
}

func (p *panel) needsSubscription(reached ...*resource) bool {
	return slices.ContainsFunc(reached, func(resource *resource) bool { return p.requiresSubscription(subscriptionOf(resource)) })
}

// relatedBy is the resource whose records the relation manager named relation links in of, or nil.
func (p *panel) relatedBy(of *resource, relation string) *resource {
	for _, entry := range of.relationManagers() {
		if entry.manager.name() == relation {
			related, _ := p.resourceOf(entry.manager.relatedModel())
			return related
		}
	}

	return nil
}

type subscriptionDecision struct {
	panel  *panel
	tenant string
}

// unsubscribed is the 402 of ctx's tenant without a subscription, or nil. The provider answers once for each request.
func (p *panel) unsubscribed(ctx context.Context) error {
	current, ok := tenantOf(ctx)
	if p.tenantOptions.billing == nil || !ok {
		return nil
	}
	decisions, err := userDecisions(ctx)
	if err != nil {
		return err
	}

	return decisions.of(subscriptionDecision{p, current.ID()}, "subscribed", func() error {
		subscribed, err := p.tenantOptions.billing.isSubscribed(ctx)
		if err != nil || subscribed {
			return err
		}
		return web.Errorf(http.StatusPaymentRequired, "%s", p.trans(ctx, "tenancy.billing.unsubscribed", map[string]string{"tenant": current.Name}))
	})
}

// refusesUnsubscribed is why a program's call of operation on res, which no route's gate covers, needs the tenant's
// subscription first.
func (p *panel) refusesUnsubscribed(ctx context.Context, res *resource, operation bind.Operation) error {
	reached := []*resource{res}
	if parent := res.parent(); parent != nil {
		reached = append(reached, parent)
	}
	if operation.Kind == bind.OperationRelationship {
		if related := p.relatedBy(res, operation.Action); related != nil {
			reached = append(reached, related)
		}
	}

	return p.refusesReached(ctx, reached...)
}

// The 402 of ctx's tenant without the subscription that one of reached needs, or nil.
func (p *panel) refusesReached(ctx context.Context, reached ...*resource) error {
	if !p.needsSubscription(reached...) {
		return nil
	}

	return p.unsubscribed(ctx)
}
