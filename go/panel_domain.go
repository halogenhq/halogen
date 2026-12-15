package halogen

import (
	"context"
	"fmt"
	"runtime"
	"strings"
	"sync"
	"weak"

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
		p.checks.problem(fmt.Errorf("its domain %q isn't a host, such as write.example.com", domain))
	}
	p.checks.sets("Domain")
	p.serving.domain = domain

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

func (p *Panel[U]) mounted(route *routing.Router) *routing.Router {
	if p.serving.domain != "" {
		return route.Domain(p.serving.domain)
	}

	return route
}

// Two panels on two hosts may share a path, so the domain leads it.
func (p *Panel[U]) channelPath() string {
	return strings.ToLower(p.serving.domain) + p.path
}

var mounts sync.Map

type mount struct {
	app    weak.Pointer[config.Config]
	domain string
	path   string
}

// Laravel may register a panel more than once, and each time it takes its own place again.
func (p *Panel[U]) mountProblem(app *config.Config) error {
	key := mount{app: weak.Make(app), domain: strings.ToLower(p.serving.domain), path: strings.TrimSuffix(p.path, "/")}
	other, taken := mounts.LoadOrStore(key, p.id)
	if !taken {
		runtime.AddCleanup(app, func(key mount) { mounts.Delete(key) }, key)
		return nil
	}
	if other == p.id {
		return nil
	}
	host := ""
	if key.domain != "" {
		host = " on " + key.domain
	}

	return fmt.Errorf("halogen: the panels %s and %s are both at %s%s: give each its own path or domain", other, p.id, p.path, host)
}

// A request may be on a tenant's domain, which the panel's own pages aren't on.
func (p *Panel[U]) ownURL(ctx context.Context, path string) string {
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
