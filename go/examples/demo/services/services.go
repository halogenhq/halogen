// Package services holds what The Forge reads from its environment for its
// own work, beside the framework's configuration.
package services

import (
	"context"

	laravel "go.laravel.com"
	"go.laravel.com/config"
)

// Services is The Forge's own configuration.
type Services struct {
	// PartnerFeedURL is where the syndication partners offer their articles
	// to the magazine, a JSON list of articles.
	PartnerFeedURL string
}

// New reads The Forge's configuration from env.
func New(env *config.Env, _ *laravel.App) Services {
	return Services{
		PartnerFeedURL: env.String("PARTNER_FEED_URL", "https://partners.theforge.example/feed.json"),
	}
}

// From returns the configuration of the application on ctx.
func From(ctx context.Context) *Services {
	return laravel.ServicesOf[*Services](ctx)
}
