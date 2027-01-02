package conformance

import (
	"bytes"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"io/fs"
	"maps"
	"mime/multipart"
	"net/http"
	"net/http/httptest"
	"net/url"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strings"
	"testing"
	"time"

	"github.com/santhosh-tekuri/jsonschema/v6"
	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/laraveltest"
	"go.laravel.com/mailtest"
	"go.laravel.com/webtest"
	"halogenhq.dev/halogen/internal/authenticator"
	"halogenhq.dev/halogen/internal/contract"
	"halogenhq.dev/halogen/internal/icons"
)

// The name under which a case accepts a difference of Go's on purpose.
const language = "go"

// HTTPCases is every case under a directory of conformance/http, by name: its path under the
// directory without .json, such as "authentication/login".
type HTTPCases struct {
	cases map[string]*HTTPCase
}

// ReadHTTPCases reads every case under directory, conformance/http, and checks each one against the
// format's case.schema.json there. It fails t when the directory can't be read, or a case isn't
// JSON, isn't what the format describes, or accepts a difference without a note.
func ReadHTTPCases(t testing.TB, directory string) *HTTPCases {
	t.Helper()
	format, err := compileCaseFormat(filepath.Join(directory, "case.schema.json"))
	if err != nil {
		t.Fatalf("the cases' format can't be read: %v", err)
	}
	cases := &HTTPCases{cases: map[string]*HTTPCase{}}
	err = filepath.WalkDir(directory, func(path string, entry fs.DirEntry, err error) error {
		if err != nil || entry.IsDir() || filepath.Ext(path) != ".json" || entry.Name() == "case.schema.json" {
			return err
		}
		relative, err := filepath.Rel(directory, path)
		if err != nil {
			return err
		}
		name := filepath.ToSlash(strings.TrimSuffix(relative, ".json"))
		data, err := os.ReadFile(path)
		if err != nil {
			return err
		}
		instance, err := jsonschema.UnmarshalJSON(bytes.NewReader(data))
		if err != nil {
			return fmt.Errorf("the case %s isn't JSON: %w", name, err)
		}
		if err := format.Validate(instance); err != nil {
			return fmt.Errorf("the case %s isn't what case.schema.json describes: %w", name, err)
		}
		var c httpCase
		if err := json.Unmarshal(data, &c); err != nil {
			return fmt.Errorf("the case %s isn't one: %w", name, err)
		}
		for i, step := range c.Steps {
			for _, accepted := range []*accepted{step.Response.Rust, step.Response.Go, step.Response.PHP} {
				if accepted != nil && strings.TrimSpace(accepted.Note) == "" {
					return fmt.Errorf("the case %s, step %d, accepts a difference without a note", name, i+1)
				}
			}
		}
		cases.cases[name] = &HTTPCase{name: name, c: c}

		return nil
	})
	if err != nil {
		t.Fatal(err)
	}

	return cases
}

func compileCaseFormat(path string) (*jsonschema.Schema, error) {
	data, err := os.ReadFile(path)
	if err != nil {
		return nil, err
	}
	doc, err := jsonschema.UnmarshalJSON(bytes.NewReader(data))
	if err != nil {
		return nil, err
	}
	id, _ := contract.Dig(doc, "$id").(string)
	compiler := jsonschema.NewCompiler()
	compiler.UseLoader(jsonschema.SchemeURLLoader{})
	if err := compiler.AddResource(id, doc); err != nil {
		return nil, err
	}

	return compiler.Compile(id)
}

// Names returns the cases' names, in order.
func (c *HTTPCases) Names() []string {
	return slices.Sorted(maps.Keys(c.cases))
}

// Case returns the case name, such as "authentication/login", and fails t when there's none.
func (c *HTTPCases) Case(t testing.TB, name string) *HTTPCase {
	t.Helper()
	found, ok := c.cases[name]
	if !ok {
		t.Fatalf("there's no HTTP case %s: %v", name, c.Names())
	}

	return found
}

