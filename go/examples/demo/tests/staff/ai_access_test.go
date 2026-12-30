package staff

import (
	"crypto/sha256"
	"errors"
	"fmt"
	"hash/crc32"
	"slices"
	"testing"
	"time"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

func TestTheTableHoldsTheHashOfATokenAlone(t *testing.T) {
	client := tests.New(t)
	author := tests.Staff(t, client.Context(), models.RoleAuthor)
	plain := halogentest.CreateAccessToken(t, client, "admin", author, ai.TokenOptions{})

	hash, err := db.Table("halogen_access_tokens").WhereEq("user_id", author.ID).Value[string](client.Context(), "token_hash")
	if err != nil || hash != fmt.Sprintf("%x", sha256.Sum256([]byte(plain[len(plain)-48:len(plain)-8]))) {
		t.Errorf("the table keeps %q: %v", hash, err)
	}
}

func TestNewTokenLeavesOutTheSubscribersWhoseDataStaysOutOfAIClients(t *testing.T) {
	client := tests.New(t)
	offer := halogentest.ReadAIAccess(t, tests.As(t, client, models.RoleModerator).Get(profile).AssertOK()).NewToken
	offers := func(resource string) bool {
		return slices.ContainsFunc(offer.Resources, func(option schema.AIResourceOption) bool { return option.Value == resource })
	}
	if !offers("comments") || offers("subscribers") {
		t.Errorf("the profile offers %+v", offer)
	}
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
