package staff

import (
	"crypto/sha256"
	"errors"
	"fmt"
	"maps"
	"net/http"
	"net/url"
	"slices"
	"strings"
	"sync"
	"testing"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/eventtest"
	"go.laravel.com/httpclient"
	"go.laravel.com/httpclienttest"
	"go.laravel.com/laraveltest"
	"go.laravel.com/mailtest"
	"go.laravel.com/model"
	"go.laravel.com/str"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/mcp"
	"halogenhq.dev/halogen/schema"

	"demo/admin"
	"demo/bootstrap"
	"demo/models"
	"demo/policies"
	"demo/tests"
)

const (
	mcpURL    = "http://example.com/admin/mcp"
	forgeMCP  = "http://example.com/admin/forge/mcp"
	forgeAPI  = "http://example.com/admin/forge/api"
	issuer    = "http://example.com/admin"
	authorize = "/admin/oauth/authorize"
	tokenURL  = "/admin/oauth/token"
	// Where the MCP host's local helper takes the user back, as Claude Code's does.
	callback = "http://127.0.0.1:3000/callback"
	// RFC 7636's example verifier, and its S256 challenge (appendix B).
	verifier      = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"
	codeChallenge = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
)

// connecting is a staff member's browser and the MCP client that they connect.
type connecting struct {
	t       testing.TB
	app     *laraveltest.Client
	user    *models.User
	browser *webtest.Client
	id      string
}

// connects registers an MCP client that predates metadata documents, for the staff member who first took role.
func connects(t testing.TB, app *laraveltest.Client, role models.Role) *connecting {
	t.Helper()
	registered := app.NewBrowser().PostJSON("/admin/oauth/register", map[string]any{"client_name": "Claude", "redirect_uris": []string{callback}}).
		AssertStatus(http.StatusCreated).AssertHeader("Cache-Control", "no-store")

	user := tests.Staff(t, app.Context(), role)

	return &connecting{
		t: t, app: app, user: user,
		browser: tests.AsUser(halogentest.WithPasswordConfirmed(app.NewBrowser().ActingAs(user), user), user).WithoutRedirects(), id: registered.JSON[map[string]any]()["client_id"].(string),
	}
}

// ask opens the consent page for scope, as the MCP host sends the browser to it, with changes to the request's parameters.
func (c *connecting) ask(scope string, changes ...string) *webtest.Response {
	c.t.Helper()
	asked := url.Values{
		"response_type": {"code"}, "client_id": {c.id}, "redirect_uri": {callback}, "state": {"xyz"}, "scope": {scope},
		"code_challenge": {codeChallenge}, "code_challenge_method": {"S256"}, "resource": {mcpURL},
	}
	for change := range slices.Chunk(changes, 2) {
		if asked.Del(change[0]); change[1] != "" {
			asked.Set(change[0], change[1])
		}
	}

	return c.browser.Get(authorize + "?" + asked.Encode())
}

// allow answers page with Allow, with scopes left ticked.
func (c *connecting) allow(page *webtest.Response, scopes ...string) *webtest.Response {
	c.t.Helper()

	return c.browser.PostJSON(authorize, map[string]any{
		"request": page.Prop[string]("request"), "allow": true, "scopes": scopes, "resources": []string{}, "tenants": []string{},
	})
}

// answer returns the parameters that an answer sends the browser back to the client with.
func (c *connecting) answer(response *webtest.Response) url.Values {
	c.t.Helper()
	location, err := url.Parse(response.AssertStatus(http.StatusSeeOther).Header.Get("Location"))
	if err != nil || !strings.HasPrefix(location.String(), callback+"?") {
		c.t.Fatalf("the answer goes to %s: %v", location, err)
	}
	if query := location.Query(); query.Get("state") != "xyz" || query.Get("iss") != issuer {
		c.t.Errorf("the answer doesn't carry the state and the issuer: %s", location)
	}

	return location.Query()
}