// KnownMissing is the cases that a backend doesn't pass yet, by name, each with the roadmap's phase
// that will pass it, as a runner's known-missing.json lists them.
type KnownMissing map[string]string

// ReadKnownMissing reads the file at path, a description and the cases missing, each with its phase:
//
//	{
//	    "description": "The cases that The Forge in Go doesn't pass yet.",
//	    "missing": [{ "case": "authentication/login", "phase": "P70" }]
//	}
//
// It fails t when the file can't be read, holds a key it doesn't describe, or lists a case twice or
// without its phase.
func ReadKnownMissing(t testing.TB, path string) KnownMissing {
	t.Helper()
	content, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	var file struct {
		Description string `json:"description"`
		Missing     []struct {
			Case  string `json:"case"`
			Phase string `json:"phase"`
		} `json:"missing"`
	}
	if err := json.Unmarshal(content, &file, json.RejectUnknownMembers(true)); err != nil {
		t.Fatalf("%s can't be read: %v", path, err)
	}
	missing := KnownMissing{}
	for _, entry := range file.Missing {
		if _, listed := missing[entry.Case]; listed {
			t.Fatalf("%s lists %s twice", path, entry.Case)
		}
		if entry.Phase == "" {
			t.Fatalf("%s lists %s without the phase that will pass it", path, entry.Case)
		}
		missing[entry.Case] = entry.Phase
	}

	return missing
}

// RunEach runs each case of names as a subtest of t, through the client and the [ActAs] that open
// returns for it, a client of the application on its seed in a database of its own with the
// environment that the case names, env, over the client's own, which the host passes as
// [laraveltest.Env]. A case that missing lists is skipped with its phase while it fails, and fails
// its subtest once it passes, so that the list shrinks as the backend catches up; every other case
// runs as [HTTPCase.Run] does. RunEach fails t when missing lists a case that names doesn't hold.
//
//	cases := conformance.ReadHTTPCases(t, "../../../conformance/http")
//	cases.RunEach(t, cases.Names(), nil, func(t *testing.T, env map[string]string) (*laraveltest.Client, conformance.ActAs) {
//		client := newApp(t, laraveltest.Env(env))
//		return client, conformance.ActAsFirst[models.User](t, client.Context(), "role")
//	})
func (c *HTTPCases) RunEach(t *testing.T, names []string, missing KnownMissing, open func(t *testing.T, env map[string]string) (*laraveltest.Client, ActAs)) {
	t.Helper()
	for _, name := range slices.Sorted(maps.Keys(missing)) {
		if !slices.Contains(names, name) {
			t.Errorf("the known-missing cases list %s, which isn't a case that this runner runs", name)
		}
	}
	for _, name := range names {
		t.Run(name, func(t *testing.T) {
			httpCase := c.Case(t, name)
			client, actAs := open(t, httpCase.Env())
			err := httpCase.Check(client, actAs)
			phase, listed := missing[name]
			switch {
			case listed && err == nil:
				t.Errorf("%s passes: take it off the known-missing cases, which list it for %s", name, phase)
			case listed:
				t.Skipf("passes from %s; until then: %v", phase, err)
			case err != nil:
				t.Fatal(err)
			}
		})
	}
}

// HTTPCase is one HTTP conformance case, which [ReadHTTPCases] reads.
type HTTPCase struct {
	name string
	c    httpCase
}

// Description returns what the case shows.
func (c *HTTPCase) Description() string {
	return c.c.Description
}

// Persona returns the persona that the case acts as, such as "editor", or "" for a guest.
func (c *HTTPCase) Persona() string {
	return c.c.Persona
}

// Env returns the environment variables that the application runs the case with, over the
// runner's own, such as the broadcasting connection of a realtime case, or nil.
func (c *HTTPCase) Env() map[string]string {
	return c.c.Env
}

