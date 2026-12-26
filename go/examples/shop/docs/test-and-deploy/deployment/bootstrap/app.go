// Package bootstrap holds the examples for docs/production/deployment.md.
package bootstrap

//#region test-and-deploy/deployment/3
import (
	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/middleware"

	"shop/bootstrap"
)

// Options returns Shop's application behind its load balancer, which
// answers the store's host and its subdomains.
func Options() laravel.Options {
	options := bootstrap.Options()
	options.Middleware = func(m *laravel.Middleware, _ *config.Config) {
		m.TrustedProxies = []string{"10.0.0.0/8"}
		m.Replace(middleware.TrustHosts{Hosts: []string{"shop.example.com", "*.shop.example.com"}})
	}

	return options
}

//#endregion test-and-deploy/deployment/3
