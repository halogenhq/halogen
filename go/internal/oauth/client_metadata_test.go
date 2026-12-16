package oauth

import (
	"errors"
	"maps"
	"net/netip"
	"slices"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/httpclienttest"
	"go.laravel.com/laraveltest"
)

const claudeURL = "https://claude.ai/oauth/mcp-oauth-client-metadata"

func document(changes ...map[string]any) map[string]any {
	members := map[string]any{
		"client_id": claudeURL, "client_name": "Claude", "redirect_uris": []string{"https://claude.ai/api/mcp/auth_callback"},
		"token_endpoint_auth_method": "none",
	}
	for _, change := range changes {
		maps.Copy(members, change)
	}

	return members
}

func TestAMetadataURLIsHTTPSWithAPathAndNothingThatHides(t *testing.T) {
	for _, accepted := range []string{claudeURL, "https://example.com:8443/client?v=1"} {
		if !isMetadataURL(accepted) {
			t.Errorf("%s isn't a client's document", accepted)
		}
	}
	for _, refused := range []string{
		"https://example.com", "https://example.com/", "http://example.com/client", "https://user@example.com/client",
		"https://example.com/a/../client", "https://example.com/./client", "https://example.com/client#top",
		"https://example.com/client#", "https:///client", "forge-cli", "",
	} {
		if isMetadataURL(refused) {
			t.Errorf("%s passes for a client's document", refused)
		}
	}
}

func TestSpecialUseAddressesAreRefused(t *testing.T) {
	for _, special := range []string{
		"0.0.0.0", "10.1.2.3", "100.64.0.1", "127.0.0.1", "169.254.169.254", "172.16.0.1", "192.0.0.8", "192.0.2.1",
		"192.168.1.1", "198.18.0.1", "198.51.100.1", "203.0.113.1", "224.0.0.1", "240.0.0.1", "255.255.255.255",
		"::", "::1", "::127.0.0.1", "::ffff:127.0.0.1", "::ffff:10.0.0.1", "64:ff9b::a00:1", "100::1", "2001::1",
		"2001:db8::1", "2002:a00:1::1", "fc00::1", "fd12:3456::1", "fe80::1", "fe80::1%en0", "fec0::1", "ff02::1",
	} {
		if !isSpecialUse(netip.MustParseAddr(special)) {
			t.Errorf("%s passes for a public address", special)
		}
	}
	for _, public := range []string{"1.1.1.1", "8.8.8.8", "160.79.104.10", "2606:4700:4700::1111", "::ffff:1.1.1.1"} {
		if isSpecialUse(netip.MustParseAddr(public)) {
			t.Errorf("%s is refused", public)
		}
	}
}

func TestADocumentStaysFreshBetweenFiveMinutesAndADay(t *testing.T) {
	for header, want := range map[string]time.Duration{
		"": time.Hour, "public, max-age=600": 10 * time.Minute, "max-age=10": 5 * time.Minute,
		"max-age=604800": 24 * time.Hour, "no-store": 5 * time.Minute, "max-age=600, no-cache": 5 * time.Minute, "max-age=x": time.Hour,
	} {
		if got := freshFor(header); got != want {
			t.Errorf("%q is fresh for %s, not %s", header, got, want)
		}
	}
}

func TestADocumentIsFetchedCheckedAndCached(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{})
	http := httpclienttest.New(client).Respond(claudeURL, httpclienttest.JSON(document())).PreventStrayRequests()
	for range 2 {
		metadata, err := readClientMetadata(client.Context(), claudeURL)
		if err != nil || metadata.ClientName == nil || *metadata.ClientName != "Claude" || len(metadata.RedirectURIs) != 1 {
			t.Fatalf("the document reads as %v, %v", metadata, err)
		}
	}
	http.AssertSentCount(1)
}

func isRefused(err error) bool {
	_, ok := errors.AsType[*refusedFetch](err)

	return ok
}

func TestAnInvalidDocumentIsRefusedAndNeverCached(t *testing.T) {
	for _, change := range []map[string]any{
		{"client_id": "https://evil.example/client"},
		{"client_secret": "shh"},
		{"token_endpoint_auth_method": "client_secret_basic"},
		{"token_endpoint_auth_methods_supported": []string{"none", "client_secret_post"}},
		{"jwks": map[string]any{"keys": []any{}}, "jwks_uri": "https://claude.ai/jwks.json"},
		{"redirect_uris": "https://claude.ai/callback"},
		{"redirect_uris": []string{}},
		{"redirect_uris": []string{"javascript:alert(document.cookie)"}},
		{"redirect_uris": []string{"https://claude.ai/callback", "http://evil.example/callback"}},
		{"redirect_uris": slices.Repeat([]string{"https://claude.ai/callback"}, 11)},
	} {
		client := laraveltest.New(t, laravel.Options{})
		httpclienttest.New(client).Respond(claudeURL, httpclienttest.NewSequence(
			httpclienttest.JSON(document(change)), httpclienttest.JSON(document()),
		))
		if _, err := readClientMetadata(client.Context(), claudeURL); !isRefused(err) {
			t.Errorf("a document with %v reads, %v", change, err)
		}
		if _, err := readClientMetadata(client.Context(), claudeURL); err != nil {
			t.Errorf("the refusal of %v was kept: %v", change, err)
		}
	}
}

func TestADocumentIsASmall200(t *testing.T) {
	for _, answer := range []struct {
		answer  httpclienttest.Answer
		refused bool
	}{
		{httpclienttest.Status(302).WithHeader("Location", "https://claude.ai/other"), true},
		{httpclienttest.Status(404), true},
		{httpclienttest.Text("<html>"), true},
		{httpclienttest.JSON(document(map[string]any{"client_name": strings.Repeat("C", maxDocumentBytes)})), true},
		{httpclienttest.Status(503), false},
		{httpclienttest.FailedConnection(), false},
	} {
		client := laraveltest.New(t, laravel.Options{})
		httpclienttest.New(client).Respond(claudeURL, answer.answer).PreventStrayRequests()
		_, err := readClientMetadata(client.Context(), claudeURL)
		if err == nil || isRefused(err) != answer.refused {
			t.Errorf("%v reads with %v", answer.answer, err)
		}
	}
}

func TestAStaleDocumentStandsInWhileItsURLIsDown(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{})
	httpclienttest.New(client).Respond(claudeURL, httpclienttest.NewSequence(
		httpclienttest.JSON(document()), httpclienttest.Status(503),
	))
	if _, err := readClientMetadata(client.Context(), claudeURL); err != nil {
		t.Fatal(err)
	}
	client.Travel(2 * time.Hour)
	if metadata, err := readClientMetadata(client.Context(), claudeURL); err != nil || metadata.ClientID != claudeURL {
		t.Errorf("the stale document reads as %v, %v", metadata, err)
	}
}

func TestASpecialUseAddressIsNeverFetched(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{})
	http := httpclienttest.New(client)
	for _, address := range []string{
		"https://127.0.0.1/client", "https://[::1]/client", "https://169.254.169.254/latest/meta-data", "https://10.0.0.8/client",
		"http://example.com/client",
	} {
		if _, err := fetch(client.Context(), address, maxDocumentBytes); !isRefused(err) {
			t.Errorf("%s is fetched: %v", address, err)
		}
	}
	http.AssertNothingSent()
}

func TestAHostThatResolvesToASpecialUseAddressIsNeverDialed(t *testing.T) {
	conn, err := dialPublic(t.Context(), "tcp", "localhost:443")
	if _, special := errors.AsType[*specialUseError](err); conn != nil || !special {
		t.Errorf("localhost is dialed: %v, %v", conn, err)
	}
}
