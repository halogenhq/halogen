package ai

import (
	"cmp"
	"encoding/json/v2"
	"fmt"
	"slices"
	"strings"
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

// Grant is the scopes that a credential holds. The zero Grant holds none. It
// narrows what its user may do, and never widens it.
type Grant struct {
	// Sorted, each once.
	scopes []ResourceScope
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

	return Grant{slices.Compact(held)}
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

	return GrantOf(scopes...)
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

// IsWithin reports whether other reaches everything that the grant reaches.
func (g Grant) IsWithin(other Grant) bool {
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

// IsEmpty reports whether the grant holds no scope.
func (g Grant) IsEmpty() bool {
	return len(g.scopes) == 0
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

// MarshalJSON writes the grant as the list of its scopes.
func (g Grant) MarshalJSON() ([]byte, error) {
	return json.Marshal(g.texts())
}

// UnmarshalJSON reads a list of scopes, and refuses one that isn't.
func (g *Grant) UnmarshalJSON(data []byte) error {
	var texts []string
	if err := json.Unmarshal(data, &texts); err != nil {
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

	return nil
}
