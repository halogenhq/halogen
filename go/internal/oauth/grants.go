package oauth

import (
	"slices"

	"halogenhq.dev/halogen/ai"
)

// WhereAllowed limits grant to the tenants of allowed. A client's request
// names scopes alone, so it works where the user let the client work.
func WhereAllowed(grant, allowed ai.Grant) ai.Grant {
	if ids, limited := allowed.Tenants(); limited {
		return grant.OnlyTenantIDs(ids...)
	}

	return grant
}

// Whether earlier works in every tenant where grant does, whatever their scopes.
func reachesNoFurther(grant, earlier ai.Grant) bool {
	scopeless := ai.NewGrant()

	return WhereAllowed(scopeless, grant).IsWithin(WhereAllowed(scopeless, earlier))
}

// What grant, a user's answer, lets a client do that earlier didn't.
func beyond(grant, earlier ai.Grant) ai.Grant {
	added := slices.DeleteFunc(grant.Scopes(), func(scope ai.ResourceScope) bool {
		return WhereAllowed(ai.GrantOf(scope), grant).IsWithin(earlier)
	})

	return WhereAllowed(ai.GrantOf(added...), grant)
}

// The consent after the user answered grant to a client that held earlier. An answer for further tenants drops the
// earlier scopes, which its page didn't show, rather than take them there.
func over(grant, earlier ai.Grant) ai.Grant {
	scopes := beyond(grant, earlier).Scopes()
	if reachesNoFurther(grant, earlier) {
		scopes = append(scopes, earlier.Scopes()...)
	}

	return WhereAllowed(ai.GrantOf(scopes...), grant)
}

func same(grant, other ai.Grant) bool {
	own, limited := grant.Tenants()
	others, otherLimited := other.Tenants()

	return slices.Equal(grant.Scopes(), other.Scopes()) && limited == otherLimited && slices.Equal(own, others)
}