// Run sends each step's request in turn, as the step's persona or the case's, through a browser of
// that persona's own that client opens and actAs logs in, and fails t at the first step whose
// response differs from the one the step expects, naming the case, the step and each difference. A
// step goes to the host of the application's URL, APP_URL, which a page's absolute URLs name, with
// the cookies of its persona's steps before it, and every page's props, flash and errors are checked
// against the contract on the way.
func (c *HTTPCase) Run(t testing.TB, client *laraveltest.Client, actAs ActAs) {
	t.Helper()
	if err := c.Check(client, actAs); err != nil {
		t.Fatal(err)
	}
}

// Check sends the case's steps as [HTTPCase.Run] does, and returns the first step's difference
// instead of failing a test, or nil when every step answers as the case expects.
func (c *HTTPCase) Check(client *laraveltest.Client, actAs ActAs) error {
	root := origin(config.From(client.Context()).App.URL)
	browsers := map[string]*webtest.Client{}
	last, renderer, captured := &contract.Page{}, "", map[string]any{}
	device := passkeyDevice{appURL: config.From(client.Context()).App.URL}
	var answered jsontext.Value
	var emails *mailtest.Fake
	if slices.ContainsFunc(c.c.Steps, func(step step) bool { return step.Response.ResetLink != nil || step.Response.VerificationLink != nil }) {
		emails = mailtest.New(client)
	}
	for i, step := range c.c.Steps {
		at := fmt.Sprintf("the case %s, step %d", c.name, i+1)
		persona := cmpOr(step.Request.Persona, c.c.Persona)
		browser, ok := browsers[persona]
		if !ok {
			browser = client.Client.NewBrowser()
			browsers[persona] = browser
		}
		if persona != "" {
			// Again at each step, since a login reads its user as the steps before it left them.
			browser = actAs(browser, persona)
		}
		credential, err := device.answer(step.Request.Passkey, answered)
		if err != nil {
			return fmt.Errorf("%s: %w", at, err)
		}
		request, err := step.Request.build(root, last, renderer, captured, credential)
		if err != nil {
			return fmt.Errorf("%s: %w", at, err)
		}
		if !step.Request.FollowRedirects {
			browser = browser.WithoutRedirects()
		}
		if step.Request.Travel > 0 {
			client.Travel(time.Duration(step.Request.Travel) * time.Second)
		}
		if step.Request.IP != "" {
			browser = browser.WithIP(step.Request.IP)
		}
		response := browser.Do(request)
		expected, err := step.Response.expected()
		if err != nil {
			return fmt.Errorf("%s: %w", at, err)
		}
		problems, shown := expected.check(&step.Request, response, captured)
		if expected.ResetLink != nil {
			if sent := emails.Queued[auth.ResetPasswordEmail](); len(sent) > 0 {
				capture(expected.ResetLink, sent[len(sent)-1].Mailable.URL, captured)
			} else {
				problems = append(problems, "no password reset email was queued")
			}
		}
		if expected.VerificationLink != nil {
			if sent := emails.Queued[auth.VerificationEmail](); len(sent) > 0 {
				capture(expected.VerificationLink, sent[len(sent)-1].Mailable.URL, captured)
			} else {
				problems = append(problems, "no verification email was queued")
			}
		}
		if len(problems) > 0 {
			return fmt.Errorf("%s (%s):\n  %s", at, c.c.Description, strings.Join(problems, "\n  "))
		}
		if shown != nil {
			last = shown
		}
		if script := rendererScript.FindStringSubmatch(response.Body); script != nil {
			renderer = script[1]
		}
		answered = nil
		if body := jsontext.Value(response.Body); body.IsValid() {
			answered = body
		}
	}

	return nil
}

// The case's one passkey, which the authenticator makes and then signs with, its counter growing with each use.
type passkeyDevice struct {
	appURL  string
	device  *authenticator.Authenticator
	counter uint32
}

