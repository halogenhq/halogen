package halogen

import (
	"context"
	"fmt"
	"strings"

	"go.laravel.com/config"
	"go.laravel.com/routing"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/registry"
	"halogenhq.dev/halogen/internal/tenant"
)

type panelServing struct {
	domain         string
	middleware     []web.Middleware
	authMiddleware []web.Middleware
}

// Domain mounts the panel on the host domain alone, such as
// write.example.com, at its Path, through Laravel Go's domain routes:
// its routes answer requests for that host, and its URLs, the links of its
// mails and jobs among them, name it. In production Laravel Go answers
// only APP_URL's host and its subdomains, so a domain outside them is one
// that the application's TrustHosts lists.
//
// A tenant domain still answers each tenant on its own host, and the
// panel's own pages, such as its login, on domain. The application fails to
// start when domain isn't a host, or when two panels share a domain and a
// path.
func (p *Panel[U]) Domain(domain string) *Panel[U] {
	if !isHost(domain) {
		p.engine.checks.problem(fmt.Errorf("its domain %q isn't a host, such as write.example.com", domain))
	}
	p.engine.checks.sets("Domain")
	p.engine.serving.domain = domain

	return p
}

func isHost(domain string) bool {
	for label := range strings.SplitSeq(domain, ".") {
		if !tenant.IsHostLabel(label) {
			return false
		}
	}

	return true
}

func (p *panel) mounted(route *routing.Router) *routing.Router {
	if p.serving.domain != "" {
		return route.Domain(p.serving.domain)
	}

	return route
}

// Two panels on two hosts may share a path, so the domain leads it.
func (p *panel) channelPath() string {
	return strings.ToLower(p.serving.domain) + p.path
}

// rowsPath names the panel in the rows of its saved views, discussions, drafts and activity: by its path, which the rows
// of every version hold, with the domain only where another panel has the same path. No panel there may read the rows
// that they shared, so the one without a domain takes a star, which no domain has.
func (p *panel) rowsPath() string {
	switch {
	case !p.sharesPath:
		return p.path
	case p.serving.domain == "":
		return "*" + p.path
	}

	return p.channelPath()
}

// tellsApart notes the panels, among others, whose rows only their domains tell from p's.
func (p *panel) tellsApart(others []registry.Panel) {
	p.sharesPath = false
	for _, other := range others {
		if other, ok := other.(*panel); ok && other != p && strings.TrimSuffix(other.path, "/") == strings.TrimSuffix(p.path, "/") {
			p.sharesPath, other.sharesPath = true, true
		}
	}
}

// A request may be on a tenant's domain, which the panel's own pages aren't on.
func (p *panel) ownURL(ctx context.Context, path string) string {
	if p.serving.domain != "" {
		home := "dashboard"
		if p.tenancy != nil {
			home = "home"
		}
		if root, err := urls.Route(ctx, "halogen."+p.id+"."+home); err == nil {
			return root + strings.TrimPrefix(path, strings.TrimSuffix(p.path, "/"))
		}
	}
	if p.tenancy != nil && p.tenantOptions.domain != "" {
		return config.From(ctx).App.URL + path
	}

	return urls.To(ctx, path)
}
