package models

//#region tenancy/set-up/1
import (
	"context"
	"time"

	"go.laravel.com/model"
)

// Store is a shop with its own team.
type Store struct {
	ID        int64     `json:"id"`
	Name      string    `json:"name"`
	Slug      string    `json:"slug"`
	Logo      *string   `json:"logo"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`
	Users     []User    `json:"users,omitzero" model:"belongs_to_many"`
}

// RouteKeyName gives the store its address.
func (Store) RouteKeyName() string { return "slug" }

// TenantName labels the store in the switcher.
func (s Store) TenantName() string { return s.Name }

// TenantAvatarURL supplies the store's logo when it has one.
func (s Store) TenantAvatarURL() *string { return s.Logo }

func (u *User) stores() *model.Builder[Store] {
	stores := model.Query[Store]()
	if u.Role == RoleAdmin {
		return stores
	}
	return stores.WhereHas("users", func(team *model.Builder[User]) *model.Builder[User] {
		return team.WhereEq("users.id", u.ID)
	})
}

// Tenants lists the shops this team member can enter.
func (u *User) Tenants(ctx context.Context) ([]Store, error) {
	return u.stores().OrderBy("name").OrderBy("id").Get(ctx)
}

// CanAccessTenant checks membership even on a direct visit.
func (u *User) CanAccessTenant(ctx context.Context, store *Store) (bool, error) {
	return u.stores().WhereEq("id", store.ID).Exists(ctx)
}

//#endregion tenancy/set-up/1
