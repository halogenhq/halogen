package halogentest

import (
	"context"
	"slices"
	"sync"
	"testing"

	"halogenhq.dev/halogen"
)

// FakeGlobalSearchProvider is a global search provider that finds the
// results it was given for every search and records each search it ran,
// for a test of what the palette shows of a host's or a plugin's provider:
//
//	help := halogentest.NewFakeGlobalSearchProvider[models.User]("help-center", "Help center").
//		Result("Writing a post", "/help/posts")
//	panel.GlobalSearchProvider(help)
//
//	groups := halogentest.AssertGlobalSearch(t, halogentest.GlobalSearch(browser, "/admin", "post"))
//	halogentest.AssertGlobalSearchProviderGroup(t, groups, "help-center")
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

// AssertSearched asserts that the provider ran search, as the panel trimmed
// it.
func (f *FakeGlobalSearchProvider[U]) AssertSearched(t testing.TB, search string) {
	t.Helper()
	if searches := f.Searches(); !slices.Contains(searches, search) {
		t.Errorf("the global search provider %s never searched %q, but searched %q", f.id, search, searches)
	}
}

// AssertNothingSearched asserts that the provider ran no search.
func (f *FakeGlobalSearchProvider[U]) AssertNothingSearched(t testing.TB) {
	t.Helper()
	if searches := f.Searches(); len(searches) > 0 {
		t.Errorf("the global search provider %s searched %q", f.id, searches)
	}
}

// AssertGlobalSearchProviderGroup returns the results of the provider whose
// ID is id, failing if the palette has no group of it.
func AssertGlobalSearchProviderGroup(t testing.TB, groups []halogen.GlobalSearchGroup, id string) []halogen.GlobalSearchResult {
	t.Helper()
	for _, group := range groups {
		if group.Provider == id {
			return group.Results
		}
	}
	t.Fatalf("no group of the provider %s in %+v", id, groups)

	return nil
}
