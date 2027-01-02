# HTTP cases

The cases that every Forge and Shop answers the same.

A case is `conformance/http/<area>/<name>.json`, in the format of `conformance/http/case.schema.json`. Write the expected values from the contract first, then run each implementation.

- **The case** has a `description`, a `persona` (a value of The Forge's `Role`, or nobody for a guest), an `env` that the application starts with, and ordered `steps`.
- **A request** has a `method` and a `path`, in which `{renderer}` stands for the ID of the renderer that drew the case's last page, and what it needs of `query`, `headers`, `from`, `ip`, the address that it comes from, `json`, `form` or a raw `body`, `files`, `inertia`, `version`, `keepsOnceProps`, `partial`, `followRedirects`, `passkey` and a `persona` of its own. `keepsOnceProps` names the once props of the case's last page, as the renderer does, and the server leaves out those that are still the same. `passkey`, `create` or `get`, has the case's one fake device answer the WebAuthn options of the step before, and puts its credential in the JSON body's `credential`.
- **A response** has a `status` and what matters of `headers`, `meta`, the HTML page's `<meta>` tags by name, `redirect`, `component`, `props`, `flash`, `errors` and `json`, or of `stream`, the chunks of an answer of the assistant, in order. `"$any"` matches any value, `"$absent"` a key that isn't there, `"$etc": true` allows more keys, and `{"$contains": [..]}` a list that holds an item for each of its own. `{"$capture": "token"}` keeps a header's text, or a text or a number in `json`, `props`, `flash` or a redirect's `query`, which later steps send as `{token}` in their path, headers, form and JSON body, where `"{token}"` alone is the value itself. `resetLink` and `verificationLink` keep the URL of the case's last password reset email and verification email in the same way. A `redirect` is a URL, or its `url` with the parameters of its `query` apart, as an OAuth client reads them. A `null` header or tag is absent, and everything else matches exactly.
- **A write of a record** names in `if-match` the version that it was made from: the tag that an earlier step captured from `record.$version`, `recordVersions` or an action's `version`, where the case is about the version, and `*` everywhere else. Never write a tag out, since each language makes its own.
- **A difference on purpose** is the response's `rust`, `go` or `php`, with `replace` and a `note`.

The runners keep each persona's cookies, send the asset version of the last page, and validate every page against the contract. An Inertia `GET` therefore comes after a full visit. A request that only reads the session asserts `"headers": { "set-cookie": null }`, one that saves it `"$any"` there, and a page that leaves a toast for another `"flash": {}`.

| Runner | How |
|---|---|
| Rust | `HttpCases::read(dir)`, narrowed by `only(area)` or `except(area)`, with `acting_as_first(User::role)`, then `run(app)`. The target sets `harness = false`, and each case is a test named by its path with a database of its own. `known_missing(path)` takes a list as Go's |
| Go | `conformance.ReadHTTPCases(t, dir)` of `halogentest/conformance`, whose `RunEach(t, names, missing, open)` opens an application for each case with the case's `env`, and acts with `conformance.ActAsFirst` |
| PHP | `HttpCases::read($dir)` of `Halogen\Testing`, narrowed by `only($area)`, `except($area)` and `knownMissing($path)`, as a Pest dataset of `names()`. `run($name, app(), $persona)` finds the user of a role with `$persona`. An application starts with the case's `env($name)`, as `tests/TestCase.php` of The Forge has it |

- The Forge runs every area but `home/`, `releases/`, `smoke/` and `samples/`, which each Shop runs: `home/` opens panels of the test's own, which have no dashboard or refuse their user's login, `releases/` one whose model has a column named `version`, `smoke/` walks each resource, and `samples/` runs the docs' samples that need a database. Rust Shop runs them in `tests/home.rs`, `tests/smoke.rs` and `tests/samples.rs`, and Go Shop in `tests/home`, `tests/smoke` and `tests/samplecases`, since its `tests/samples` holds the docs' test samples.
- `walks/` takes one resource at a time through its list, its pages and its writes, and through the refusals of the roles that its policy keeps out. `resources/posts-as-<role>.json` pins what each role sees of a post.
- A runner's `known-missing.json` lists `{case, phase}` under `missing`: a case that the backend doesn't pass yet. A listed case that passes fails the run, and so does a listed name that isn't a case.
- A resource that you add to The Forge brings its walk.