// The credential of the ceremony that options, the step before's answer, asks for, into the body's credential.
func (d *passkeyDevice) answer(ceremony string, options jsontext.Value) (string, error) {
	if ceremony == "" {
		return "", nil
	}
	if options == nil {
		return "", fmt.Errorf("answers a passkey's ceremony after a step that answered no JSON")
	}
	if d.device == nil {
		device, err := authenticator.New([]byte("halogen-fake-authenticator"), d.appURL)
		if err != nil {
			return "", err
		}
		d.device = device
	}
	switch ceremony {
	case "create":
		return d.device.Create(options)
	case "get":
		d.counter++
		return d.device.Get(options, d.counter)
	}

	return "", fmt.Errorf("answers the passkey ceremony %q, which is neither create nor get", ceremony)
}

// A path goes to APP_URL's origin, as laravel-rust's test client sends it.
func origin(appURL string) string {
	parsed, err := url.Parse(appURL)
	if err != nil || parsed.Host == "" || parsed.Scheme != "http" && parsed.Scheme != "https" {
		return "http://localhost"
	}

	return parsed.Scheme + "://" + parsed.Host
}

func atRoot(root, path string) string {
	if strings.Contains(path, "://") {
		return path
	}

	return root + path
}

func cmpOr(values ...string) string {
	for _, value := range values {
		if value != "" {
			return value
		}
	}

	return ""
}

type httpCase struct {
	Schema      string            `json:"$schema"`
	Description string            `json:"description"`
	Persona     string            `json:"persona"`
	Env         map[string]string `json:"env"`
	Steps       []step            `json:"steps"`
}

type step struct {
	Request  request  `json:"request"`
	Response expected `json:"response"`
}

type request struct {
	Method string `json:"method"`
	Path   string `json:"path"`
	// Persona is who sends the request instead of the case's persona.
	Persona string            `json:"persona"`
	Query   map[string]any    `json:"query"`
	Headers map[string]string `json:"headers"`
	// From is the page the request is sent from, its Referer, where a redirect back leads.
	From string `json:"from"`
	// IP is the address that the request comes from, instead of the test client's.
	IP string `json:"ip"`
	// Travel is the seconds that pass before the request, by the application's clock.
	Travel int            `json:"travel"`
	JSON   jsontext.Value `json:"json"`
	Form   map[string]any `json:"form"`
	// Body is sent as it is, of the Content-Type that Headers names.
	Body  string          `json:"body"`
	Files map[string]file `json:"files"`
	// Inertia is whether the request is an Inertia visit, as the renderer sends it.
	Inertia bool `json:"inertia"`
	// Version is the asset version that an Inertia visit sends, instead of the last page's.
	Version string `json:"version"`
	// KeepsOnceProps is whether an Inertia visit names the once props of the case's last page, as the renderer does.
	KeepsOnceProps  bool     `json:"keepsOnceProps"`
	Partial         *partial `json:"partial"`
	FollowRedirects bool     `json:"followRedirects"`
	// Passkey is the ceremony, create or get, that the case's authenticator answers into the body's credential.
	Passkey string `json:"passkey"`
}

type partial struct {
	Component string   `json:"component"`
	Only      []string `json:"only"`
	Except    []string `json:"except"`
}

type file struct {
	Name    string `json:"name"`
	Width   int    `json:"width"`
	Height  int    `json:"height"`
	Content string `json:"content"`
}

func text(value any) string {
	if s, ok := value.(string); ok {
		return s
	}

	return contract.Encode(value)
}

// Every language serves the bundle of the renderer that draws a page at the same path.
var rendererScript = regexp.MustCompile(`/vendor/halogen-([^/"]+)/app\.js`)

