package halogen

import (
	"context"
	"fmt"
	"strings"

	"go.laravel.com/config"
	"go.laravel.com/routing"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/tenant"
)

type panelServing struct {
	domain         string
	middleware     []web.Middleware
	authMiddleware []web.Middleware
}

// Domain mounts the panel on the host domain alone, such as
// write.example.com, at its Path, through Laravel for Go's domain routes:
// its routes answer requests for that host, and its URLs, the links of its
// mails and jobs among them, name it. In production Laravel for Go answers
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
