package ai

import (
	"context"
	"fmt"
	"strings"
	"testing"
)

const (
	tokenID     = "01JD0000000000000000000000"
	tokenSecret = "abcdefghijabcdefghijabcdefghijabcdefghij"
)

func TestATokenIsReadFromItsEndWhateverItsPrefix(t *testing.T) {
	for _, prefix := range []string{"halogen_", "shop_", "a_b_", ""} {
		id, secret, ok := parseToken(plainText(prefix, tokenID, tokenSecret))
		if !ok || id != tokenID || secret != tokenSecret {
			t.Errorf("a token under %q reads as %q, %q, %t", prefix, id, secret, ok)
		}
	}
}

func TestAMalformedTokenIsRefusedBeforeAnyQuery(t *testing.T) {
	token := plainText("halogen_", tokenID, tokenSecret)
	for name, bearer := range map[string]string{
		"empty":                    "",
		"short":                    token[len(token)-73:],
		"an OAuth access token":    strings.Repeat("a", 64),
		"another checksum":         token[:len(token)-1] + "z",
		"another secret":           strings.Replace(token, "abcdefghij", "abcdefghiJ", 1),
		"another ID":               strings.Replace(token, "01JD", "01JE", 1),
		"a character out of range": strings.Replace(token, "abcdefghij", "abcdefgh-j", 1),
	} {
		// A context without a database panics on a query.
		if found, err := NewAccessTokens("halogen_access_tokens").Authenticate(context.Background(), "/admin", bearer); found != nil || err != nil {
			t.Errorf("%s authenticates as %v, %v", name, found, err)
		}
	}
}

func TestACreatedTokenPrintsWithoutItsPlainText(t *testing.T) {
	created := CreatedAccessToken{
		AccessToken: AccessToken{ID: tokenID, Name: "Claude Code"},
		plainText:   plainText("halogen_", tokenID, tokenSecret),
	}
	for _, verb := range []string{"%v", "%+v", "%#v", "%s"} {
		if printed := fmt.Sprintf(verb, created); strings.Contains(printed, tokenSecret) || !strings.Contains(printed, tokenID) {
			t.Errorf("%s prints %s", verb, printed)
		}
	}
	if !strings.HasSuffix(created.PlainText(), tokenSecret+checksum(tokenID+tokenSecret)) {
		t.Errorf("the plain text is %s", created.PlainText())
	}
}
