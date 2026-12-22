// Package registry holds what the panels of one application share: the
// panels, in the order they register, where each is mounted, the plugins that
// they install and the stores that they register.
package registry

import (
	"context"
	"crypto/sha256"
	"encoding/hex"
	"fmt"
	"reflect"
	"slices"
	"strings"

	laravel "go.laravel.com"

	"halogenhq.dev/halogen/internal/names"
)

// Panel is a panel, whatever its users.
type Panel interface {
	// ID returns the panel's ID, such as admin.
	ID() string
	// UserType returns the type of the panel's users.
	UserType() reflect.Type
}

// Panels are the panels of one application.
type Panels struct {
	panels      []Panel
	mounts      map[mount]string
	plugins     []string
	stores      map[reflect.Type]store
	credentials map[string]credentials
	routes      []mount
	bells       []bell
}

type mount struct{ domain, path string }

type store struct {
	owner string
	value laravel.Package
}

type bell struct {
	store any
	users reflect.Type
}

type credentials struct {
	owner string
	users reflect.Type
}

// For returns the panels of the application that app registers.
func For(app *laravel.Registrar) *Panels {
	return laravel.Builder[Panels](app)
}

// From returns the panels of ctx's application.
func From(ctx context.Context) *Panels {
	return laravel.ServicesOf[*Panels](ctx)
}

// Add adds panel, which is at path on domain, or on every host when domain is
// empty. It fails when another panel has its ID or its place.
func (p *Panels) Add(panel Panel, domain, path string) error {
	if _, taken := p.Find(panel.ID()); taken {
		return fmt.Errorf("halogen: two panels have the ID %s: give each its own", panel.ID())
	}
	at := mount{domain: strings.ToLower(domain), path: strings.TrimSuffix(path, "/")}
	if other, taken := p.mounts[at]; taken {
		host := ""
		if at.domain != "" {
			host = " on " + at.domain
		}

		return fmt.Errorf("halogen: the panels %s and %s are both at %s%s: give each its own path or domain", other, panel.ID(), path, host)
	}
	if p.mounts == nil {
		p.mounts = map[mount]string{}
	}
	p.mounts[at] = panel.ID()
	p.panels = append(p.panels, panel)

	return nil
}

// All returns the panels in the order they registered.
func (p *Panels) All() []Panel {
	return p.panels
}

// Find returns the panel whose ID is id.
func (p *Panels) Find(id string) (Panel, bool) {
	index := slices.IndexFunc(p.panels, func(panel Panel) bool { return panel.ID() == id })
	if index < 0 {
		return nil, false
	}

	return p.panels[index], true
}

// UserType returns what tells the users of type kind from another panel's
// with the same keys: the name of their type, or "" where every panel has
// users of one type. It goes by the declared types alone, so that each
// process of the application gives the same.
func (p *Panels) UserType(kind reflect.Type) string {
	others := map[reflect.Type]bool{}
	for _, panel := range p.panels {
		if other := panel.UserType(); other != kind {
			others[other] = true
		}
	}
	if len(others) == 0 {
		return ""
	}
	short, whole := TypeNames(kind)
	if short == "" {
		return whole
	}
	for other := range others {
		if name, _ := TypeNames(other); name == short {
			return whole
		}
	}

	return short
}

// The longest type's name that a channel's name takes whole.
const typeNameLength = 64

// TypeNames returns what UserType calls kind: its own name, such as
// customer, or with a hash of its identity where another type has the name.
// Short is empty for a name that a channel's name can't hold, and whole is
// then the hash alone.
func TypeNames(kind reflect.Type) (short, whole string) {
	sum := sha256.Sum256([]byte(TypeIdentity(kind)))
	hash := hex.EncodeToString(sum[:8])
	declared, _, _ := strings.Cut(kind.Name(), "[")
	name := names.Kebab(declared)
	if !names.IsKebab(name) || len(name) > typeNameLength {
		return "", hash
	}

	return name, name + "-" + hash
}

// TypeIdentity is the name that no other type has, with its package's path.
func TypeIdentity(kind reflect.Type) string {
	return kind.PkgPath() + "." + kind.Name()
}

// Install reports whether the plugin whose ID is id is still to install, which
// the first panel that asks does.
func (p *Panels) Install(id string) bool {
	if slices.Contains(p.plugins, id) {
		return false
	}
	p.plugins = append(p.plugins, id)

	return true
}

// Claim reports whether the route at path on domain, or on every host when
// domain is empty, is still to register, which the first panel that asks
// does. The application refuses a route registered twice.
func (p *Panels) Claim(domain, path string) bool {
	at := mount{domain: strings.ToLower(domain), path: path}
	if slices.Contains(p.routes, at) {
		return false
	}
	p.routes = append(p.routes, at)

	return true
}

// Keep records that owner, such as the admin panel, registers value. Laravel
// registers one package of each type, so it fails when another owner registers
// a different value of the type.
func (p *Panels) Keep(owner string, value laravel.Package) error {
	kind := reflect.TypeOf(value)
	if other, ok := p.stores[kind]; ok {
		if reflect.DeepEqual(other.value, value) {
			return nil
		}

		name, _, _ := strings.Cut(strings.TrimPrefix(kind.String(), "*"), "[")

		return fmt.Errorf("halogen: %s and %s have different %s stores, and an application has one: give both the same", other.owner, owner, name)
	}
	if p.stores == nil {
		p.stores = map[reflect.Type]store{}
	}
	p.stores[kind] = store{owner: owner, value: value}

	return nil
}

// Credentials records that owner, such as the admin panel, keeps the access
// tokens of its users, of the type users, in table. A row names its user by
// the key alone, so it fails when another panel keeps those of another type
// there: a token of one would act as the user of the other with the same key.
func (p *Panels) Credentials(owner, table string, users reflect.Type) error {
	if other, ok := p.credentials[table]; ok && other.users != users {
		return fmt.Errorf("halogen: %s and %s keep the access tokens of %s and of %s in %s, where a token of one would act as a user of the other: give each its own table", other.owner, owner, other.users, users, table)
	}
	if p.credentials == nil {
		p.credentials = map[string]credentials{}
	}
	p.credentials[table] = credentials{owner: owner, users: users}

	return nil
}

// Bell returns the type of the users whose notifications store keeps, which
// the first panel that shows them sets. A row names its user by the key
// alone, so a user of another type would read those of the one with the same
// key. A store is a pointer, which another is only when it's the same one, or
// a value that tells its rows, as a table's.
func (p *Panels) Bell(store any, users reflect.Type) reflect.Type {
	for _, bell := range p.bells {
		if isSame(bell.store, store) {
			return bell.users
		}
	}
	p.bells = append(p.bells, bell{store: store, users: users})

	return users
}

// Notifies reports whether store keeps the notifications of users of type
// kind: any but another type's than its panels'.
func (p *Panels) Notifies(store any, kind reflect.Type) bool {
	for kind != nil && kind.Kind() == reflect.Pointer {
		kind = kind.Elem()
	}
	isPanels := slices.ContainsFunc(p.panels, func(panel Panel) bool { return panel.UserType() == kind })

	return !isPanels || !slices.ContainsFunc(p.bells, func(bell bell) bool {
		return bell.users != kind && isSame(bell.store, store)
	})
}

// A host's store may be a value that holds a map, which nothing compares.
func isSame(store, other any) bool {
	return reflect.ValueOf(store).Comparable() && reflect.ValueOf(other).Comparable() && store == other
}