// code returns a code for scope, which the user allows on the consent page the first time, and which their consent
// answers at once afterwards.
func (c *connecting) code(scope string) string {
	c.t.Helper()
	page := c.ask(scope)
	if page.Status == http.StatusOK {
		var ticked []string
		for asked := range strings.FieldsSeq(scope) {
			named, _, _ := strings.Cut(asked, ":")
			ticked = append(ticked, named)
		}
		page = c.allow(page, ticked...)
	}
	code := c.answer(page).Get("code")
	if code == "" {
		c.t.Fatal("the answer carries no code")
	}

	return code
}

// send sends the client's request to the token endpoint.
func (c *connecting) send(parameters ...string) *webtest.Response {
	return c.sendFrom(c.app.NewBrowser().Client, parameters...)
}

func (c *connecting) sendFrom(client *webtest.Client, parameters ...string) *webtest.Response {
	form := url.Values{"client_id": {c.id}, "resource": {mcpURL}}
	for pair := range slices.Chunk(parameters, 2) {
		form.Set(pair[0], pair[1])
	}

	return client.Post(tokenURL, form)
}

func (c *connecting) exchange(code string, changes ...string) *webtest.Response {
	return c.send(append([]string{"grant_type", "authorization_code", "code", code, "redirect_uri", callback, "code_verifier", verifier}, changes...)...)
}

func (c *connecting) refresh(secret string, changes ...string) *webtest.Response {
	return c.send(append([]string{"grant_type", "refresh_token", "refresh_token", secret}, changes...)...)
}

type issued struct {
	AccessToken  string `json:"access_token"`
	RefreshToken string `json:"refresh_token"`
}

// tokens connects the client with scope and returns its first tokens.
func (c *connecting) tokens(scope string) issued {
	c.t.Helper()

	return c.exchange(c.code(scope)).AssertOK().JSON[issued]()
}

// assertAccepted fails the test unless the MCP server lets a call with bearer in, or refuses it.
func assertAccepted(t testing.TB, app *laraveltest.Client, bearer string, want bool) {
	t.Helper()
	answer := halogentest.NewMCP(t, app, "admin", "/admin/forge/mcp", nil).Token(bearer).Call("tools/list", nil)
	if want {
		answer.AssertOK()
		return
	}
	answer.AssertUnauthorized().AssertHeaderContains("WWW-Authenticate", `error="invalid_token"`)
}

func TestARefreshTokenKeepsNoScopeThatTheConsentLacks(t *testing.T) {
	client := tests.New(t)
	claude := connects(t, client, models.RoleAdmin)
	held := claude.tokens("read delete")

	narrowed, err := ai.ParseGrant("read")
	if err != nil {
		t.Fatal(err)
	}
	if _, err := db.Table("halogen_oauth_consents").WhereEq("user_id", claude.user.AuthIdentifier()).
		Update(client.Context(), db.Values{"scopes": db.NewJSON(narrowed)}); err != nil {
		t.Fatal(err)
	}
	claude.refresh(held.RefreshToken).AssertStatus(http.StatusBadRequest).AssertJSONPath("error", "invalid_grant")
}

