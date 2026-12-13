// Package bootstrap holds Shop's trust of its load balancer and its hosts, of
// the Go edition's page "Deploy a panel" (docs/go/deployment/deployment.md).
package bootstrap

//#region deployment/deployment/3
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
		m.Proxies = []string{"10.0.0.0/8"}
		m.Replace(middleware.TrustHosts{Hosts: []string{"shop.example.com", "*.shop.example.com"}})
	}

	return options
}

//#endregion deployment/deployment/3
