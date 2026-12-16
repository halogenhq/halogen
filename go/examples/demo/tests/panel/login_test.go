package panel

import (
	"testing"

	"demo/tests"
)

type loginField struct {
	Name         string `json:"name"`
	Label        string `json:"label"`
	Autocomplete string `json:"autocomplete"`
	Revealable   bool   `json:"revealable"`
	Default      any    `json:"default"`
}

func TestTheLoginFormShowsItsFields(t *testing.T) {
	client := tests.New(t)
	page := client.Client.NewBrowser().Get("/admin/login").AssertOK()

	want := []loginField{
		{Name: "email", Label: "Email address", Autocomplete: "username"},
		{Name: "password", Label: "Password", Autocomplete: "current-password", Revealable: true},
		{Name: "remember", Label: "Remember me", Default: false},
	}
	fields := page.Prop[struct {
		Components []loginField `json:"components"`
	}]("form").Components
	if len(fields) != len(want) {
		t.Fatalf("the login form has %+v", fields)
	}
	for i := range want {
		if fields[i] != want[i] {
			t.Errorf("the login form's field %d is %+v, want %+v", i, fields[i], want[i])
		}
	}
}

func TestAPublicDeploymentsLoginStartsFilledInAndAsksNoSecondFactor(t *testing.T) {
	t.Setenv("DEMO_LOGIN_EMAIL", "test@example.com")
	t.Setenv("DEMO_LOGIN_PASSWORD", "password")
	client := tests.New(t)
	visitor := client.Client.NewBrowser()

	fields := visitor.Get("/admin/login").AssertOK().Prop[struct {
		Components []loginField `json:"components"`
	}]("form").Components
	if len(fields) != 3 || fields[0].Default != "test@example.com" || fields[1].Default != "password" {
		t.Errorf("the login form starts as %+v", fields)
	}
	visitor.PostJSON("/admin/login", map[string]any{"email": "test@example.com", "password": "password"})
	visitor.Get("/admin/forge").AssertOK()
}

func TestALoginIsLookedUpAsItsFieldTrimsIt(t *testing.T) {
	client := tests.New(t)
	client.Client.NewBrowser().WithoutRedirects().
		PostJSON("/admin/login", map[string]any{"email": "  author@example.com ", "password": "password"}).
		AssertRedirect("/admin")
}