func (r *request) build(root string, last *contract.Page, renderer string, captured map[string]any, credential string) (*http.Request, error) {
	if renderer == "" && strings.Contains(r.Path, "{renderer}") {
		return nil, fmt.Errorf("a renderer's file before any page: start the case with a full visit")
	}
	target := atRoot(root, strings.ReplaceAll(filled(r.Path, captured), "{renderer}", renderer))
	if len(r.Query) > 0 {
		query := url.Values{}
		for key, value := range r.Query {
			query.Set(key, text(value))
		}
		target += "?" + query.Encode()
	}
	var body bytes.Buffer
	contentType := ""
	switch {
	case r.JSON != nil:
		filled := filledJSON(string(r.JSON), captured)
		if credential != "" {
			var fields map[string]jsontext.Value
			if err := json.Unmarshal([]byte(filled), &fields); err != nil {
				return nil, err
			}
			answer, err := json.Marshal(credential)
			if err != nil {
				return nil, err
			}
			fields["credential"] = answer
			sent, err := json.Marshal(fields)
			if err != nil {
				return nil, err
			}
			filled = string(sent)
		}
		body.WriteString(filled)
		contentType = "application/json"
	case len(r.Files) > 0:
		form := multipart.NewWriter(&body)
		for _, key := range slices.Sorted(maps.Keys(r.Form)) {
			if err := form.WriteField(key, filled(text(r.Form[key]), captured)); err != nil {
				return nil, err
			}
		}
		for _, field := range slices.Sorted(maps.Keys(r.Files)) {
			upload := r.Files[field]
			content := []byte(upload.Content)
			if upload.Width > 0 {
				content = webtest.FakeImage(field, upload.Name, upload.Width, upload.Height).Content
			}
			part, err := form.CreateFormFile(field, upload.Name)
			if err != nil {
				return nil, err
			}
			if _, err := part.Write(content); err != nil {
				return nil, err
			}
		}
		if err := form.Close(); err != nil {
			return nil, err
		}
		contentType = form.FormDataContentType()
	case r.Form != nil:
		values := url.Values{}
		for key, value := range r.Form {
			values.Set(key, filled(text(value), captured))
		}
		body.WriteString(values.Encode())
		contentType = "application/x-www-form-urlencoded"
	default:
		body.WriteString(r.Body)
	}
	request := httptest.NewRequest(r.Method, target, &body)
	// A server reads the request's target as a path, as a browser sends it.
	request.RequestURI = request.URL.RequestURI()
	if contentType != "" {
		request.Header.Set("Content-Type", contentType)
	}
	if r.JSON != nil {
		request.Header.Set("Accept", "application/json")
	}
	if r.From != "" {
		request.Header.Set("Referer", atRoot(root, r.From))
	}
	if r.Inertia || r.Partial != nil {
		request.Header.Set("X-Inertia", "true")
		request.Header.Set("X-Requested-With", "XMLHttpRequest")
		request.Header.Set("Accept", "text/html, application/xhtml+xml")
		// The client sends its version with every request, and a redirect it follows is a visit.
		sent := cmpOr(r.Version, last.Version)
		if sent == "" && (r.Method == http.MethodGet || r.FollowRedirects) {
			return nil, fmt.Errorf("an Inertia visit before any page: start the case with a full visit")
		}
		if sent != "" {
			request.Header.Set("X-Inertia-Version", sent)
		}
		if r.KeepsOnceProps {
			request.Header.Set("X-Inertia-Except-Once-Props", strings.Join(slices.Sorted(maps.Keys(last.OnceProps)), ","))
		}
	}
	if r.Partial != nil {
		request.Header.Set("X-Inertia-Partial-Component", r.Partial.Component)
		if len(r.Partial.Only) > 0 {
			request.Header.Set("X-Inertia-Partial-Data", strings.Join(r.Partial.Only, ","))
		}
		if len(r.Partial.Except) > 0 {
			request.Header.Set("X-Inertia-Partial-Except", strings.Join(r.Partial.Except, ","))
		}
	}
	for name, value := range r.Headers {
		request.Header.Set(name, filled(value, captured))
	}

	return request, nil
}

