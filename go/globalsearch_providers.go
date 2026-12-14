package halogen

import (
	"context"
	"fmt"
	"slices"

	laravel "go.laravel.com"
	"go.laravel.com/auth"

	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/safeurl"
)

// GlobalSearchProvider is a search of the host's or a plugin's own, such as
// a help center's articles, whose results the command palette shows as a
// group of their own after the resources' groups:
//
//	type helpCenter struct{}
//
//	func (helpCenter) ID() string                    { return "help-center" }
//	func (helpCenter) Label(context.Context) string { return "Help center" }
//	func (helpCenter) Results(ctx context.Context, _ *models.User, search string) ([]halogen.GlobalSearchResult, error) {
//		return articles.Search(ctx, search)
//	}
//
// The search that Results receives is trimmed, at most 1,000 characters
// long and never empty. The provider decides what the user may find, as a
// resource's policy does for its records. It runs within the search's
// budget of two seconds with the resources: one that runs over it is left
// out and logged, and its error fails the search, as a resource's does. A
// result whose URL, or one of its actions' URLs, has a scheme that the panel
// doesn't link to, such as javascript:, is dropped and reported.
type GlobalSearchProvider[U any] interface {
	// ID returns the provider's ID among the panel's providers, in kebab
	// case, such as help-center, which its group names.
	ID() string
	// Label returns what the palette heads the provider's group with, in
	// the request's locale.
	Label(ctx context.Context) string
	// Results returns what search finds for user, in the order the palette
	// lists it.
	Results(ctx context.Context, user *U, search string) ([]GlobalSearchResult, error)
}

// GlobalSearchProviders adds searches of the host's or a plugin's own to
// the command palette, each a group after the resources' groups, in the
// order they are added. The palette searches with a provider even when no
// resource is searchable. The panel fails to boot when a provider's ID
// isn't in kebab case, when two providers share an ID, and with
// WithoutGlobalSearch.
func (p *Panel[U]) GlobalSearchProviders(providers ...GlobalSearchProvider[U]) *Panel[U] {
	p.palette.providers = append(p.palette.providers, providers...)

	return p
}

// searchProviders returns the panel's global search providers.
func (p *Panel[U]) searchProviders() []GlobalSearchProvider[U] {
	return p.palette.providers
}

// globalSearchProblems returns what keeps the command palette from
// working: a provider whose ID isn't in kebab case or is another's, a
// provider in a panel without a global search, and no key binding.
func (p *Panel[U]) globalSearchProblems() []error {
	var problems []error
	var ids []string
	for _, provider := range p.searchProviders() {
		id := provider.ID()
		if !names.IsKebab(id) {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's global search provider ID %q isn't in kebab case, such as help-center", p.id, id))
		}
		if slices.Contains(ids, id) {
			problems = append(problems, fmt.Errorf("halogen: the %s panel has two global search providers with the ID %q: give each its own", p.id, id))
		}
		ids = append(ids, id)
		if p.palette.disabled {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's global search provider %q searches in a panel without a global search: drop WithoutGlobalSearch", p.id, id))
		}
	}
	if p.palette.bindings != nil && len(p.palette.bindings) == 0 {
		problems = append(problems, fmt.Errorf("halogen: the %s panel's global search needs a key binding that opens the palette: give GlobalSearchKeyBindings one, such as mod+k", p.id))
	}

	return problems
}

// providerGroup returns the group of provider's results for the user on
// ctx, without the results that link to an unsafe URL, each reported.
func providerGroup[U any](ctx context.Context, provider GlobalSearchProvider[U], text string) (GlobalSearchGroup, error) {
	results, err := provider.Results(ctx, auth.User[U](ctx), text)
	if err != nil {
		return GlobalSearchGroup{}, err
	}
	safe := results[:0:0]
	for _, result := range results {
		if !safeurl.IsSafe(result.URL) || slices.ContainsFunc(result.Actions, func(action GlobalSearchAction) bool { return !safeurl.IsSafe(action.URL) }) {
			laravel.Report(ctx, fmt.Errorf("halogen: the global search provider %s returned a result whose URL has a scheme that the panel doesn't link to, so it isn't a result", provider.ID()))
			continue
		}
		safe = append(safe, result)
	}

	return GlobalSearchGroup{Provider: provider.ID(), Label: provider.Label(ctx), Results: safe}, nil
}
