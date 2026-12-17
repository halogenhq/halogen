package ai

import (
	"encoding/json/v2"
	"slices"
	"testing"
)

func parsed(t *testing.T, text string) Grant {
	t.Helper()
	grant, err := ParseGrant(text)
	if err != nil {
		t.Fatal(err)
	}

	return grant
}

func TestAScopeNarrowsToOneResourceByItsSlug(t *testing.T) {
	for _, text := range []string{"read", "write", "delete", "actions", "read:posts", "write:blog-posts"} {
		scope, err := ParseResourceScope(text)
		if err != nil || scope.String() != text {
			t.Errorf("%q reads as %v, %v", text, scope, err)
		}
	}
	for _, text := range []string{"", "*", "Read", "read:", `read:a"b`, `read:a\b`, "read:é", "read:a b", "admin:posts"} {
		if scope, err := ParseResourceScope(text); err == nil {
			t.Errorf("%q reads as %v", text, scope)
		}
	}
}

func TestAGrantNarrowsToItsResources(t *testing.T) {
	grant := NewGrant(ScopeWrite, ScopeRead, ScopeRead).Only("posts", "comments")
	if got := grant.String(); got != "read:comments read:posts write:comments write:posts" {
		t.Errorf("the grant is %q", got)
	}
	if !grant.Allows(ScopeWrite, "comments") || grant.Allows(ScopeRead, "users") || grant.Allows(ScopeDelete, "posts") {
		t.Errorf("%v reaches what it doesn't hold, or not what it does", grant)
	}
	if got := grant.Only("posts", "users").String(); got != "read:posts write:posts" {
		t.Errorf("a narrowed grant widens to %q", got)
	}
	if every := NewGrant(Scopes()...); every.String() != "read write delete actions" || !every.Allows(ScopeDelete, "anything") {
		t.Errorf("the grant of every scope is %v", every)
	}
}

func TestAGrantRoundTripsThroughItsJSON(t *testing.T) {
	grant := parsed(t, "write:posts  read")
	written, err := json.Marshal(grant)
	if err != nil || string(written) != `["read","write:posts"]` {
		t.Fatalf("the grant writes %s, %v", written, err)
	}
	var read Grant
	if err := json.Unmarshal(written, &read); err != nil || read.String() != grant.String() {
		t.Errorf("the grant reads back as %v, %v", read, err)
	}
	if err := json.Unmarshal([]byte(`["*"]`), &read); err == nil {
		t.Error("a wildcard reads as a grant")
	}
	if written, err := json.Marshal(Grant{}); err != nil || string(written) != "[]" {
		t.Errorf("no scope writes %s, %v", written, err)
	}
}

func TestTheNeededScopeIsNarrowedOnlyForAGrantOfChosenResources(t *testing.T) {
	for _, test := range []struct {
		grant    Grant
		scope    Scope
		resource string
		want     string
	}{
		{NewGrant(ScopeRead), ScopeWrite, "posts", "write"},
		{NewGrant(ScopeRead).Only("posts"), ScopeWrite, "posts", "write:posts"},
		{NewGrant(ScopeRead).Only("posts"), ScopeRead, "comments", "read:comments"},
		{parsed(t, "read write:posts"), ScopeDelete, "posts", "delete"},
		{Grant{}, ScopeRead, "posts", "read"},
	} {
		if got := test.grant.Needed(test.scope, test.resource).String(); got != test.want {
			t.Errorf("%v needs %q, not %q", test.grant, got, test.want)
		}
	}
}

func TestAGrantIsWithinAnotherThatCoversEachOfItsScopes(t *testing.T) {
	for _, test := range []struct {
		grant, other string
		want         bool
	}{
		{"read:posts", "read write", true},
		{"write", "read write", true},
		{"delete", "read write", false},
		{"read", "read:posts", false},
		{"read:posts", "read:posts read:tags", true},
		{"read:posts", "write:posts", false},
		{"", "read:posts", true},
	} {
		if got := parsed(t, test.grant).IsWithin(parsed(t, test.other)); got != test.want {
			t.Errorf("%q within %q = %t", test.grant, test.other, got)
		}
	}
}

// A shelf stands in for a panel's tenant model.
type shelf struct {
	ID   int64  `json:"id"`
	Slug string `json:"slug"`
}

func TestALimitedGrantNamesItsTenantsByTheirModelAndKey(t *testing.T) {
	forge, anvil := &shelf{ID: 1, Slug: "forge"}, &shelf{ID: 2, Slug: "anvil"}
	both, err := NewGrant(ScopeRead).OnlyTenants(anvil, forge, forge)
	if err != nil {
		t.Fatal(err)
	}
	if ids, limited := both.Tenants(); !limited || !slices.Equal(ids, []string{"shelf:1", "shelf:2"}) {
		t.Errorf("the grant is limited to %v, %v", ids, limited)
	}
	if ids, limited := NewGrant(ScopeRead).Tenants(); limited || len(ids) > 0 {
		t.Errorf("a whole grant is limited to %v", ids)
	}
	// A further limit and a narrowing to resources keep what both allow.
	narrowed := both.Only("posts").OnlyTenantIDs("shelf:2", "shelf:3")
	if ids, _ := narrowed.Tenants(); !slices.Equal(ids, []string{"shelf:2"}) || narrowed.String() != "read:posts" {
		t.Errorf("the narrower grant is %v in %v", narrowed, ids)
	}
	if none := both.OnlyTenantIDs("shelf:3"); !none.IsEmpty() || both.IsEmpty() {
		t.Errorf("a grant in no tenant is empty: %v", none.IsEmpty())
	}
}

func TestALimitedGrantIsStoredAsWhatAListOfScopesCantBeReadFrom(t *testing.T) {
	grant := parsed(t, "read write:posts").OnlyTenantIDs("shelf:1")
	written, err := json.Marshal(grant)
	if err != nil || string(written) != `{"scopes":["read","write:posts"],"tenants":["shelf:1"]}` {
		t.Fatalf("the grant writes %s, %v", written, err)
	}
	var read Grant
	if err := json.Unmarshal(written, &read); err != nil || !read.IsWithin(grant) || !grant.IsWithin(read) {
		t.Errorf("the grant reads back as %v, %v", read, err)
	}
	if err := json.Unmarshal(written, new([]string)); err == nil {
		t.Error("a limited grant reads as a list of scopes")
	}
	for _, unknown := range []string{`{"scopes":["read"]}`, `{"scopes":["read"],"tenants":["shelf:1"],"until":"noon"}`} {
		if err := json.Unmarshal([]byte(unknown), new(Grant)); err == nil {
			t.Errorf("%s reads as a grant", unknown)
		}
	}
}

func TestAGrantIsWithinAnotherOnlyInTenantsThatItReaches(t *testing.T) {
	whole := NewGrant(ScopeRead)
	one, both := whole.OnlyTenantIDs("shelf:1"), whole.OnlyTenantIDs("shelf:1", "shelf:2")
	if !one.IsWithin(both) || !both.IsWithin(whole) || both.IsWithin(one) || whole.IsWithin(both) {
		t.Error("a grant is within one that works in fewer tenants, or not within one that works in more")
	}
}
