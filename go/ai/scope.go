package ai

import (
	"cmp"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"reflect"
	"slices"
	"strings"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/tenant"
)

// Scope is what a credential lets a client ask for. The user's policies and
// what the resource opens still decide what the client gets.
type Scope string

// The scopes, from the least to the most privileged.
const (
	// ScopeRead describes, lists, reads and searches records.
	ScopeRead Scope = "read"
	// ScopeWrite creates and updates records.
	ScopeWrite Scope = "write"
	// ScopeDelete deletes records.
	ScopeDelete Scope = "delete"
	// ScopeActions runs the actions that a resource or a panel opens.
	ScopeActions Scope = "actions"
)

// Scopes returns every scope, from the least to the most privileged.
func Scopes() []Scope {
	return []Scope{ScopeRead, ScopeWrite, ScopeDelete, ScopeActions}
}

// ResourceScope is a scope over every resource, or narrowed to one, as a
// credential holds it: read, or read:posts.
type ResourceScope struct {
	// Scope is the scope.
	Scope Scope
	// Resource is the slug of the resource that the scope is narrowed to,
	// empty for every resource.
	Resource string
}

// ParseResourceScope returns the scope that text writes. There is no
// wildcard.
func ParseResourceScope(text string) (ResourceScope, error) {
	name, resource, narrowed := strings.Cut(text, ":")
	scope := Scope(name)
	if !slices.Contains(Scopes(), scope) || narrowed && !isScopeToken(resource) {
		return ResourceScope{}, fmt.Errorf("%q isn't a scope: expected read, write, delete or actions, alone or narrowed to a resource as read:posts", text)
	}

	return ResourceScope{Scope: scope, Resource: resource}, nil
}

// The characters that RFC 6749 allows in a scope.
func isScopeToken(text string) bool {
	for _, char := range []byte(text) {
		if char < 0x21 || char > 0x7E || char == '"' || char == '\\' {
			return false
		}
	}

	return text != ""
}

// Covers reports whether the scope reaches scope on the resource whose slug
// is resource.
func (s ResourceScope) Covers(scope Scope, resource string) bool {
	return s.Scope == scope && (s.Resource == "" || s.Resource == resource)
}

// String returns the scope as a credential writes it, such as read:posts.
func (s ResourceScope) String() string {
	if s.Resource == "" {
		return string(s.Scope)
	}

	return string(s.Scope) + ":" + s.Resource
}

func (s ResourceScope) compare(other ResourceScope) int {
	return cmp.Or(
		cmp.Compare(slices.Index(Scopes(), s.Scope), slices.Index(Scopes(), other.Scope)),
		strings.Compare(s.Resource, other.Resource),
	)
}

// Grant is the scopes that a credential holds, and the tenants that it works
// in, wherever its user does unless [Grant.OnlyTenants] limits it. The zero
// Grant holds none. It narrows what its user may do, and never widens it.
type Grant struct {
	// Sorted, each once.
	scopes []ResourceScope
	// By their IDs, sorted, each once, when limited.
	tenants []string
	limited bool
}

// NewGrant returns the grant of scopes over every resource, which
// [Grant.Only] narrows:
//
//	ai.NewGrant(ai.ScopeRead).Only("posts", "comments")
func NewGrant(scopes ...Scope) Grant {
	every := make([]ResourceScope, len(scopes))
	for i, scope := range scopes {
		every[i] = ResourceScope{Scope: scope}
	}

	return GrantOf(every...)
}

// GrantOf returns the grant that holds scopes.
func GrantOf(scopes ...ResourceScope) Grant {
	held := slices.Clone(scopes)
	slices.SortFunc(held, ResourceScope.compare)

	return Grant{scopes: slices.Compact(held)}
}

// ParseGrant returns the grant that text writes as OAuth's scope parameter
// does, its scopes between spaces.
func ParseGrant(text string) (Grant, error) {
	var scopes []ResourceScope
	for part := range strings.SplitSeq(text, " ") {
		if part == "" {
			continue
		}
		scope, err := ParseResourceScope(part)
		if err != nil {
			return Grant{}, err
		}
		scopes = append(scopes, scope)
	}

	return GrantOf(scopes...), nil
}

// Only narrows the grant to the resources whose slugs are given. A scope that
// is narrowed already stays on its resource when that is one of them, and
// leaves the grant otherwise.
func (g Grant) Only(resources ...string) Grant {
	var scopes []ResourceScope
	for _, held := range g.scopes {
		for _, resource := range resources {
			if held.Resource == "" || held.Resource == resource {
				scopes = append(scopes, ResourceScope{Scope: held.Scope, Resource: resource})
			}
		}
	}

	return g.holding(scopes)
}

func (g Grant) holding(scopes []ResourceScope) Grant {
	held := GrantOf(scopes...)
	held.tenants, held.limited = g.tenants, g.limited

	return held
}

