package staff

import (
	"crypto/sha256"
	"encoding/json/v2"
	"errors"
	"fmt"
	"hash/crc32"
	"net/url"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/eventtest"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

// Where the profile's New token posts, and its Revoke deletes.
const tokensURL = "/admin/forge/access-tokens"

func readToken(name string, resources ...string) map[string]any {
	return map[string]any{"name": name, "scopes": []string{"read"}, "resources": resources, "expiresInDays": 30}
}

func TestAnEditorCreatesAReadTokenForPostsAndCommentsThatShowsOnce(t *testing.T) {
	client := tests.New(t)
	events := eventtest.New(client)
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	browser := confirmed(client, editor).From(profile)

	// The grant names the resources in the editor's Vietnamese.
	created := browser.PostJSON(tokensURL, readToken("Claude Code", "posts", "comments")).AssertOK().
		AssertHeader("Cache-Control", "no-store").
		AssertJSONPath("token.grant", map[string]any{"scopes": []string{"read"}, "resources": []string{"Bài viết", "Bình luận"}}).
		AssertJSONPath("mcpUrl", "http://example.com/admin/forge/mcp").
		JSON[schema.CreatedAccessToken]()
	if !strings.HasPrefix(created.PlainText, "halogen_") {
		t.Errorf("the token's text doesn't start with halogen_")
	}
	halogentest.AssertSecurityEvent(t, events, func(e ai.AccessTokenCreated) bool {
		return e.Actor == editor.AuthIdentifier() && e.Panel == "/admin" && e.Name == "Claude Code" && e.Token == created.Token.ID
	})

	// The table holds the token's hash alone, and the profile lists it without its text.
	hash, err := db.Table("halogen_access_tokens").WhereEq("user_id", editor.ID).Value[string](client.Context(), "token_hash")
	if err != nil || hash != fmt.Sprintf("%x", sha256.Sum256([]byte(created.PlainText[len(created.PlainText)-48:len(created.PlainText)-8]))) {
		t.Errorf("the table keeps %q: %v", hash, err)
	}
	page := browser.Get(profile).AssertOK()
	if strings.Contains(page.Body, created.PlainText) {
		t.Error("the profile holds the token's text")
	}
	access := halogentest.ReadAIAccess(t, page)
	if len(access.Tokens) != 1 || access.Tokens[0].Name != "Claude Code" || access.Tokens[0].LastUsedAt != nil {
		t.Errorf("the profile lists %+v", access.Tokens)
	}

	token, err := admin.AccessTokens.Authenticate(client.Context(), "/admin", created.PlainText)
	if err != nil || token == nil || token.User != editor.AuthIdentifier() {
		t.Fatalf("the token authenticates %+v: %v", token, err)
	}
	if access := halogentest.ReadAIAccess(t, browser.Get(profile)); access.Tokens[0].LastUsedAt == nil {
		t.Error("the profile doesn't tell when the token was last used")
	}
}

func TestANewTokenWaitsForARecentConfirmationAndOpensAgainAfterIt(t *testing.T) {
	client := tests.New(t)
	author := tests.As(t, client, models.RoleAuthor).WithoutRedirects()

	author.From(profile).PostJSON(tokensURL, readToken("Claude Code")).AssertStatus(423)
	assertHasNoToken(t, client, models.RoleAuthor)
	author.Post("/admin/confirm-password", url.Values{"password": {"password"}}).AssertRedirect(profile + "?new_token=1")
	author.From(profile).PostJSON(tokensURL, readToken("Claude Code")).AssertOK()
}

func TestAViewerIsOfferedReadAloneAndAForgedWriteIsRefused(t *testing.T) {
	client := tests.New(t)
	viewer := confirmed(client, tests.Staff(t, client.Context(), models.RoleViewer)).From(profile)

	offer := halogentest.ReadAIAccess(t, viewer.Get(profile).AssertOK()).NewToken
	if offer == nil || !slices.Equal(offer.Scopes, []string{"read"}) || !slices.Equal(offer.ExpiresInDays, []int{7, 30, 90}) || !offers(offer, "posts") {
		t.Fatalf("the profile offers %+v", offer)
	}

	forged := readToken("Script")
	forged["scopes"] = []string{"read", "write"}
	viewer.PostJSON(tokensURL, forged).AssertUnprocessable().AssertInvalid("scopes")
	endless := readToken("Script")
	endless["expiresInDays"] = 365
	viewer.PostJSON(tokensURL, endless).AssertUnprocessable().AssertInvalid("expiresInDays")
	viewer.PostJSON(tokensURL, readToken("Script", "settings")).AssertUnprocessable().AssertInvalid("resources")
	assertHasNoToken(t, client, models.RoleViewer)
}

func publicationKey(t testing.TB, client *laraveltest.Client, slug string) string {
	t.Helper()
	id, err := db.Table("publications").WhereEq("slug", slug).Value[int64](client.Context(), "id")
	if err != nil {
		t.Fatal(err)
	}

	return strconv.FormatInt(id, 10)
}

func TestNewTokenTakesTheTitlesThatItsUserWorksFor(t *testing.T) {
	client := tests.New(t)
	forge, anvil := publicationKey(t, client, "forge"), publicationKey(t, client, "anvil")
	stored := func(user *models.User) string {
		t.Helper()
		scopes, err := db.Table("halogen_access_tokens").WhereEq("user_id", user.ID).Value[db.JSON[ai.Grant]](client.Context(), "scopes")
		if err != nil {
			t.Fatal(err)
		}
		written, err := json.Marshal(scopes.V)
		if err != nil {
			t.Fatal(err)
		}
		return string(written)
	}
	limitedTo := func(keys ...string) map[string]any {
		token := readToken("Digest script")
		token["tenants"] = keys
		return token
	}

	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	browser := confirmed(client, editor).From(profile)
	if offer := halogentest.ReadAIAccess(t, browser.Get(profile).AssertOK()).NewToken; offer == nil ||
		!slices.Equal(offer.Tenants, []schema.AITenantOption{{Value: anvil, Label: "The Anvil"}, {Value: forge, Label: "The Forge"}}) {
		t.Fatalf("the profile offers %+v", offer)
	}
	browser.PostJSON(tokensURL, limitedTo(forge)).AssertOK().
		AssertJSONPath("token.grant", map[string]any{"scopes": []string{"read"}, "tenants": []string{"The Forge"}})
	if got := stored(editor); got != `{"scopes":["read"],"tenants":["Publication:`+forge+`"]}` {
		t.Errorf("the table keeps %s", got)
	}

	// A writer of The Forge alone can't name The Anvil, in a forged request either.
	author := tests.Staff(t, client.Context(), models.RoleAuthor)
	writer := confirmed(client, author).From(profile)
	for _, keys := range [][]string{{anvil}, {forge, anvil}, {"nope"}} {
		writer.PostJSON(tokensURL, limitedTo(keys...)).AssertUnprocessable().AssertInvalid("tenants")
	}
	assertHasNoToken(t, client, models.RoleAuthor)

	// A token without a limit is stored as it always was.
	writer.PostJSON(tokensURL, limitedTo()).AssertOK()
	if got := stored(author); got != `["read"]` {
		t.Errorf("the table keeps %s", got)
	}
}

func TestNewTokenLeavesOutTheSubscribersWhoseDataStaysOutOfAIClients(t *testing.T) {
	client := tests.New(t)
	moderator := confirmed(client, tests.Staff(t, client.Context(), models.RoleModerator)).From(profile)

	offer := halogentest.ReadAIAccess(t, moderator.Get(profile).AssertOK()).NewToken
	// The comments open their reads, updates, deletes and two bulk actions to AI clients.
	if offer == nil || !slices.Equal(offer.Scopes, []string{"read", "write", "delete", "actions"}) || !offers(offer, "comments") || offers(offer, "subscribers") {
		t.Fatalf("the profile offers %+v", offer)
	}
	moderator.PostJSON(tokensURL, readToken("Script", "subscribers")).AssertUnprocessable().AssertInvalid("resources")
	assertHasNoToken(t, client, models.RoleModerator)
}

func assertHasNoToken(t testing.TB, client *laraveltest.Client, role models.Role) {
	t.Helper()
	tokens, err := admin.AccessTokens.List(client.Context(), "/admin", tests.Staff(t, client.Context(), role).AuthIdentifier())
	if err != nil || len(tokens) > 0 {
		t.Errorf("the %s has the tokens %+v: %v", role, tokens, err)
	}
}

func offers(offer *schema.NewAccessTokenOptions, resource string) bool {
	return slices.ContainsFunc(offer.Resources, func(option schema.AIResourceOption) bool { return option.Value == resource })
}

func TestStaffRevokeTheirOwnTokensAndNoOneElses(t *testing.T) {
	client := tests.New(t)
	events := eventtest.New(client)
	author := tests.Staff(t, client.Context(), models.RoleAuthor)
	plain := halogentest.CreateAccessToken(t, client, "admin", author, ai.TokenOptions{})
	theirs := onlyToken(t, client, author)

	// A colleague's token is no token of the editor's.
	tests.As(t, client, models.RoleEditor).WithoutRedirects().From(profile).Delete(tokensURL + "/" + theirs.ID).AssertNotFound()
	if token, err := admin.AccessTokens.Authenticate(client.Context(), "/admin", plain); err != nil || token == nil {
		t.Fatalf("the author's token stopped: %v", err)
	}

	own := tests.As(t, client, models.RoleAuthor).WithoutRedirects().From(profile)
	own.Delete(tokensURL + "/" + theirs.ID).AssertRedirectBack()
	own.Delete(tokensURL + "/" + theirs.ID).AssertNotFound()
	halogentest.AssertSecurityEvent(t, events, func(e ai.AccessTokenRevoked) bool {
		return e.Actor == author.AuthIdentifier() && e.User == author.AuthIdentifier() && e.Token == theirs.ID
	})
	if token, err := admin.AccessTokens.Authenticate(client.Context(), "/admin", plain); err != nil || token != nil {
		t.Fatalf("a revoked token authenticates %+v: %v", token, err)
	}
}

func TestAnAdminRevokesAContributorsTokenFromHisStaffPage(t *testing.T) {
	client := tests.New(t)
	events := eventtest.New(client)
	ctx := client.Context()
	contributor := tests.Staff(t, ctx, models.RoleContributor)
	plain := halogentest.CreateAccessToken(t, client, "admin", contributor, ai.TokenOptions{
		Name: "Deploy script", Grant: ai.NewGrant(ai.ScopeRead, ai.ScopeWrite).Only("posts"),
	})

	// His Staff page shows an admin his tokens, with the one of the seed that he forgot, and no place to add one.
	boss := tests.As(t, client, models.RoleAdmin).WithoutRedirects()
	access := halogentest.ReadAIAccess(t, boss.Get(staffURL(contributor)).AssertOK())
	if len(access.Tokens) != 2 || access.Tokens[0].Name != "Deploy script" || access.Tokens[1].Name != "Old laptop script" {
		t.Fatalf("the Staff page lists %+v", access.Tokens)
	}
	token := access.Tokens[0]
	if !slices.Equal(token.Grant.Scopes, []string{"read", "write"}) || !slices.Equal(token.Grant.Resources, []string{"Posts"}) || access.NewToken != nil || access.IsOwn {
		t.Errorf("the Staff page shows %+v", access)
	}
	revoke := staffURL(contributor) + "/access-tokens/" + token.ID
	if access.TokensURL == nil || *access.TokensURL+"/"+token.ID != "http://example.com"+revoke {
		t.Errorf("Revoke deletes under %v", access.TokensURL)
	}

	// An editor sees none of it and revokes nothing, and an admin reads their own on the profile.
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()
	editor.Get(staffURL(contributor)).AssertOK().AssertProp("aiAccess", nil)
	editor.Delete(revoke).AssertForbidden()
	boss.Get(staffURL(tests.Staff(t, ctx, models.RoleAdmin))).AssertOK().AssertProp("aiAccess", nil)

	boss.From(staffURL(contributor)).Delete(revoke).AssertRedirectBack()
	halogentest.AssertSecurityEvent(t, events, func(e ai.AccessTokenRevoked) bool {
		return e.Actor == tests.Staff(t, ctx, models.RoleAdmin).AuthIdentifier() && e.User == contributor.AuthIdentifier()
	})
	if token, err := admin.AccessTokens.Authenticate(ctx, "/admin", plain); err != nil || token != nil {
		t.Fatalf("a revoked token authenticates %+v: %v", token, err)
	}
}

func onlyToken(t testing.TB, client *laraveltest.Client, user *models.User) ai.AccessToken {
	t.Helper()
	tokens, err := admin.AccessTokens.List(client.Context(), "/admin", user.AuthIdentifier())
	if err != nil || len(tokens) != 1 {
		t.Fatalf("%s has the tokens %+v: %v", user.Name, tokens, err)
	}

	return tokens[0]
}

func TestATokenWorksUntilItExpiresAndPruneDeletesItADayLater(t *testing.T) {
	client := tests.New(t).FreezeSecond()
	ctx := client.Context()
	author := tests.Staff(t, ctx, models.RoleAuthor)
	plain := halogentest.CreateAccessToken(t, client, "admin", author, ai.TokenOptions{ExpiresIn: 7 * 24 * time.Hour})
	works := func() bool {
		t.Helper()
		token, err := admin.AccessTokens.Authenticate(ctx, "/admin", plain)
		if err != nil {
			t.Fatal(err)
		}

		return token != nil
	}

	client.Travel(7*24*time.Hour - time.Second)
	if !works() {
		t.Error("the token stopped before it expires")
	}
	client.Travel(time.Second)
	if works() {
		t.Error("an expired token authenticates")
	}
	if pruned, err := admin.AccessTokens.Prune(ctx); err != nil || pruned != 0 {
		t.Errorf("prune deleted %d tokens that just expired: %v", pruned, err)
	}
	client.Travel(24*time.Hour + time.Second)
	client.Command("halogen:prune").AssertSuccessful()
	client.AssertDatabaseMissing("halogen_access_tokens", db.Values{"user_id": author.ID})
	// The seed's token works for ten days.
	client.AssertDatabaseCount("halogen_access_tokens", 1)
}

func TestATokenAuthenticatesWithItsOwnSecretAlone(t *testing.T) {
	client := tests.New(t)
	author := tests.Staff(t, client.Context(), models.RoleAuthor)
	own := halogentest.CreateAccessToken(t, client, "admin", author, ai.TokenOptions{})
	other := halogentest.CreateAccessToken(t, client, "admin", author, ai.TokenOptions{})
	// A token is its prefix, 26 characters of its row's ID, 40 of its secret and 8 of their checksum.
	secretAt, checksumAt := len(own)-48, len(own)-8
	swapped := own[secretAt-26:secretAt] + other[secretAt:checksumAt]

	for name, text := range map[string]string{
		"another token's secret": "halogen_" + swapped + fmt.Sprintf("%08x", crc32.ChecksumIEEE([]byte(swapped))),
		"a wrong checksum":       own[:checksumAt] + "00000000",
		"a cut":                  own[:len(own)-1],
		"nothing":                "",
	} {
		if token, err := admin.AccessTokens.Authenticate(client.Context(), "/admin", text); err != nil || token != nil {
			t.Errorf("%s authenticates %+v: %v", name, token, err)
		}
	}
}

// A token that the 0.5 upgrade gives to no panel works nowhere, and its challenge tells its client why.
func TestATokenWithoutAPanelIsRefusedWithWhy(t *testing.T) {
	client := tests.New(t)
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	plain := halogentest.CreateAccessToken(t, client, "admin", editor, ai.TokenOptions{})
	if _, err := db.Table("halogen_access_tokens").WhereEq("user_id", editor.ID).Update(client.Context(), db.Values{"panel": ""}); err != nil {
		t.Fatal(err)
	}

	if token, err := admin.AccessTokens.Authenticate(client.Context(), "/admin", plain); token != nil || !errors.Is(err, ai.ErrTokenWithoutPanel) {
		t.Errorf("a token without a panel authenticates %+v: %v", token, err)
	}
	why := `error="invalid_token", error_description="The token was issued before tokens belonged to a panel, and no panel accepts it: create a new one."`
	client.NewBrowser().WithToken(plain).PostJSON("/admin/forge/mcp", map[string]any{}).AssertUnauthorized().
		AssertHeader("WWW-Authenticate", `Bearer resource_metadata="http://example.com/.well-known/oauth-protected-resource/admin/forge/mcp", scope="read", `+why)
	client.NewBrowser().WithToken(plain).Get("/admin/forge/api/posts").AssertUnauthorized().
		AssertHeader("WWW-Authenticate", `Bearer resource_metadata="http://example.com/.well-known/oauth-protected-resource/admin/forge/api", scope="read", `+why).
		AssertJSONPath("detail", "The token was issued before tokens belonged to a panel, and no panel accepts it: create a new one.")
}
