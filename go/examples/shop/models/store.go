package models

//#region users-and-access/tenancy/set-up-1
import (
	"context"
	"time"

	"go.laravel.com/model"
)

// Store is a shop with its own team.
type Store struct {
	model.Model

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
	return stores.WhereRelationEq("users", "users.id", u.ID)
}

// Tenants lists the shops this team member can enter.
func (u *User) Tenants(ctx context.Context) ([]Store, error) {
	return u.stores().OrderBy("name").OrderBy("id").Get(ctx)
}

// CanAccessTenant checks membership even on a direct visit.
func (u *User) CanAccessTenant(ctx context.Context, store *Store) (bool, error) {
	return u.stores().WhereEq("id", store.ID).Exists(ctx)
}

//#endregion users-and-access/tenancy/set-up-1

//#region users-and-access/tenancy/default-tenant

// DefaultTenant opens the panel on the oldest of the user's stores.
func (u *User) DefaultTenant(ctx context.Context) (*Store, error) {
	stores, err := u.stores().OrderBy("created_at").OrderBy("id").Limit(1).Get(ctx)
	if err != nil || len(stores) == 0 {
		return nil, err
	}

	return &stores[0], nil
}

//#endregion users-and-access/tenancy/default-tenant

//#region users-and-access/tenant-pages/current-tenant-label

// CurrentTenantLabel is the line above the store's name in the menu.
func (Store) CurrentTenantLabel(context.Context) string { return "Current store" }

//#endregion users-and-access/tenant-pages/current-tenant-label