// OnlyTenants limits the grant to tenants, such as &forge, pointers to
// records of the panel's tenant model: its credential works under their URLs
// alone. Another tenant is a 404, as if its user didn't belong to it, and the
// panel's own URL a 403. A grant that is limited already keeps the tenants
// that both name. It names a tenant by its model and its key, so a tenant that
// takes another's slug gets none of its credentials.
func (g Grant) OnlyTenants[T any](tenants ...*T) (Grant, error) {
	column, err := bind.KeyColumn(reflect.TypeFor[T]())
	if err != nil {
		return Grant{}, err
	}
	ids := make([]string, len(tenants))
	for i, record := range tenants {
		key, err := model.RouteKey(record, column)
		if err != nil {
			return Grant{}, err
		}
		ids[i] = tenant.ID(reflect.TypeFor[T]().Name(), key)
	}

	return g.OnlyTenantIDs(ids...), nil
}

// OnlyTenantIDs limits the grant as [Grant.OnlyTenants] does, to the tenants
// whose IDs are ids, such as those that [Grant.Tenants] returns of another
// grant.
func (g Grant) OnlyTenantIDs(ids ...string) Grant {
	within := slices.Compact(slices.Sorted(slices.Values(ids)))
	if g.limited {
		within = slices.DeleteFunc(within, func(id string) bool { return !slices.Contains(g.tenants, id) })
	}
	g.tenants, g.limited = within, true

	return g
}

// Tenants returns the IDs of the tenants that the grant is limited to, each
// its model's name and its key, such as Publication:1, and whether it is
// limited at all.
func (g Grant) Tenants() ([]string, bool) {
	return slices.Clone(g.tenants), g.limited
}

// Allows reports whether the grant reaches scope on the resource whose slug is
// resource.
func (g Grant) Allows(scope Scope, resource string) bool {
	return slices.ContainsFunc(g.scopes, func(held ResourceScope) bool { return held.Covers(scope, resource) })
}

// Needed returns the scope to ask for when the grant doesn't reach scope on
// resource: narrowed to the resource for a grant whose scopes are all
// narrowed, and over every resource for any other.
func (g Grant) Needed(scope Scope, resource string) ResourceScope {
	if len(g.scopes) > 0 && !slices.ContainsFunc(g.scopes, func(held ResourceScope) bool { return held.Resource == "" }) {
		return ResourceScope{Scope: scope, Resource: resource}
	}

	return ResourceScope{Scope: scope}
}

// IsWithin reports whether other reaches everything that the grant reaches, in
// every tenant where the grant works.
func (g Grant) IsWithin(other Grant) bool {
	if other.limited && (!g.limited || slices.ContainsFunc(g.tenants, func(id string) bool { return !slices.Contains(other.tenants, id) })) {
		return false
	}

	return !slices.ContainsFunc(g.scopes, func(held ResourceScope) bool {
		if held.Resource == "" {
			return !slices.Contains(other.scopes, held)
		}

		return !other.Allows(held.Scope, held.Resource)
	})
}

// Scopes returns the grant's scopes, from the least to the most privileged,
// each scope's resources by their slugs.
func (g Grant) Scopes() []ResourceScope {
	return slices.Clone(g.scopes)
}

// IsEmpty reports whether the grant lets a client do nothing: it holds no
// scope, or is limited to no tenant.
func (g Grant) IsEmpty() bool {
	return len(g.scopes) == 0 || g.limited && len(g.tenants) == 0
}

// String returns the grant as OAuth's scope parameter writes it, such as
// "read:posts write:posts".
func (g Grant) String() string {
	return strings.Join(g.texts(), " ")
}

func (g Grant) texts() []string {
	texts := make([]string, len(g.scopes))
	for i, scope := range g.scopes {
		texts[i] = scope.String()
	}

	return texts
}

// A reader that knows no tenants fails on a limited grant, so that it never
// takes it for a whole one.
type limitedGrant struct {
	Scopes  []string  `json:"scopes"`
	Tenants *[]string `json:"tenants"`
}

// MarshalJSON writes the grant as the list of its scopes, or with the tenants
// that it is limited to as {"scopes": [..], "tenants": [..]}.
func (g Grant) MarshalJSON() ([]byte, error) {
	if g.limited {
		return json.Marshal(limitedGrant{Scopes: g.texts(), Tenants: &g.tenants})
	}

	return json.Marshal(g.texts())
}

// UnmarshalJSON reads what MarshalJSON writes, and refuses anything else.
func (g *Grant) UnmarshalJSON(data []byte) error {
	var texts []string
	var tenants *[]string
	if jsontext.Value(data).Kind() == '{' {
		var limited limitedGrant
		if err := json.Unmarshal(data, &limited, json.RejectUnknownMembers(true)); err != nil {
			return err
		}
		if limited.Tenants == nil {
			return errors.New("a limited grant names its tenants")
		}
		texts, tenants = limited.Scopes, limited.Tenants
	} else if err := json.Unmarshal(data, &texts); err != nil {
		return err
	}
	scopes := make([]ResourceScope, len(texts))
	for i, text := range texts {
		scope, err := ParseResourceScope(text)
		if err != nil {
			return err
		}
		scopes[i] = scope
	}
	*g = GrantOf(scopes...)
	if tenants != nil {
		*g = g.OnlyTenantIDs(*tenants...)
	}

	return nil
}
