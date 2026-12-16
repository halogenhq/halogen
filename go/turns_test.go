package halogen_test

import (
	"net/http"
	"testing"
	"time"

	"go.laravel.com/cache"
)

// This waits out the ten seconds of each turn, so it goes with the branch's workflow.
func TestAnAnswerWhoseTurnDoesntComeIsBusyAndLeavesItsPageOpen(t *testing.T) {
	client := twoPanels(t)
	for _, page := range []struct {
		turn, path, body string
		user             *colleague
	}{
		{"halogen.login.turn", "/admin/login", `{"username": "ada", "password": "password"}`, nil},
		{"halogen.password_confirmation.turn", "/admin/confirm-password", `{"password": "password"}`, newColleague(1, "ada")},
	} {
		if held, err := cache.Lock(page.turn+":10.0.8.1", time.Minute).Acquire(client.Context()); !held || err != nil {
			t.Fatalf("the test doesn't hold %s: %v", page.turn, err)
		}
		browser := client.Client.NewBrowser()
		if page.user != nil {
			browser = client.ActingAs(page.user).Client
		}
		browser.WithIP("10.0.8.1").WithHeader("X-Inertia", "true").PostBody(page.path, "application/json", []byte(page.body)).
			AssertStatus(http.StatusLocked).AssertInertia("Halogen/Error").AssertProp("error.status", http.StatusLocked)
	}
}