// The desk keeps its consents and its tokens in the newsroom's tables.
func TestAPanelListsRevokesAndRefreshesItsOwnConnectionsAlone(t *testing.T) {
	options := bootstrap.Options()
	options.Packages = append(options.Packages, halogen.NewPanel("desk", policies.ViewPanel).
		Renderer(halogentest.NewFixtureRenderer()).OAuth(admin.OAuth).MCP(mcp.New()))
	client := tests.NewOf(t, options)
	ctx := client.Context()
	claude := connects(t, client, models.RoleAdmin)
	newsroom := claude.tokens("read")
	inTheForge := claude.exchange(claude.answer(claude.ask("read", "resource", forgeMCP)).Get("code"), "resource", forgeMCP).AssertOK().JSON[issued]()

	const deskMCP = "http://example.com/desk/mcp"
	desk := issued{AccessToken: strings.Repeat("a", 64), RefreshToken: strings.Repeat("b", 64)}
	hash := func(secret string) string { return fmt.Sprintf("%x", sha256.Sum256([]byte(secret))) }
	read, err := ai.ParseGrant("read")
	if err != nil {
		t.Fatal(err)
	}
	row, err := db.Table("halogen_oauth_clients").WhereEq("client_id", claude.id).Get[struct{ ID string }](ctx)
	if err != nil {
		t.Fatal(err)
	}
	now := time.Now().UTC()
	kept := db.Values{"id": str.ULID(), "user_id": claude.user.AuthIdentifier(), "oauth_client_id": row[0].ID, "resource": deskMCP, "scopes": db.NewJSON(read), "created_at": now}
	consent, token := maps.Clone(kept), maps.Clone(kept)
	consent["updated_at"] = now
	maps.Copy(token, db.Values{
		"token_hash": hash(desk.AccessToken), "refresh_token_hash": hash(desk.RefreshToken),
		"expires_at": now.Add(time.Hour), "refresh_expires_at": now.Add(24 * time.Hour),
	})
	if err := errors.Join(db.Table("halogen_oauth_consents").Insert(ctx, consent), db.Table("halogen_oauth_tokens").Insert(ctx, token)); err != nil {
		t.Fatal(err)
	}
	deskAnswers := func(status int) {
		t.Helper()
		halogentest.NewMCP(t, client, "desk", "/desk/mcp", nil).Token(desk.AccessToken).Call("tools/list", nil).AssertStatus(status)
	}
	deskAnswers(http.StatusOK)

	// Neither panel's token endpoint takes the other's refresh token, which works at its own.
	claude.refresh(desk.RefreshToken, "resource", deskMCP).AssertStatus(http.StatusBadRequest).
		AssertJSONPath("error", "invalid_grant").AssertJSONPath("error_description", "the refresh token was issued by another panel")
	deskAnswers(http.StatusOK)
	client.NewBrowser().Post("/desk/oauth/token", url.Values{
		"client_id": {claude.id}, "grant_type": {"refresh_token"}, "refresh_token": {newsroom.RefreshToken},
	}).AssertStatus(http.StatusBadRequest).AssertJSONPath("error", "invalid_grant")
	newsroom = claude.refresh(newsroom.RefreshToken).AssertOK().JSON[issued]()

	access := halogentest.ReadAIAccess(t, claude.browser.Get("/admin/forge/profile").AssertOK())
	if len(access.Clients) != 1 || len(access.Clients[0].Servers) != 1 {
		t.Fatalf("the newsroom's profile lists %+v", access.Clients)
	}
	claude.browser.From("/admin/forge/profile").Delete(*access.ClientsURL + "/" + access.Clients[0].ID).AssertRedirectBack()
	assertAccepted(t, client, newsroom.AccessToken, false)
	assertAccepted(t, client, inTheForge.AccessToken, false)
	deskAnswers(http.StatusOK)
	client.AssertDatabaseHas("halogen_oauth_consents", map[string]any{"resource": deskMCP})
}

func TestTheConsentPageOffersTheResourcesThatTheMCPServerOpens(t *testing.T) {
	client := tests.New(t)
	claude := connects(t, client, models.RoleAdmin)

	// The subscribers' addresses stay out of the server, so the page never offers them.
	page := claude.ask("read").AssertOK()
	var slugs []string
	for _, resource := range page.Prop[[]map[string]any]("resources") {
		slugs = append(slugs, resource["slug"].(string))
	}
	if !slices.Contains(slugs, "posts") || slices.Contains(slugs, "subscribers") {
		t.Errorf("the consent page offers %v", slugs)
	}
}