type expected struct {
	Status    int            `json:"status"`
	Headers   map[string]any `json:"headers,omitzero"`
	Redirect  any            `json:"redirect,omitzero"`
	Component *string        `json:"component,omitzero"`
	Props     jsontext.Value `json:"props,omitzero"`
	Flash     jsontext.Value `json:"flash,omitzero"`
	Errors    jsontext.Value `json:"errors,omitzero"`
	JSON      jsontext.Value `json:"json,omitzero"`
	Meta      map[string]any `json:"meta,omitzero"`
	Body      *string        `json:"body,omitzero"`
	Stream    jsontext.Value `json:"stream,omitzero"`
	// ResetLink keeps the URL of the case's last password reset email.
	ResetLink map[string]any `json:"resetLink,omitzero"`
	// VerificationLink keeps the URL of the case's last verification email.
	VerificationLink map[string]any `json:"verificationLink,omitzero"`
	Rust             *accepted      `json:"rust,omitzero"`
	Go               *accepted      `json:"go,omitzero"`
	PHP              *accepted      `json:"php,omitzero"`
}

type accepted struct {
	Replace map[string]jsontext.Value `json:"replace"`
	Note    string                    `json:"note"`
}

func (e expected) expected() (expected, error) {
	if e.Go == nil {
		return e, nil
	}
	shared := e
	shared.Rust, shared.Go, shared.PHP = nil, nil, nil
	data, err := json.Marshal(shared)
	if err != nil {
		return e, err
	}
	response, err := contract.Decode(data)
	if err != nil {
		return e, err
	}
	for _, at := range slices.Sorted(maps.Keys(e.Go.Replace)) {
		value, err := contract.Decode(e.Go.Replace[at])
		if err != nil {
			return e, err
		}
		if err := replace(response, at, value); err != nil {
			return e, fmt.Errorf("the accepted difference at %s: %w", at, err)
		}
	}
	var replaced expected
	if err := json.Unmarshal([]byte(contract.Encode(response)), &replaced); err != nil {
		return e, fmt.Errorf("an accepted difference changes the response's shape: %w", err)
	}

	return replaced, nil
}

// A renderer draws an icon from the drawing that comes with its name, and from nowhere else.
func checkDrawings(answer any, what string, problems *[]string) {
	if undrawn := icons.Undrawn(answer); len(undrawn) > 0 {
		*problems = append(*problems, fmt.Sprintf("the %s names icons without their drawings: %v", what, undrawn))
	}
}

func readRedirect(location string) map[string]any {
	address, query, _ := strings.Cut(location, "?")
	parameters := map[string]any{}
	if parsed, err := url.ParseQuery(query); err == nil {
		for name := range parsed {
			parameters[name] = parsed.Get(name)
		}
	}

	return map[string]any{"url": address, "query": parameters}
}

var metaTag = regexp.MustCompile(`<meta [^>]*\bname="([^"]+)"[^>]*\bcontent="([^"]*)"`)

func metaOf(html, name string) (string, bool) {
	for _, tag := range metaTag.FindAllStringSubmatch(html, -1) {
		if tag[1] == name {
			return tag[2], true
		}
	}

	return "", false
}

