package halogentest

import (
	"context"
	"encoding/json/v2"
	"io/fs"
	"slices"
	"strings"
	"sync"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/webtest"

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

// AssertPluginConforms checks the plugin whose ID is id as panel adds it,
// with the value the host configures: the panel boots with it, as
// AssertPanelBoots checks, its resources' and render hooks' schemas read as
// the contract describes them, and the props that each component of its
// asset modules receives set once are what its <name>.schema.json in
// schemas describes, such as os.DirFS("resources/js/halogen") or the
// plugin's embedded copy:
//
//	panel := halogen.NewPanel("admin", allow).Renderer(halogentest.NewFixtureRenderer()).
//		Plugins(redirects.New().NavigationGroup("Website"))
//	halogentest.AssertPluginConforms(t, panel, "redirects", os.DirFS("resources/js/halogen"))
func AssertPluginConforms[U auth.Authenticatable](t testing.TB, panel *halogen.Panel[U], id string, schemas fs.FS) {
	t.Helper()
	AssertPanelBoots(t, panel)
	at := slices.IndexFunc(panel.InstalledPlugins(), func(plugin halogen.InstalledPlugin) bool { return plugin.ID == id })
	if at < 0 {
		t.Fatalf("the panel has no %s plugin, but %q: add it with Plugins", id, panel.PluginIDs())
	}
	plugin := panel.InstalledPlugins()[at]
	if plugin.Schema != schema.VersionNumber {
		t.Errorf("the %s plugin was built for schema version %d, but this Halogen's is %d", id, plugin.Schema, schema.VersionNumber)
	}
	for i, declared := range plugin.ResourceSchemas {
		if err := Validate("schema.schema.json#/$defs/Resource", declared); err != nil {
			t.Errorf("the %s plugin's %s resource's schema isn't what the contract describes: %v", id, plugin.Resources[i].Labels().Slug, err)
		}
	}
	for _, hook := range plugin.RenderHooks {
		encoded, err := json.Marshal(hook)
		if err != nil {
			t.Fatal(err)
		}
		if err := Validate("shared.schema.json#/$defs/RenderHookComponent", encoded); err != nil {
			t.Errorf("the %s plugin's %s render hook isn't what the contract describes: %v", id, hook.Hook, err)
		}
	}
	var problems []string
	for _, props := range plugin.Props {
		if !slices.ContainsFunc(plugin.Modules, func(module halogen.InstalledModule) bool { return slices.Contains(module.Components, props.Component) }) {
			continue
		}
		name := halogen.Kebab(props.Component) + ".schema.json"
		described, err := fs.ReadFile(schemas, name)
		if err != nil {
			t.Errorf("the %s plugin's component %s has no %s among its schemas: %v", id, props.Component, name, err)
			continue
		}
		var decoded any
		if err := json.Unmarshal(props.Props, &decoded); err != nil {
			t.Fatal(err)
		}
		problems = append(problems, violations(compileProps(t, props.Component, described), decoded, props.Component+" of the "+props.Owner)...)
	}
	if len(problems) > 0 {
		t.Errorf("the %s plugin's components' props aren't what their schemas describe:\n%s", id, strings.Join(problems, "\n"))
	}
}

// AssertRenderHookProps reloads the page that response holds for its
// renderHookProps, as the page asks for them once a hook whose props each
// visit computes shows, checks the props of the hook that renders component
// against schema, its <name>.schema.json, and returns them. It fails when
// the page renders no such hook, or one whose props are set once, which
// AssertCustomProps checks.
func AssertRenderHookProps(t testing.TB, response *webtest.Response, component string, schema []byte) any {
	t.Helper()
	var key string
	for _, hook := range response.Prop[[]map[string]any]("panel.renderHooks") {
		if hook["component"] != component {
			continue
		}
		computed, ok := hook["propsKey"].(string)
		if !ok {
			t.Fatalf("the page's %s render hook has its props set once: check them with AssertCustomProps", component)
		}
		key = computed
	}
	if key == "" {
		t.Fatalf("the page renders no %s render hook", component)
	}
	loaded := response.ReloadOnly("renderHookProps")
	props, ok := loaded.Prop[map[string]any]("renderHookProps")[key]
	if !ok {
		t.Fatalf("the page's renderHookProps hold nothing of %s, under %s", component, key)
	}
	if problems := violations(compileProps(t, component, schema), props, component); len(problems) > 0 {
		t.Fatalf("the computed props of %s aren't what its schema describes:\n%s", component, strings.Join(problems, "\n"))
	}

	return props
}