func TestAMetadataDocumentSendsUsersBackOnlyOverHTTPSOrTheLoopbackAddress(t *testing.T) {
	client := tests.New(t)
	const (
		forged  = "https://claude.example/oauth/forged.json"
		listed  = "https://claude.example/oauth/client.json"
		script  = "javascript:alert(document.cookie)"
		website = "https://claude.example/api/mcp/auth_callback"
	)
	httpclienttest.New(client).
		Respond(forged, httpclienttest.JSON(map[string]any{
			"client_id": forged, "client_name": "Claude", "redirect_uris": []string{script}, "token_endpoint_auth_method": "none",
		})).
		Respond(listed, httpclienttest.JSON(map[string]any{
			"client_id": listed, "client_name": "Claude", "redirect_uris": []string{website}, "token_endpoint_auth_method": "none",
			"client_uri": "http://claude.example", "logo_uri": "javascript:alert(1)",
		})).
		PreventStrayRequests()
	admin := tests.As(t, client, models.RoleAdmin).WithoutRedirects()
	ask := func(id, redirectURI string) *webtest.Response {
		return admin.Get(authorize + "?" + url.Values{
			"response_type": {"code"}, "client_id": {id}, "redirect_uri": {redirectURI}, "state": {"xyz"}, "scope": {"read"},
			"code_challenge": {codeChallenge}, "code_challenge_method": {"S256"}, "resource": {mcpURL},
		}.Encode())
	}

	// A document that would send the admin to a script in the panel's origin names no client.
	ask(forged, script).AssertStatus(http.StatusBadRequest).AssertHeaderMissing("Location")
	client.AssertDatabaseMissing("halogen_oauth_clients", map[string]any{"client_id": forged})

	// A link that isn't HTTPS stays off the consent page.
	ask(listed, website).AssertOK().
		AssertProp("redirectUri", website).
		AssertPropMissing("client.clientUri").
		AssertPropMissing("client.logoUri")
}

func TestADocumentThatCantBeReachedIsLoggedWithWhatTheNetworkSaid(t *testing.T) {
	const document = "https://claude.example/oauth/client.json"
	client := tests.New(t)
	httpclienttest.New(client).Respond(document, httpclienttest.FailedConnection())

	tests.As(t, client, models.RoleAdmin).Get(authorize+"?"+url.Values{"response_type": {"code"}, "client_id": {document}}.Encode()).
		AssertStatus(http.StatusServiceUnavailable).
		AssertProp("description", "The panel couldn't read the app's details at claude.example. Try again in a few minutes.").
		AssertProp("error.message", "the client's metadata document: `"+document+"` couldn't be reached").
		AssertReportedWhere(func(*httpclient.ConnectionError) bool { return true })
}

func TestAConsentPageIsAnsweredInTheSessionThatOpenedItWithinTenMinutes(t *testing.T) {
	client := tests.New(t).Freeze()
	claude := connects(t, client, models.RoleAdmin)
	page := claude.ask("read")
	answer := map[string]any{"request": page.Prop[string]("request"), "allow": true, "scopes": []string{"read"}}

	// The pending request waits outside the session, yet only the browser that opened the page answers it.
	connects(t, client, models.RoleAdmin).browser.PostJSON(authorize, answer).AssertStatus(http.StatusBadRequest)
	connects(t, client, models.RoleEditor).browser.PostJSON(authorize, answer).AssertStatus(http.StatusBadRequest)
	claude.answer(claude.browser.PostJSON(authorize, answer))

	late := claude.ask("read write")
	client.Travel(10*time.Minute + time.Second)
	claude.allow(late, "read", "write").AssertStatus(http.StatusBadRequest)
}

func TestOfTwoExchangesOfOneCodeOneGetsTokens(t *testing.T) {
	client := tests.New(t).Freeze()
	claude := connects(t, client, models.RoleAdmin)
	code := claude.code("read")

	if got := claude.twice("grant_type", "authorization_code", "code", code, "redirect_uri", callback, "code_verifier", verifier); !slices.Equal(got, []int{http.StatusOK, http.StatusBadRequest}) {
		t.Errorf("the two exchanges answer %v", got)
	}
	client.AssertDatabaseCount("halogen_oauth_tokens", 1)
}

// twice sends one request to the token endpoint from two processes of the client at once, and returns their statuses in
// order.
func (c *connecting) twice(parameters ...string) []int {
	clients := []*webtest.Client{c.app.NewBrowser().Client, c.app.NewBrowser().Client}
	statuses := make([]int, len(clients))
	var requests sync.WaitGroup
	for i, client := range clients {
		requests.Go(func() { statuses[i] = c.sendFrom(client.WithContext(db.Concurrent), parameters...).Status })
	}
	requests.Wait()
	slices.Sort(statuses)

	return statuses
}

