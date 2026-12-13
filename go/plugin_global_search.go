package halogen

import (
	"context"
	"fmt"
	"slices"

	laravel "go.laravel.com"

	"halogenhq.dev/halogen/internal/safeurl"
)

// GlobalSearchProvider is a search of the host's or a plugin's own, such as
// a help center's articles, whose results the command palette shows as a
// group of their own after the resources' groups, in the order the panel
// added the providers. The search that Results receives is trimmed, at most
// 1,000 characters long and never empty, and the provider decides what user
// may find, as a resource's policy does for its records. It runs within the
// search's budget of two seconds with the resources: one that runs over it
// is left out and logged, and its error fails the search. A result whose URL
// or link has a scheme that the panel doesn't link to, such as javascript:,
// is dropped and reported.
type GlobalSearchProvider[U any] interface {
	// ID returns the provider's ID among the panel's providers, in kebab
	// case, such as help-center, which its group names on the wire.
	ID() string
	// Label returns what heads the provider's group, in the locale of ctx.
	Label(ctx context.Context) string
	// Results returns what search finds for user, in the order the palette
	// lists it.
	Results(ctx context.Context, user *U, search string) ([]GlobalSearchResult, error)
}

// GlobalSearchProvider adds provider, whose results the palette shows after
// the resources', as Filament's globalSearch(GlobalSearchProvider) does,
// but beside the resources' search rather than in its place. The palette
// searches with a provider even when no resource is searchable. The panel
// fails to boot when its ID isn't in kebab case, when another provider has
// the same ID, and when the panel is WithoutGlobalSearch.
func (p *Panel[U]) GlobalSearchProvider(provider GlobalSearchProvider[U]) *Panel[U] {
	id := provider.ID()
	switch {
	case !IsKebab(id):
		p.checks.problem(fmt.Errorf("the global search provider ID %q isn't in kebab case, as help-center", id))
	case slices.ContainsFunc(p.searchProviders, func(other GlobalSearchProvider[U]) bool { return other.ID() == id }):
		p.checks.problem(fmt.Errorf("two global search providers have the ID %s: give each its own", id))
	}
	p.searchProviders = append(p.searchProviders, provider)

	return p
}

// searchProviderProblems returns a problem for each provider of a panel
// without a global search.
func (p *Panel[U]) searchProviderProblems() []error {
	var problems []error
	if p.palette.disabled {
		for _, provider := range p.searchProviders {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's global search provider %s searches in a panel without a global search: drop WithoutGlobalSearch", p.id, provider.ID()))
		}
	}

	return problems
}

// providerGroup returns the group of what provider finds for the user of
// ctx, without the results whose URL or a link's URL has a scheme that the
// panel doesn't link to, each of which is reported.
func providerGroup[U any](ctx context.Context, provider GlobalSearchProvider[U], user *U, text string) (GlobalSearchGroup, error) {
	results, err := provider.Results(ctx, user, text)
	if err != nil {
		return GlobalSearchGroup{}, err
	}
	safe := slices.DeleteFunc(results, func(result GlobalSearchResult) bool {
		unsafe := !safeurl.IsSafe(result.URL) || slices.ContainsFunc(result.Actions, func(action GlobalSearchAction) bool { return !safeurl.IsSafe(action.URL) })
		if unsafe {
			laravel.Report(ctx, fmt.Errorf("halogen: the global search provider %s returned a result whose URL has a scheme that the panel doesn't link to, so it isn't a result", provider.ID()))
		}
		return unsafe
	})

	return GlobalSearchGroup{Provider: provider.ID(), Label: provider.Label(ctx), Results: safe}, nil
}
