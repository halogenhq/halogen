package halogentest

import (
	"context"
	"slices"
	"sync"
	"testing"

	"halogenhq.dev/halogen"
)

// GlobalSearchProviders returns the IDs of the global search providers with
// a group of results, in the order of their groups.
func GlobalSearchProviders(groups []halogen.GlobalSearchGroup) []string {
	var ids []string
	for _, group := range groups {
		if group.Provider != "" {
			ids = append(ids, group.Provider)
		}
	}

	return ids
}

// AssertGlobalSearchProviderResults checks that the provider id has a group
// of results whose titles are titles, in their order.
func AssertGlobalSearchProviderResults(t testing.TB, groups []halogen.GlobalSearchGroup, id string, titles ...string) {
	t.Helper()
	index := slices.IndexFunc(groups, func(group halogen.GlobalSearchGroup) bool { return group.Provider == id })
	if index < 0 {
		t.Fatalf("no group of the provider %s, but the providers are %v", id, GlobalSearchProviders(groups))
	}
	var found []string
	for _, result := range groups[index].Results {
		found = append(found, result.Title)
	}
	if !slices.Equal(found, titles) {
		t.Errorf("the results of the global search provider %s are %q, not %q", id, found, titles)
	}
}

// FakeGlobalSearchProvider is a global search provider that searches
// nothing, for a test of a panel whose host or plugin adds its own: it
// answers every search with the results that Result gave it, and records
// each search, which its assertions read:
//
//	help := halogentest.NewFakeGlobalSearchProvider[models.User]("help-center", "Help center").Result("Writing a post", "/help/posts")
//	panel.GlobalSearchProviders(help)
//
//	groups := halogentest.AssertGlobalSearch(t, halogentest.GlobalSearch(editor, "/admin", "post"))
//	halogentest.AssertGlobalSearchProviderResults(t, groups, "help-center", "Writing a post")
//	help.AssertSearched(t, "post")
type FakeGlobalSearchProvider[U any] struct {
	id, label string
	results   []halogen.GlobalSearchResult
	mu        sync.Mutex
	searches  []string
}

// NewFakeGlobalSearchProvider returns a provider whose ID is id and whose
// group the palette heads with label, which finds nothing.
func NewFakeGlobalSearchProvider[U any](id, label string) *FakeGlobalSearchProvider[U] {
	return &FakeGlobalSearchProvider[U]{id: id, label: label}
}

// Result adds a result titled title, which opens url, to what every search
// finds.
func (f *FakeGlobalSearchProvider[U]) Result(title, url string) *FakeGlobalSearchProvider[U] {
	f.results = append(f.results, halogen.GlobalSearchResult{Title: title, URL: url})

	return f
}

// ID returns the provider's ID.
func (f *FakeGlobalSearchProvider[U]) ID() string {
	return f.id
}

// Label returns the provider's label.
func (f *FakeGlobalSearchProvider[U]) Label(context.Context) string {
	return f.label
}

// Results records search and returns the provider's results.
func (f *FakeGlobalSearchProvider[U]) Results(_ context.Context, _ *U, search string) ([]halogen.GlobalSearchResult, error) {
	f.mu.Lock()
	defer f.mu.Unlock()
	f.searches = append(f.searches, search)

	return slices.Clone(f.results), nil
}

// Searches returns the searches that the provider ran, in their order.
func (f *FakeGlobalSearchProvider[U]) Searches() []string {
	f.mu.Lock()
	defer f.mu.Unlock()

	return slices.Clone(f.searches)
}

// AssertSearched checks that the provider ran search, as the panel trimmed
// it.
func (f *FakeGlobalSearchProvider[U]) AssertSearched(t testing.TB, search string) {
	t.Helper()
	if searches := f.Searches(); !slices.Contains(searches, search) {
		t.Errorf("the global search provider %s never searched %q, but searched %q", f.id, search, searches)
	}
}

// AssertNothingSearched checks that the provider ran no search.
func (f *FakeGlobalSearchProvider[U]) AssertNothingSearched(t testing.TB) {
	t.Helper()
	if searches := f.Searches(); len(searches) > 0 {
		t.Errorf("the global search provider %s searched %q", f.id, searches)
	}
}