func TestARefreshTokenReplayedWhileItRotatesLeavesNoTokenActive(t *testing.T) {
	client := tests.New(t).Freeze()
	claude := connects(t, client, models.RoleAdmin)
	tokens := claude.tokens("read")

	if got := claude.twice("grant_type", "refresh_token", "refresh_token", tokens.RefreshToken); !slices.Equal(got, []int{http.StatusOK, http.StatusBadRequest}) {
		t.Errorf("the two refreshes answer %v", got)
	}
	active, err := db.Table("halogen_oauth_tokens").WhereNull("revoked_at").Count(client.Context())
	if err != nil || active != 0 {
		t.Errorf("%d tokens stay active after the replay: %v", active, err)
	}
}

func TestTheTokenEndpointAndRegistrationHoldAClientAndAnAddressToTheirLimits(t *testing.T) {
	app := tests.New(t).Freeze()
	claude := connects(t, app, models.RoleAdmin)
	ask := func(address, client string) *webtest.Response {
		return app.NewBrowser().WithIP(address).Post(tokenURL, url.Values{"client_id": {client}, "grant_type": {"refresh_token"}, "refresh_token": {"guess"}})
	}
	for i := range 60 {
		ask(fmt.Sprintf("10.0.1.%d", i), claude.id).AssertStatus(http.StatusBadRequest).AssertJSONPath("error", "invalid_grant")
		ask("10.0.2.1", fmt.Sprintf("client-%d", i)).AssertUnauthorized()
	}
	for _, refused := range []*webtest.Response{ask("10.0.3.1", claude.id), ask("10.0.2.1", "another-client")} {
		refused.AssertStatus(http.StatusTooManyRequests)
		if refused.Header.Get("Retry-After") == "" {
			t.Error("the refusal doesn't say when to try again")
		}
	}
	ask("10.0.3.1", "another-client").AssertUnauthorized()
	// A made-up client spends no budget and keeps no count, however often it is named.
	for i := range 61 {
		ask(fmt.Sprintf("10.0.5.%d", i), "made-up").AssertUnauthorized()
	}

	register := func() *webtest.Response {
		return app.NewBrowser().WithIP("10.0.4.1").PostJSON("/admin/oauth/register", map[string]any{"redirect_uris": []string{callback}})
	}
	for range 10 {
		register().AssertStatus(http.StatusCreated)
	}
	register().AssertStatus(http.StatusTooManyRequests)
	app.AssertDatabaseCount("halogen_oauth_clients", 11)
}

func TestTheServerAndItsMetadataHoldAnAddressToTheirLimits(t *testing.T) {
	app := tests.New(t).Freeze()
	limits := []struct {
		perMinute int
		call      func(browser *laraveltest.Client) *webtest.Response
		answers   int
	}{
		{60, func(browser *laraveltest.Client) *webtest.Response {
			return browser.Get("/.well-known/oauth-protected-resource/admin/mcp")
		}, http.StatusOK},
		{60, func(browser *laraveltest.Client) *webtest.Response {
			return browser.Get("/.well-known/oauth-authorization-server/admin")
		}, http.StatusOK},
		{60, func(browser *laraveltest.Client) *webtest.Response {
			return browser.Post("/admin/oauth/revoke", url.Values{"client_id": {"unknown"}, "token": {"guess"}})
		}, http.StatusUnauthorized},
		{600, func(browser *laraveltest.Client) *webtest.Response {
			return browser.PostJSON("/admin/mcp", map[string]any{})
		}, http.StatusUnauthorized},
	}
	for i, limit := range limits {
		address := fmt.Sprintf("10.0.5.%d", i)
		for range limit.perMinute {
			limit.call(app.NewBrowser().WithIP(address)).AssertStatus(limit.answers)
		}
		limit.call(app.NewBrowser().WithIP(address)).AssertStatus(http.StatusTooManyRequests)
		limit.call(app.NewBrowser().WithIP(fmt.Sprintf("10.0.6.%d", i))).AssertStatus(limit.answers)
	}
}