func (e expected) check(r *request, response *webtest.Response, captured map[string]any) ([]string, *contract.Page) {
	var problems []string
	if response.Status != e.Status {
		if location := response.Header.Get("Location"); location != "" {
			return []string{fmt.Sprintf("the status is %d, not %d, a redirect to %s", response.Status, e.Status, location)}, nil
		}
		body := response.Body
		if len(body) > 600 {
			body = body[:600]
		}
		return []string{fmt.Sprintf("the status is %d, not %d: %s", response.Status, e.Status, body)}, nil
	}
	for _, name := range slices.Sorted(maps.Keys(e.Headers)) {
		want := e.Headers[name]
		values, present := response.Header[http.CanonicalHeaderKey(name)]
		switch {
		case want == nil && !present:
		case want == nil:
			problems = append(problems, fmt.Sprintf("the header %s is %s, not absent", name, strings.Join(values, ", ")))
		case !present:
			problems = append(problems, fmt.Sprintf("the header %s is missing", name))
		default:
			match(want, response.Header.Get(name), name, &problems)
			capture(want, response.Header.Get(name), captured)
		}
	}
	switch want := e.Redirect.(type) {
	case string:
		location := response.Header.Get("Location")
		relative := location
		if parsed, err := url.Parse(location); err == nil && parsed.IsAbs() {
			relative = parsed.RequestURI()
		}
		if relative != want && location != want {
			problems = append(problems, fmt.Sprintf("the redirect is to %q, not %q", location, want))
		}
	case map[string]any:
		location := readRedirect(response.Header.Get("Location"))
		match(want, location, "redirect", &problems)
		capture(want, location, captured)
	}
	if e.JSON != nil {
		want, _ := contract.Decode(e.JSON)
		body, err := contract.Decode([]byte(response.Body))
		if err != nil {
			problems = append(problems, fmt.Sprintf("the body isn't JSON: %s", response.Body))
		} else {
			checkDrawings(body, "json", &problems)
			match(want, body, "json", &problems)
			capture(want, body, captured)
		}
	}
	for _, name := range slices.Sorted(maps.Keys(e.Meta)) {
		content, present := metaOf(response.Body, name)
		switch want := e.Meta[name]; {
		case want == nil && !present:
		case want == nil:
			problems = append(problems, fmt.Sprintf("the meta tag %s is %q, not absent", name, content))
		case !present:
			problems = append(problems, fmt.Sprintf("the meta tag %s is missing", name))
		default:
			match(want, content, name, &problems)
		}
	}
	if e.Body != nil && response.Body != *e.Body {
		problems = append(problems, fmt.Sprintf("the body is %q, not %q", response.Body, *e.Body))
	}
	if e.Stream != nil {
		problems = append(problems, e.checkStream(response.Body, captured)...)
	}
	isPage := response.Header.Get("X-Inertia") == "true" || e.Component != nil
	if !isPage || response.Status >= 300 && response.Status < 400 {
		return problems, nil
	}
	p, err := contract.ReadPage(response)
	if err != nil {
		return append(problems, err.Error()), nil
	}
	if e.Component != nil && p.Component != *e.Component {
		problems = append(problems, fmt.Sprintf("the component is %s, not %s", p.Component, *e.Component))
	}
	problems = append(problems, contract.CheckPage(p, r.Partial != nil)...)
	shared, err := contract.HostProps(p)
	if err != nil {
		return append(problems, err.Error()), nil
	}
	for _, name := range shared {
		problems = append(problems, fmt.Sprintf("the page shares the prop %s, which the contract doesn't name", name))
	}
	if shown, err := contract.Decode([]byte(contract.Encode([]any{p.Props, p.Flash}))); err == nil {
		checkDrawings(shown, "page", &problems)
	}
	errors := p.Props["errors"]
	delete(p.Props, "errors")
	if errors == nil {
		errors = jsontext.Value("{}")
	}
	for _, part := range []struct {
		name   string
		want   jsontext.Value
		actual any
	}{
		{"props", e.Props, p.Props},
		{"flash", e.Flash, p.Flash},
		{"errors", e.Errors, errors},
	} {
		if part.want == nil {
			continue
		}
		want, _ := contract.Decode(part.want)
		actual, err := contract.Decode([]byte(contract.Encode(part.actual)))
		if err != nil {
			problems = append(problems, fmt.Sprintf("the page's %s aren't JSON: %v", part.name, err))
			continue
		}
		if actual == nil && part.name == "flash" {
			actual = map[string]any{}
		}
		match(want, actual, part.name, &problems)
		capture(want, actual, captured)
	}

	return problems, p
}
