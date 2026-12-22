package halogen

import (
	"context"
	"net/http"
	"net/http/httptest"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/internal/tenant"
)

func requestOf(t *testing.T, method string) context.Context {
	t.Helper()

	return asksOnce(laraveltest.New(t, laravel.Options{}).Context(), builtRequest(httptest.NewRequest(method, "/admin/posts", nil)))
}

// An answers counts what a policy is asked.
type answers struct{ asked int }

func (a *answers) allows(t *testing.T, ctx context.Context, of any, user auth.Authenticatable, ability string, allows bool) {
	t.Helper()
	allowed, err := isAllowed(decidedOnce(ctx, of, user, ability, func() error {
		a.asked++
		return auth.Allow(allows)
	}))
	if err != nil || allowed != allows {
		t.Errorf("%s answers %v, %v, want %v", ability, allowed, err, allows)
	}
}

func (a *answers) assertAsked(t *testing.T, times int) {
	t.Helper()
	if a.asked != times {
		t.Errorf("the policy is asked %d times, want %d", a.asked, times)
	}
}

func TestAnImpersonatedUserAndAGuestGetAnswersOfTheirOwn(t *testing.T) {
	ctx, posts, policy := requestOf(t, http.MethodGet), &resource{}, &answers{}
	admin, author := &discussant{id: "1"}, &discussant{id: "2"}
	for range 2 {
		policy.allows(t, ctx, posts, admin, "create", true)
		policy.allows(t, ctx, posts, author, "create", false)
		policy.allows(t, ctx, posts, nil, "create", false)
	}
	policy.assertAsked(t, 3)
}

func TestEachCopyOfAUserSharesItsAnswers(t *testing.T) {
	ctx, posts, policy := requestOf(t, http.MethodGet), &resource{}, &answers{}
	for range 3 {
		policy.allows(t, ctx, posts, &discussant{id: "1"}, "create", true)
	}
	policy.assertAsked(t, 1)
}

func TestAUserWhoSwitchesTenantsGetsAnAnswerInEach(t *testing.T) {
	ctx, posts, editor, policy := requestOf(t, http.MethodGet), &resource{}, &discussant{id: "1"}, &answers{}
	for range 2 {
		forge := tenant.With(ctx, tenant.Current{Model: "Publication", Segment: "forge", Key: int64(1)}, tenant.Routing{})
		policy.allows(t, forge, posts, editor, "create", true)
		anvil := tenant.With(forge, tenant.Current{Model: "Publication", Segment: "anvil", Key: int64(2)}, tenant.Routing{})
		policy.allows(t, anvil, posts, editor, "create", false)
		policy.allows(t, ctx, posts, editor, "create", false)
	}
	policy.assertAsked(t, 3)
}

func TestEachPanelResourceAndAbilityHasAnAnswerOfItsOwn(t *testing.T) {
	ctx, editor, policy := requestOf(t, http.MethodHead), &discussant{id: "1"}, &answers{}
	posts, comments := &resource{}, &resource{}
	admin, write := context.WithValue(ctx, panelKey{}, &panel{id: "admin"}), context.WithValue(ctx, panelKey{}, &panel{id: "write"})
	for range 2 {
		policy.allows(t, admin, posts, editor, "view_any", true)
		policy.allows(t, admin, posts, editor, "create", false)
		policy.allows(t, admin, comments, editor, "view_any", false)
		policy.allows(t, write, posts, editor, "view_any", false)
	}
	policy.assertAsked(t, 4)
}

func TestAWriteAsksAPolicyEachTime(t *testing.T) {
	author, posts := &discussant{id: "2"}, &resource{}
	for _, method := range []string{http.MethodPost, http.MethodPut, http.MethodPatch, http.MethodDelete} {
		ctx, policy := requestOf(t, method), &answers{}
		policy.allows(t, ctx, posts, author, "create", true)
		policy.allows(t, ctx, posts, author, "create", false)
		policy.assertAsked(t, 2)
	}
}

// It counts what the provider is asked.
type billsOnce struct {
	tenantBilling
	asked int
}

func (b *billsOnce) isSubscribed(context.Context) (bool, error) {
	b.asked++

	return true, nil
}

func TestATenantWhoseKeyIsBytesIsAskedOnceForItsSubscription(t *testing.T) {
	billing := &billsOnce{}
	p := &panel{id: "admin"}
	p.tenantOptions.billing = billing
	for _, key := range []string{"\x01", "\x02"} {
		ctx := tenant.With(requestOf(t, http.MethodGet), tenant.Current{Model: "Imprint", Segment: "red-river", Key: []byte(key)}, tenant.Routing{})
		before := billing.asked
		for range 2 {
			if err := p.unsubscribed(ctx); err != nil {
				t.Fatal(err)
			}
		}
		if billing.asked != before+1 {
			t.Errorf("the provider is asked %d times", billing.asked-before)
		}
	}
}