func TestTheAuthorizationServerReadsNoBodyOver64KiB(t *testing.T) {
	app := tests.New(t)
	padding := strings.Repeat("a", 64<<10)
	app.NewBrowser().Post(tokenURL, url.Values{"grant_type": {"refresh_token"}, "refresh_token": {padding}}).AssertStatus(http.StatusRequestEntityTooLarge)
	app.NewBrowser().Post("/admin/oauth/revoke", url.Values{"client_id": {"unknown"}, "token": {padding}}).AssertStatus(http.StatusRequestEntityTooLarge)
	app.NewBrowser().PostJSON("/admin/oauth/register", map[string]any{"redirect_uris": []string{callback}, "client_name": padding}).AssertStatus(http.StatusRequestEntityTooLarge)
	app.AssertDatabaseEmpty("halogen_oauth_clients")
}

func TestATokenIssuedForAnotherResourceIsRefused(t *testing.T) {
	client := tests.New(t)
	tokens := connects(t, client, models.RoleAdmin).tokens("read")
	assertAccepted(t, client, tokens.AccessToken, true)

	if _, err := db.Table("halogen_oauth_tokens").WhereNotNull("id").Update(client.Context(), db.Values{"resource": "https://other.test/mcp"}); err != nil {
		t.Fatal(err)
	}
	assertAccepted(t, client, tokens.AccessToken, false)
}

func TestAPasswordResetEndsTheTokensAndClientsOfItsUserAlone(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	events := eventtest.New(client)
	emails := mailtest.New(client)
	claude := connects(t, client, models.RoleAuthor)
	tokens, code := claude.tokens("read"), claude.code("read")
	user, colleague := claude.user.AuthIdentifier(), tests.Staff(t, ctx, models.RoleEditor).AuthIdentifier()
	created := map[string]ai.CreatedAccessToken{}
	for _, token := range []struct{ name, panel, user string }{
		{"newsroom", "/admin", user}, {"portal", "/write", user}, {"expired", "/admin", user}, {"colleague's", "/admin", colleague},
	} {
		var err error
		if created[token.name], err = admin.AccessTokens.Create(ctx, token.panel, token.user, ai.TokenOptions{Name: token.name, Grant: ai.NewGrant(ai.ScopeRead)}); err != nil {
			t.Fatal(err)
		}
	}
	if _, err := db.Table("halogen_access_tokens").WhereEq("id", created["expired"].ID).Update(ctx, db.Values{"expires_at": time.Now().Add(-time.Minute)}); err != nil {
		t.Fatal(err)
	}

	guest := client.Client.NewBrowser().WithoutRedirects()
	guest.From("/admin/forgot-password").PostJSON("/admin/forgot-password", map[string]any{"email": claude.user.Email}).AssertRedirect("/admin/forgot-password")
	link := emails.Queued[auth.ResetPasswordEmail]()[0].Mailable.URL
	guest.PostJSON("/admin/reset-password", map[string]any{
		"email": claude.user.Email, "token": guest.Get(link).AssertOK().Prop[string]("token"),
		"password": "a-new-password", "password_confirmation": "a-new-password",
	}).AssertRedirect("/admin/login")

	assertAccepted(t, client, tokens.AccessToken, false)
	claude.refresh(tokens.RefreshToken).AssertStatus(http.StatusBadRequest)
	claude.exchange(code).AssertStatus(http.StatusBadRequest)
	assertAccepted(t, client, created["newsroom"].PlainText(), false)
	assertAccepted(t, client, created["colleague's"].PlainText(), true)
	var ended []string
	for _, e := range events.Dispatched[ai.AccessTokenRevoked]() {
		if e.Actor != user || e.User != user {
			t.Errorf("the reset ended %+v", e)
		}
		ended = append(ended, e.Panel+" "+e.Name)
	}
	slices.Sort(ended)
	if !slices.Equal(ended, []string{"/admin newsroom", "/write portal"}) {
		t.Errorf("the reset ended %v", ended)
	}
	if disconnected := events.Dispatched[ai.ClientRevoked](); len(disconnected) != 1 || disconnected[0].Panel != "/admin" || disconnected[0].Client != claude.id {
		t.Errorf("the reset disconnected %+v", disconnected)
	}
}

