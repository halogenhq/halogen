// Package bootstrap holds the samples for docs/users/tenant-domains-and-billing.md.
package bootstrap

//#region users-and-access/tenant-pages/domains-3
import (
	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/middleware"
)

// Hosts admits the application host and its stores.
func Hosts(m *laravel.Middleware, _ *config.Config) {
	m.Replace(middleware.TrustHosts{Hosts: []string{"shop.example.com", "*.shop.example.com"}})
}

//#endregion users-and-access/tenant-pages/domains-3
