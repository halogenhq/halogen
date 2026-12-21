package halogen

import (
	"slices"
	"testing"
	"time"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/internal/tenant"
	"halogenhq.dev/halogen/schema"
)

func TestANewTokenIsOfferedAWeekAMonthAndAQuarterWithinTheLongestLifetime(t *testing.T) {
	for longest, want := range map[time.Duration][]int{
		90 * day:       {7, 30, 90},
		30 * day:       {7, 30},
		365 * day:      {7, 30, 90},
		3*day + 1:      {3},
		23 * time.Hour: {},
	} {
		if got := tokenLifetimes(longest); !slices.Equal(got, want) {
			t.Errorf("a panel whose tokens last %s offers %v, not %v", longest, got, want)
		}
	}
}

func TestAForgedTokenIsRefusedWhatTheOfferLeavesOut(t *testing.T) {
	offer := tokenOffer{
		scopes: []ai.Scope{ai.ScopeRead}, resources: []schema.AIResourceOption{{Value: "posts"}}, lifetimes: []int{7, 30},
		tenants: []tenant.Current{{Model: "models.Publication", Key: int64(1), Name: "The Forge"}},
	}
	for refusal, asked := range map[string]newAccessToken{
		"ai.tokens.scopes_required":   {ExpiresInDays: 7},
		"ai.tokens.invalid_scopes":    {Scopes: []string{"read", "write"}, ExpiresInDays: 7},
		"ai.tokens.invalid_resources": {Scopes: []string{"read"}, Resources: []string{"posts", "staff"}, ExpiresInDays: 7},
		"ai.tokens.invalid_tenants":   {Scopes: []string{"read"}, Tenants: []string{"1", "2"}, ExpiresInDays: 7},
		"ai.tokens.invalid_expiry":    {Scopes: []string{"read"}, ExpiresInDays: 365},
	} {
		if grant, _, got := offer.grant(asked); got != refusal || !grant.IsEmpty() {
			t.Errorf("%+v is refused with %q and grants %q, not %q and nothing", asked, got, grant, refusal)
		}
	}
	if grant, _, refusal := offer.grant(newAccessToken{Scopes: []string{"read"}, Resources: []string{"posts"}, ExpiresInDays: 7}); refusal != "" || grant.String() != "read:posts" {
		t.Errorf("an offered token is refused with %q, or grants %q", refusal, grant)
	}
}

func TestALimitShowsTheUsersTenantsByNameAndOneThatTheyLeftByItsKey(t *testing.T) {
	tenants := []tenant.Current{{Model: "models.Publication", Key: int64(2), Name: "The Anvil"}, {Model: "models.Publication", Key: int64(1), Name: "The Forge"}}
	if names := tenantNames([]string{"Publication:1", "Publication:2", "Publication:7"}, tenants); !slices.Equal(names, []string{"The Anvil", "The Forge", "7"}) {
		t.Errorf("the limit shows %v", names)
	}
}

func TestTheAnswerToTheConsentPageNeverWidensWhatTheClientAskedFor(t *testing.T) {
	grant := func(text string) ai.Grant {
		parsed, err := ai.ParseGrant(text)
		if err != nil {
			t.Fatal(err)
		}
		return parsed
	}
	listed := []string{"posts", "comments"}
	for name, test := range map[string]struct {
		asked             string
		scopes, resources []string
		want              string
	}{
		"a scope that was never asked for":        {"read:posts write:posts delete:posts", []string{"read", "write", "actions"}, nil, "read:posts write:posts"},
		"a resource that was never asked for":     {"read:posts write:posts", []string{"read", "write"}, []string{"comments"}, ""},
		"a resource that the user can't open":     {"read write", []string{"read"}, []string{"posts", "staff"}, "read:posts"},
		"every resource that the client asked":    {"read write", []string{"read"}, nil, "read"},
		"only resources that the user can't open": {"read write", []string{"read"}, []string{"staff"}, ""},
		"nothing ticked":                          {"read write", nil, []string{"posts"}, ""},
	} {
		if got := chosenGrant(grant(test.asked), test.scopes, test.resources, listed).String(); got != test.want {
			t.Errorf("%s: the answer grants %q, not %q", name, got, test.want)
		}
	}
}
