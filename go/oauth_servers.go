package halogen

import (
	"context"
	"net/url"
	"slices"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/internal/tenant"
)

// The servers that the authorization server issues tokens for (RFC 8707): the panel's MCP server and its HTTP API, at
// the panel's URL and under each tenant of the user's. A token is bound to one of their URLs, and a consent is kept per
// server, whichever of its URLs a client asked for, so that a consent to the MCP server never opens the API.

// tokenServer is a server of the panel that takes OAuth tokens.
type tokenServer int

const (
	tokenServerMCP tokenServer = iota
	tokenServerAPI
)

// The MCP server first, as the account page lists a client's servers.
var tokenServers = []tokenServer{tokenServerMCP, tokenServerAPI}

func (s tokenServer) path() string {
	if s == tokenServerAPI {
		return apiPath
	}

	return mcpPath
}

// The catalog's key of its name, at the panel's URL or under a tenant.
func (s tokenServer) label(underTenant bool) string {
	name := "mcp"
	if s == tokenServerAPI {
		name = "api"
	}
	if underTenant {
		name = "tenant_" + name
	}

	return "oauth.consent.servers." + name
}

// The server that a token bound to resource, one of its URLs, is for.
func tokenServerOf(resource string) (tokenServer, bool) {
	index := slices.IndexFunc(tokenServers, func(s tokenServer) bool { return strings.HasSuffix(resource, s.path()) })
	if index < 0 {
		return 0, false
	}

	return tokenServers[index], true
}

func (p *panel) hasServer(s tokenServer) bool {
	if s == tokenServerAPI {
		return p.ai.api != nil
	}

	return p.ai.mcp != nil
}

// The URL that a consent to s is kept under, the server's at the panel's own URL, even in a panel whose API answers
// under its tenants alone.
func (p *panel) serverURL(ctx context.Context, s tokenServer) string {
	return p.rootURL(ctx) + s.path()
}

// The URL of s under the tenant whose segment is segment, as the route that serves it there writes it.
func (p *panel) tenantServerURL(ctx context.Context, s tokenServer, segment string) (string, error) {
	route := "tenant.mcp"
	if s == tokenServerAPI {
		route = "api"
	}

	return urls.Route(ctx, "halogen."+p.id+"."+route, "tenant", segment)
}

// The URL of s that r calls, under the tenant that its route names or at the panel's URL. A token bound to it works
// there.
func (p *panel) calledURL(r *web.Request, s tokenServer) (string, error) {
	if segment := r.PathValue("tenant"); p.tenancy != nil && segment != "" {
		return p.tenantServerURL(r, s, segment)
	}

	return p.serverURL(r, s), nil
}

// The URL of the consent that a token bound to resource stands on, or false for a resource that is no server of the
// panel.
func (p *panel) consentURLOf(ctx context.Context, resource string) (string, bool) {
	s, ok := tokenServerOf(resource)
	if !ok || p.isServedElsewhere(resource) {
		return "", false
	}

	return p.serverURL(ctx, s), true
}

// Whether resource is a server of another of the application's panels, which may keep their consents and their tokens in
// the same tables.
func (p *panel) isServedElsewhere(resource string) bool {
	owner := p.serverOwner(resource)

	return owner != nil && owner != p
}

// The panel that serves resource, at its own URL or under a tenant, or nil for a URL that no panel has any more, in the
// router's order: a panel's domain, then the tenants' domains, then the panels without one, and in each a fixed path
// before a parameter.
func (p *panel) serverOwner(resource string) *panel {
	server, ok := tokenServerOf(resource)
	address, err := url.Parse(resource)
	if !ok || err != nil {
		return nil
	}
	host, base := strings.ToLower(address.Hostname()), strings.TrimSuffix(address.EscapedPath(), server.path())
	for _, serves := range []func(*panel) bool{
		func(o *panel) bool { return strings.EqualFold(o.serving.domain, host) && o.basePath() == base },
		func(o *panel) bool { return strings.EqualFold(o.serving.domain, host) && o.isTenantBase(base) },
		func(o *panel) bool {
			return o.tenancy != nil && o.tenantOptions.domain != "" && isTenantHost(o.tenantOptions.domain, host) && o.basePath() == base
		},
		func(o *panel) bool { return o.serving.domain == "" && o.basePath() == base },
		func(o *panel) bool { return o.serving.domain == "" && o.isTenantBase(base) },
	} {
		for _, other := range p.siblings.All() {
			if other, ok := other.(*panel); ok && serves(other) {
				return other
			}
		}
	}

	return nil
}

