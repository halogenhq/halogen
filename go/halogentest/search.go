package halogentest

import (
	"encoding/json/jsontext"
	"net/url"
	"testing"

	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
)

// GlobalSearch asks the palette under base, such as /admin/forge.
func GlobalSearch(browser *webtest.Client, base, search string) *webtest.Response {
	return browser.Get(base + "/global-search?search=" + url.QueryEscape(search))
}

// AssertGlobalSearch validates every group against the wire contract.
func AssertGlobalSearch(t testing.TB, response *webtest.Response) []halogen.GlobalSearchGroup {
	t.Helper()
	for _, group := range response.AssertOK().JSON[[]jsontext.Value]() {
		if err := Validate("pages.schema.json#/$defs/GlobalSearchResultGroup", group); err != nil {
			t.Fatal(err)
		}
	}
	return response.JSON[[]halogen.GlobalSearchGroup]()
}

// AssertGlobalSearchGroup returns the results of slug, failing if absent.
func AssertGlobalSearchGroup(t testing.TB, groups []halogen.GlobalSearchGroup, slug string) []halogen.GlobalSearchResult {
	t.Helper()
	for _, group := range groups {
		if group.Resource == slug {
			return group.Results
		}
	}
	t.Fatalf("no %s group in %+v", slug, groups)
	return nil
}

// AssertGlobalSearchGroupMissing checks that the palette left out slug.
func AssertGlobalSearchGroupMissing(t testing.TB, groups []halogen.GlobalSearchGroup, slug string) {
	t.Helper()
	for _, group := range groups {
		if group.Resource == slug {
			t.Fatalf("unexpected %s group: %+v", slug, group)
		}
	}
}

// AssertGlobalSearchResultURL returns the result that links to location.
func AssertGlobalSearchResultURL(t testing.TB, groups []halogen.GlobalSearchGroup, slug, location string) halogen.GlobalSearchResult {
	t.Helper()
	for _, result := range AssertGlobalSearchGroup(t, groups, slug) {
		if result.URL == location {
			return result
		}
	}
	t.Fatalf("no %s result at %s in %+v", slug, location, groups)
	return halogen.GlobalSearchResult{}
}

// AssertGlobalSearchResultMissing checks that no result links to location.
func AssertGlobalSearchResultMissing(t testing.TB, groups []halogen.GlobalSearchGroup, location string) {
	t.Helper()
	for _, group := range groups {
		for _, result := range group.Results {
			if result.URL == location {
				t.Fatalf("unexpected result at %s: %+v", location, result)
			}
		}
	}
}
