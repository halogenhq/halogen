// Package halogentest runs Halogen's conformance suites against a Go backend, each checking what it
// reads against the contract that go/schema embeds, as the Rust test kit's contract checks do.
//
// # The HTTP cases
//
// The cases of conformance/http are requests that a panel answers the same in every language,
// each a JSON file in the format of case.schema.json. [ReadHTTPCases] reads them, and
// [HTTPCases.RunEach] runs each as a subtest, sending its steps to an application through the
// [laraveltest.Client] that the host opens for it with the case's environment, to the host of its
// URL, APP_URL, as laravel-rust's test client sends them.
//
//	cases := halogentest.ReadHTTPCases(t, "../../../conformance/http")
//	smoke := slices.DeleteFunc(cases.Names(), func(name string) bool { return !strings.HasPrefix(name, "smoke/") })
//	cases.RunEach(t, smoke, nil, func(t *testing.T, env map[string]string) (*laraveltest.Client, halogentest.ActAs) {
//		client := newApp(t, laraveltest.Env(env)) // on the app's seed, in a database of its own
//		return client, halogentest.ActAsFirst[models.User](t, client.Context(), "role")
//	})
//
// Each persona has a browser of its own, which [HTTPCase.Run] opens with [webtest.Client.NewBrowser]
// and hands to the host's [ActAs], which logs in the seeded staff member who first took the
// persona's role. A step sends its persona's cookies, so a login or a flash carries over. Expected
// values match exactly, but "$any", which matches any value, and an object's "$etc": true, which
// allows keys that it doesn't name. A step's response may accept a difference of Go's on purpose,
// its "go" field, which replaces values by JSON pointer and says why.
//
// # Builder parity
//
// Each file of the schema corpus that Go builds has a declaration, which builds the builder's part
// of each of its cases with Go's builders: the form, infolist, resource, dashboard and widget data
// that the case holds, as [Parts]. Go's declarations live in go/halogentest/parity as a
// [Declarations] map, by the file's path under conformance/corpus:
//
//	var declarations = halogentest.Declarations{
//		"v1/text-input.json": func(t testing.TB) []halogentest.Parts { ... },
//	}
//
//	func TestEveryFileOfTheCorpusIsBuiltOrKnownMissing(t *testing.T) {
//		halogentest.ReadParity(t, "../../../conformance").AssertCoverage(t, declarations)
//	}
//
//	func TestTheBuildersBuildEveryCaseOfTheCorpus(t *testing.T) {
//		halogentest.ReadParity(t, "../../../conformance").AssertBuilds(t, declarations)
//	}
//
// [Parity.AssertCoverage] fails on a file that Go neither builds nor lists in
// conformance/parity/known-missing.json with the phase that will build it. [Parity.AssertBuilds]
// compares the builder's part of each case that a declaration builds with its frozen file, with
// Go's accepted differences of conformance/parity/accepted.json in place, and validates each part
// against the contract, as [CorpusParts] lists them. Both lists name a file as every language's
// runner does, without its version directory and .json, such as "text-input".
//
// # Lists
//
// [AssertCanSeeTableRecords], [AssertCanNotSeeTableRecords], [AssertCountTableRecords],
// [AssertTableColumnExists] and [AssertTableFilterExists] read a resource's list page, a full
// visit or an Inertia one, check its props against the contract, and assert the records that its
// table shows by route key, how many it matches, and its columns and filters by name:
//
//	list := editor.Get("/admin/forge/posts?filter[stage]=draft").AssertOK()
//	halogentest.AssertCanSeeTableRecords(t, list, 58, 2)
//	halogentest.AssertTableFilterExists(t, list, "stage")
//
// # Pages
//
// [AssertRecordAllowed] and [AssertRecordForbidden] read the abilities that a list grants each
// record, [AssertBulkActionVisible] and [AssertBulkActionHidden] its toolbar's actions, and
// [AssertHeaderActionVisible], [AssertHeaderActionHidden] and [AssertActionHasLabel] the header's
// actions of a list, an edit page or a View page. [AssertPageActionVisible],
// [AssertPageActionHidden], [AssertPageActionEnabled] and [AssertPageActionDisabled] read the
// header's actions of a schema page, a custom page or a dashboard. [AssertNotified],
// [AssertNotNotified] and [AssertActionHalted] read the toasts that the page that followed a write
// or an action's run shows:
//
//	page := editor.Get("/admin/forge/posts/5/edit").AssertOK()
//	halogentest.AssertHeaderActionVisible(t, page, "publish")
//	halogentest.AssertNotified(t, editor.Get("/admin/forge/posts"), schema.StatusSuccess, "Saved.")
//
// # Relation managers
//
// [NewRelationManager] names a relation manager by its record's page and its relation, and sends
// the requests that its tab, its modals and its actions send: [RelationManager.Page] and
// [RelationManager.Reload] read its table, [RelationManager.Store], [RelationManager.Update] and
// [RelationManager.Link] write, and [RelationManager.Linkable] lists what a link action offers.
// [ReadRelationManager] reads its table from the page and asserts its records, their abilities
// and its actions:
//
//	posts := halogentest.NewRelationManager("/admin/forge/staff/3", "posts")
//	posts.Store(author, map[string]any{"title": "Rust in 2027"}).AssertFound()
//	halogentest.ReadRelationManager(t, posts.Page(author), "posts").
//		AssertCanSeeRecords(61).
//		AssertRecordActionVisible(61, "publish")
//
// # Events
//
// A panel dispatches a write event for each record that it creates, saves or deletes, and a
// security event for each login, failed login, lockout and logout. [AssertWriteEvent] and
// [AssertSecurityEvent] assert them on Laravel's event fake, [eventtest.New], with a function
// that the event must match.
//
// # The contract
//
// [Validate] checks JSON against a definition of the contract, such as
// "pages.schema.json#/$defs/ResourcesIndexProps", with santhosh-tekuri/jsonschema, offline: the
// contract's files are registered under [schema.ContractBase], and no reference is fetched.
// [ValidatePage] and [ValidatePartialPage] check an Inertia page's props by its component.
package halogentest
