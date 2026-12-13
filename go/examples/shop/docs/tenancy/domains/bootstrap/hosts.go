// Package bootstrap sets the hosts in Serve tenants on their own domains.
package bootstrap

//#region tenancy/domains/3
import (
	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/middleware"
)

// Hosts admits the application host and its stores.
func Hosts(m *laravel.Middleware, _ *config.Config) {
	m.Replace(middleware.TrustHosts{Hosts: []string{"shop.example.com", "*.shop.example.com"}})
}

//#endregion tenancy/domains/3
