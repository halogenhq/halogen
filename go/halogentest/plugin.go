package halogentest

import (
	"context"
	"slices"
	"sync"
	"testing"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	factors "halogenhq.dev/halogen/auth"
	"halogenhq.dev/halogen/schema"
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

// FakeMultiFactorAuthenticationProvider is a second factor that sends
// nothing, for a test of a panel whose host or plugin offers a provider of
// its own, such as codes by text message: it accepts one fixed code, 123456
// unless Code sets another, for the users that Enable turned it on for, and
// records each challenge that it got ready and each answer that passed:
//
//	sms := halogentest.NewFakeMultiFactorAuthenticationProvider[models.User]("sms")
//	sms.Enable(&editor)
//	panel.MultiFactorAuthenticationProvider(sms)
//
//	// Log in, then answer the challenge with sms's code.
//	sms.AssertPreparedFor(t, &editor)
//	sms.AssertVerifiedFor(t, &editor)
type FakeMultiFactorAuthenticationProvider[U auth.Authenticatable] struct {
	id, code string
	mu       sync.Mutex
	enabled  []string
	prepared []string
	verified []string
}

// NewFakeMultiFactorAuthenticationProvider returns a provider whose ID is
// id, such as sms, which no user has turned on.
func NewFakeMultiFactorAuthenticationProvider[U auth.Authenticatable](id string) *FakeMultiFactorAuthenticationProvider[U] {
	return &FakeMultiFactorAuthenticationProvider[U]{id: id, code: "123456"}
}

// Code sets the code that the provider accepts, whose digits the challenge
// asks for.
func (f *FakeMultiFactorAuthenticationProvider[U]) Code(code string) *FakeMultiFactorAuthenticationProvider[U] {
	f.code = code

	return f
}

// Enable turns the provider on for user, whom the challenge then asks for
// its code.
func (f *FakeMultiFactorAuthenticationProvider[U]) Enable(user *U) {
	f.mu.Lock()
	defer f.mu.Unlock()
	if id := (*user).AuthIdentifier(); !slices.Contains(f.enabled, id) {
		f.enabled = append(f.enabled, id)
	}
}

// ID returns the provider's ID.
func (f *FakeMultiFactorAuthenticationProvider[U]) ID() string {
	return f.id
}

// Label returns the provider's ID as its label.
func (f *FakeMultiFactorAuthenticationProvider[U]) Label(context.Context) string {
	return f.id
}

// IsEnabled reports whether Enable turned the provider on for user.
func (f *FakeMultiFactorAuthenticationProvider[U]) IsEnabled(user *U) bool {
	f.mu.Lock()
	defer f.mu.Unlock()

	return slices.Contains(f.enabled, (*user).AuthIdentifier())
}

// Input returns a code of the fixed code's length.
func (f *FakeMultiFactorAuthenticationProvider[U]) Input() schema.MultiFactorChallengeInput {
	return schema.MultiFactorChallengeInput{Type: schema.MultiFactorChallengeInputTypeCode, Length: new(len(f.code))}
}

// Prepare records that a challenge of the user got ready.
func (f *FakeMultiFactorAuthenticationProvider[U]) Prepare(_ context.Context, challenge factors.Challenge[U]) error {
	f.mu.Lock()
	defer f.mu.Unlock()
	f.prepared = append(f.prepared, (*challenge.User).AuthIdentifier())

	return nil
}

// Verify reports whether answer is the fixed code, and records that the
// user passed when it is.
func (f *FakeMultiFactorAuthenticationProvider[U]) Verify(_ context.Context, challenge factors.Challenge[U], answer string) (bool, error) {
	if answer != f.code {
		return false, nil
	}
	f.mu.Lock()
	defer f.mu.Unlock()
	f.verified = append(f.verified, (*challenge.User).AuthIdentifier())

	return true, nil
}

// Disable turns the provider off for user.
func (f *FakeMultiFactorAuthenticationProvider[U]) Disable(_ context.Context, user *U) error {
	f.mu.Lock()
	defer f.mu.Unlock()
	id := (*user).AuthIdentifier()
	f.enabled = slices.DeleteFunc(f.enabled, func(enabled string) bool { return enabled == id })

	return nil
}

// AssertPreparedFor asserts that a challenge of user's got ready on the
// provider, as a real one would send its code.
func (f *FakeMultiFactorAuthenticationProvider[U]) AssertPreparedFor(t testing.TB, user *U) {
	t.Helper()
	f.mu.Lock()
	defer f.mu.Unlock()
	if id := (*user).AuthIdentifier(); !slices.Contains(f.prepared, id) {
		t.Errorf("the provider %s got no challenge of the user %s ready", f.id, id)
	}
}

// AssertVerifiedFor asserts that user passed a challenge with the
// provider's code.
func (f *FakeMultiFactorAuthenticationProvider[U]) AssertVerifiedFor(t testing.TB, user *U) {
	t.Helper()
	f.mu.Lock()
	defer f.mu.Unlock()
	if id := (*user).AuthIdentifier(); !slices.Contains(f.verified, id) {
		t.Errorf("the user %s passed no challenge of the provider %s", id, f.id)
	}
}

// AssertNothingPrepared asserts that the provider got no challenge ready.
func (f *FakeMultiFactorAuthenticationProvider[U]) AssertNothingPrepared(t testing.TB) {
	t.Helper()
	f.mu.Lock()
	defer f.mu.Unlock()
	if len(f.prepared) > 0 {
		t.Errorf("the provider %s got challenges ready for %q", f.id, f.prepared)
	}
}