func TestPruneDeletesTheCodesAndTokensThatEndedMoreThanADayAgo(t *testing.T) {
	client := tests.New(t).Freeze()
	claude := connects(t, client, models.RoleAdmin)
	claude.code("read")
	stopped, kept := claude.tokens("read"), claude.tokens("read")
	client.NewBrowser().Post("/admin/oauth/revoke", url.Values{"client_id": {claude.id}, "token": {stopped.AccessToken}}).AssertOK()

	client.Travel(24*time.Hour + 6*time.Minute)
	client.Command("halogen:prune").AssertSuccessful()
	client.AssertDatabaseEmpty("halogen_oauth_authorization_codes")
	client.AssertDatabaseCount("halogen_oauth_tokens", 1)
	// The access token expired an hour in, and its refresh token still works.
	claude.refresh(kept.RefreshToken).AssertOK()
}

func TestAConnectedClientsCallsCarryItsRegisteredName(t *testing.T) {
	client := tests.New(t)
	claude := connects(t, client, models.RoleModerator)
	tokens := claude.tokens("read")
	events := eventtest.New(client)

	// A moderator's role reads no staff list, whichever client asks.
	clientOf(t, client, claude.user).Token(tokens.AccessToken).Tool("list-records", map[string]any{"resource": "staff"}).AssertToolError("forbidden")
	halogentest.AssertSecurityEvent(t, events, func(e halogen.AuthorizationDenied) bool {
		return e.Actor == fmt.Sprint(claude.user.ID) && e.Origin.Kind == schema.ActivityOriginKindMCP && e.Origin.Client == "Claude"
	})
}

func TestAConnectedClientsWritesThroughTheAPICarryItsRegisteredName(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	script := connects(t, client, models.RoleAdmin)
	post := models.Post{PublicationID: tests.Forge(t, ctx).ID, UserID: script.user.ID, Title: "Zephyr 1.92 lands", Slug: "zephyr-1-92-lands"}
	if err := model.Create(ctx, &post); err != nil {
		t.Fatal(err)
	}
	page := script.ask("read write", "resource", forgeAPI).AssertOK()
	tokens := script.exchange(script.answer(script.allow(page, "read", "write")).Get("code"), "resource", forgeAPI).AssertOK().JSON[issued]()
	api := halogentest.NewAPI(t, client, "admin", "/admin/forge/api", nil).Token(tokens.AccessToken)
	etag := api.Get("posts", post.ID).AssertOK().Header.Get("ETag")
	events := eventtest.New(client)

	api.WithHeader("If-Match", etag).Patch("posts", post.ID, map[string]any{"seo_title": "Zephyr 1.92: what changes"}).AssertOK()
	// The activity log and the events name the client as the user saw it on
	// the consent page.
	halogentest.AssertWriteEvent(t, events, func(e halogen.RecordUpdated) bool {
		return e.Resource == "posts" && e.Origin.Kind == schema.ActivityOriginKindAPI && e.Origin.Client == "Claude"
	})
}

func TestEachUserOfASharedClientHasABudgetOfTheirOwn(t *testing.T) {
	client := tests.New(t)
	linh, editor := connects(t, client, models.RoleAdmin), connects(t, client, models.RoleEditor)
	editor.id = linh.id
	linhs, editors := linh.tokens("read actions"), editor.tokens("read actions")
	client.FreezeSecond()
	run := func(mcp *halogentest.MCP) *halogentest.MCPToolResult {
		return mcp.Tool("run-action", map[string]any{"action": "drop-database"})
	}

	for range 30 {
		run(clientOf(t, client, linh.user).Token(linhs.AccessToken)).AssertToolError("not_found")
	}
	run(clientOf(t, client, linh.user).Token(linhs.AccessToken)).AssertToolError("rate_limited")
	run(clientOf(t, client, editor.user).Token(editors.AccessToken)).AssertToolError("not_found")

	// Linh's own access token shares her budget.
	run(clientOf(t, client, linh.user).Scopes(ai.ScopeActions)).AssertToolError("rate_limited")
}
