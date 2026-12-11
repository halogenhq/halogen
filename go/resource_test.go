package halogen_test

import (
	"context"
	"errors"
	"net/http"
	"strconv"
	"testing"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// entry is a fixture of a hostile configuration: keys past the integers that
// a JavaScript number holds exactly, and a policy that hides the records it
// denies.
type entry struct {
	ID    int64  `json:"id"`
	Title string `json:"title"`
}

func entries(t *testing.T, policy halogen.Policy[entry, user]) *halogen.Resource[entry, user] {
	t.Helper()
	resource := halogen.NewResource[entry, user]().
		Policy(policy).
		Table(func(e *entry) *table.Table { return table.New(table.NewTextColumn(&e.Title)) })
	if err := resource.Boot(); err != nil {
		t.Fatal(err)
	}

	return resource
}

func TestARecordsKeyPastJavaScriptsIntegersReachesThePageAsItsRouteKey(t *testing.T) {
	resource := entries(t, halogen.Policy[entry, user]{})
	// Two adjacent keys, which a JavaScript number can't tell apart.
	for _, id := range []int64{9007199254740992, 9007199254740993} {
		record := &entry{ID: id, Title: "Ledger"}
		attributes, err := resource.Attributes(record)
		if err != nil {
			t.Fatal(err)
		}
		key, err := resource.RouteKey(record)
		if err != nil {
			t.Fatal(err)
		}
		if got, want := string(attributes["id"]), strconv.Quote(key); got != want {
			t.Errorf("the record %d's id is %s, not its route key %s", id, got, want)
		}
	}

	attributes, err := resource.Attributes(&entry{ID: 42, Title: "Ledger"})
	if err != nil {
		t.Fatal(err)
	}
	if got := string(attributes["id"]); got != "42" {
		t.Errorf("a key within JavaScript's integers is %s, not the number 42", got)
	}
}

func TestAResourceAnswersWithThePolicysOwnDenial(t *testing.T) {
	hidden := func(*entry) auth.Ability[user] {
		return func(context.Context, *user) error { return auth.DenyAsNotFound() }
	}
	resource := entries(t, halogen.Policy[entry, user]{Update: hidden, Delete: hidden})
	ctx := auth.WithUser(context.Background(), &user{ID: 1})

	for _, ability := range []schema.RecordAbility{schema.RecordAbilityUpdate, schema.RecordAbilityDelete} {
		var denial *auth.Denial
		err := resource.Authorize(ctx, ability, &entry{ID: 1})
		if !errors.As(err, &denial) || denial.StatusCode() != http.StatusNotFound {
			t.Errorf("%s answers %v, not the policy's 404", ability, err)
		}
	}
	if err := resource.Authorize(ctx, schema.RecordAbilityView, &entry{ID: 1}); err != nil {
		t.Errorf("a policy without view denies it: %v", err)
	}
}
