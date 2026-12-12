package panel

import (
	"strings"
	"testing"

	"go.laravel.com/laraveltest"

	"demo/tests"
)

func TestStyleElementsNeedTheResponsesNonceAsScriptsDo(t *testing.T) {
	login := tests.New(t).Get("/admin/login").AssertOK()
	policy := login.Header.Get("Content-Security-Policy")
	_, rest, _ := strings.Cut(policy, "'nonce-")
	nonce, _, _ := strings.Cut(rest, "'")
	if nonce == "" {
		t.Fatalf("the policy has no nonce: %q", policy)
	}
	for _, want := range []string{
		"script-src 'nonce-" + nonce + "' 'strict-dynamic';",
		"; style-src-elem 'self' 'nonce-" + nonce + "'; style-src-attr 'unsafe-inline';",
		// The venues' maps draw OpenStreetMap's tiles.
		"; img-src 'self' data: blob: https://tile.openstreetmap.org;",
	} {
		if !strings.Contains(policy, want) {
			t.Errorf("the policy doesn't hold %q: %s", want, policy)
		}
	}
	if !strings.Contains(login.Body, `<meta property="csp-nonce" nonce="`+nonce+`">`) {
		t.Errorf("the page's csp-nonce meta tag doesn't carry the policy's nonce:\n%s", login.Body)
	}
}

func TestTheBroadcastServerIsAnOriginThePagesMayConnectTo(t *testing.T) {
	login := tests.New(t, laraveltest.Env(map[string]string{
		"BROADCAST_CONNECTION": "reverb",
		"REVERB_APP_ID":        "forge",
		"REVERB_APP_KEY":       "forge",
		"REVERB_APP_SECRET":    "forge",
		"REVERB_SCHEME":        "https",
		"REVERB_HOST":          "ws.theforge.test",
		"REVERB_PORT":          "443",
	})).Get("/admin/login").AssertOK()
	if policy := login.Header.Get("Content-Security-Policy"); !strings.Contains(policy, "; connect-src 'self' wss://ws.theforge.test:443;") {
		t.Errorf("the policy doesn't let the pages connect to the broadcast server: %s", policy)
	}
}

func TestTheBrowsersReportWhatThePolicyRefusedToThePanel(t *testing.T) {
	login := tests.New(t).Get("/admin/login").AssertOK()
	endpoint := login.Header.Get("Reporting-Endpoints")
	if !strings.HasPrefix(endpoint, `halogen-csp="`) || !strings.HasSuffix(endpoint, `/admin/csp-reports"`) {
		t.Fatalf("the reports go to %q", endpoint)
	}
	if policy := login.Header.Get("Content-Security-Policy"); !strings.HasSuffix(policy, "/admin/csp-reports; report-to halogen-csp") {
		t.Errorf("the policy doesn't send its reports to the panel: %s", policy)
	}
}
