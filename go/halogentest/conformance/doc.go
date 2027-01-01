// Package conformance runs Halogen's own suites against the Go implementation: the HTTP cases, the
// development server's, builder parity and how a renderer's bundle is served, each checking what it
// reads against the contract that package schema embeds. An application tests its panel with package halogentest.
//
// # The HTTP cases
//
// The cases of conformance/http are requests that a panel answers the same in every language,
// each a JSON file in the format of case.schema.json. [ReadHTTPCases] reads them, and
// [HTTPCases.RunEach] runs each as a subtest, sending its steps to an application through the
// [laraveltest.Client] that the test opens for it with the case's environment, to the host of its
// URL, APP_URL, as laravel-rust's test client sends them.
//
// Each persona has a browser of its own, which [HTTPCase.Run] opens with [webtest.Client.NewBrowser]
// and hands to the test's [ActAs], which logs in the seeded staff member who first took the
// persona's role. A step sends its persona's cookies, so a login or a flash carries over. Expected
// values match exactly, but "$any", which matches any value, an object's "$etc": true, which allows
// keys that it doesn't name, {"$contains": [..]}, which matches a list that holds an item for each
// of its own, and {"$capture": "token"}, which matches any text of a header, or any text or number
// of a JSON body, and gives it to the path, the headers and the JSON body of the steps after it, as
// {token}. In a JSON body "{token}" alone is the value itself, a number too. A step's response may
// accept a difference of Go's on purpose, its "go" field, which replaces values by JSON pointer and
// says why.
//
// # The development server
//
// [AssertDevMCPCases] runs the cases of conformance/dev-mcp, calls of the tools of halogen:mcp
// which every language answers the same.
//
// # The renderers' bundles
//
// [AssertBundleServed] checks the caching, the compression and the preloads of a renderer that Halogen
// ships. halogentest.AssertRendererConforms checks what any renderer's bundle holds.
//
// # Builder parity
//
// Each file of the schema corpus that Go builds has a declaration, which builds the builder's part
// of each of its cases with Go's builders: the form, infolist, resource, dashboard and widget data
// that the case holds, as [Parts]. Go's [Declarations] and the tests that run them live in
// go/halogentest/parity.
//
// [Parity.AssertCoverage] fails on a file that Go neither builds nor lists in
// conformance/parity/known-missing.json with the phase that will build it. [Parity.AssertBuilds]
// compares the builder's part of each case that a declaration builds with its frozen file, with
// Go's accepted differences of conformance/parity/accepted.json in place, and validates each part
// against the contract, as [CorpusParts] lists them. Both lists name a file as every language's
// runner does, without its version directory and .json, such as "text-input".
package conformance
