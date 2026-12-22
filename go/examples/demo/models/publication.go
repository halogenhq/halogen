package models

import (
	"context"
	"time"

	"go.laravel.com/lang"
	"go.laravel.com/model"
)

// Publication is a title of the publisher: The Forge, and its sister title
// The Anvil. Its staff belong to it through the publication_user table, and
// the panels find it by its slug, as /admin/forge.
type Publication struct {
	model.Model

	ID   int64  `json:"id"`
	Name string `json:"name"`
	Slug string `json:"slug"`
	// Tagline is the line under the title on the website's masthead.
	Tagline *string `json:"tagline"`
	// Logo is the path of the title's logo on the public disk, which the
	// tenant menu shows.
	Logo *string `json:"logo"`
	// Color is the title's accent, as #c9f31d.
	Color     *string   `json:"color"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`

	Users []User `json:"users,omitzero" model:"belongs_to_many"`
}

// RouteKeyName names a title in its URLs by its slug.
func (Publication) RouteKeyName() string {
	return "slug"
}

// TenantName names the title in the tenant menu.
func (p Publication) TenantName() string {
	return p.Name
}

// TenantAvatarURL shows the title's logo, on the public disk, in the tenant
// menu, or its initials without one.
func (p Publication) TenantAvatarURL() *string {
	if p.Logo == nil {
		return nil
	}

	return new("/storage/" + *p.Logo)
}

// CurrentTenantLabel heads the title's name in the tenant menu, which tells it
// from the panel's brand, the magazine's name too, in the staff member's
// language.
func (Publication) CurrentTenantLabel(ctx context.Context) string {
	return lang.Get(ctx, "Current publication")
}
