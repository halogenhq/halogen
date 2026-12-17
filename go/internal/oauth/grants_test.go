package oauth

import (
	"testing"

	"halogenhq.dev/halogen/ai"
)

func limited(t *testing.T, scopes string, tenants ...string) ai.Grant {
	t.Helper()
	grant, err := ai.ParseGrant(scopes)
	if err != nil {
		t.Fatal(err)
	}
	if len(tenants) == 0 {
		return grant
	}

	return grant.OnlyTenantIDs(tenants...)
}

func TestTheConsentAfterAnAnswer(t *testing.T) {
	const forge, anvil = "Publication:1", "Publication:2"
	for name, test := range map[string]struct{ earlier, answer, consent, added ai.Grant }{
		"a further scope joins the earlier ones": {
			limited(t, "read delete"), limited(t, "read write"), limited(t, "read write delete"), limited(t, "write"),
		},
		"a scope within an earlier one adds nothing": {
			limited(t, "read"), limited(t, "read:posts"), limited(t, "read"), limited(t, ""),
		},
		"fewer tenants hold the earlier scopes too": {
			limited(t, "read delete", forge, anvil), limited(t, "read write", forge), limited(t, "read write delete", forge), limited(t, "write", forge),
		},
		"further tenants take no scope that the page didn't show": {
			limited(t, "read delete", forge), limited(t, "read write"), limited(t, "read write"), limited(t, "read write"),
		},
		"other tenants take none either": {
			limited(t, "read delete", forge), limited(t, "read", anvil), limited(t, "read", anvil), limited(t, "read", anvil),
		},
	} {
		t.Run(name, func(t *testing.T) {
			if consent := over(test.answer, test.earlier); !same(consent, test.consent) {
				ids, _ := consent.Tenants()
				t.Errorf("the consent is %v in %v", consent, ids)
			}
			if added := beyond(test.answer, test.earlier); added.String() != test.added.String() {
				t.Errorf("the answer adds %v, not %v", added, test.added)
			}
		})
	}
}
