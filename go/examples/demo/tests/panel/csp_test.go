package panel

import (
	"strings"
	"testing"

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
		"; img-src 'self' data: blob:;",
	} {
		if !strings.Contains(policy, want) {
			t.Errorf("the policy doesn't hold %q: %s", want, policy)
		}
	}
	if !strings.Contains(login.Body, `<meta property="csp-nonce" nonce="`+nonce+`">`) {
		t.Errorf("the page's csp-nonce meta tag doesn't carry the policy's nonce:\n%s", login.Body)
	}
}