func isTenantHost(domain, host string) bool {
	before, after, _ := strings.Cut(strings.ToLower(domain), "{tenant}")
	label, ok := strings.CutPrefix(host, before)
	if ok {
		label, ok = strings.CutSuffix(label, after)
	}

	return ok && tenant.IsHostLabel(label)
}

// Whether base is the path of a tenant of the panel's, whose tenants have no domain.
func (p *panel) isTenantBase(base string) bool {
	if p.tenancy == nil || p.tenantOptions.domain != "" {
		return false
	}
	before, _, _ := strings.Cut(p.tenantRoutePath(), "{")
	segment, ok := strings.CutPrefix(base, p.basePath()+before)

	return ok && segment != "" && !strings.Contains(segment, "/")
}

// door is a URL at which a user may ask for a token: a server, at the panel's URL or under one of the user's tenants.
type door struct {
	// url is the resource that the token is bound to.
	url    string
	server tokenServer
	// tenant is the tenant whose URL it is, nil at the panel's URL.
	tenant *tenant.Current
}

// The URLs at which user may ask for a token: each server that the panel serves at its own URL, but the API of a panel
// with tenants, which answers under them alone, and each under each tenant of the user's.
func (p *panel) doors(ctx context.Context, user auth.Authenticatable) ([]door, error) {
	tenants, err := p.tenantsOf(ctx, user)
	if err != nil {
		return nil, err
	}
	var doors []door
	for _, s := range tokenServers {
		if !p.hasServer(s) {
			continue
		}
		if p.tenancy == nil || s == tokenServerMCP {
			doors = append(doors, door{url: p.serverURL(ctx, s), server: s})
		}
		for _, membership := range tenants {
			// A segment that isn't one label of a host has no URL with a tenant domain.
			if p.tenantOptions.domain != "" && !tenant.IsHostLabel(membership.Segment) {
				continue
			}
			url, err := p.tenantServerURL(ctx, s, membership.Segment)
			if err != nil {
				return nil, err
			}
			doors = append(doors, door{url: url, server: s, tenant: &membership})
		}
	}

	return doors, nil
}

// The door of user at resource, which a request names with or without the slash at its end, or nil.
func (p *panel) door(ctx context.Context, user auth.Authenticatable, resource string) (*door, error) {
	doors, err := p.doors(ctx, user)
	if err != nil {
		return nil, err
	}
	resource = strings.TrimRight(resource, "/")
	index := slices.IndexFunc(doors, func(d door) bool { return d.url == resource })
	if index < 0 {
		return nil, nil
	}

	return &doors[index], nil
}

// A code for a tenant's URL works in that tenant alone, whatever the consent lets the client do elsewhere.
func (d door) narrow(grant ai.Grant) ai.Grant {
	if d.tenant == nil {
		return grant
	}

	return grant.OnlyTenantIDs(d.tenant.ID())
}

// Whether consent works at the door: under a tenant, a consent that leaves the tenant out asks again.
func (d door) reachedBy(consent ai.Grant) bool {
	if d.tenant == nil {
		return true
	}
	ids, limited := consent.Tenants()

	return !limited || slices.Contains(ids, d.tenant.ID())
}

func (p *panel) doorLabel(ctx context.Context, d door) string {
	if d.tenant == nil {
		return p.trans(ctx, d.server.label(false), nil)
	}

	return p.trans(ctx, d.server.label(true), map[string]string{"tenant": d.tenant.Name})
}
