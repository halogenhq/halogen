package listeners

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/event"
	"go.laravel.com/eventtest"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"

	"shop/tests"
)

func TestLockoutListener(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Listeners = All
	}))
	if err := event.Dispatch(client.Context(), halogen.Lockout{Panel: "/admin", IP: "127.0.0.1"}); err != nil {
		t.Fatal(err)
	}
}

func TestPanelReportsFailedLogin(t *testing.T) {
	client := tests.New(t)
	events := eventtest.New(client)
	const login = "staff@example.com"
	client.PostJSON("/admin/login", map[string]any{"email": login, "password": "incorrect"}).AssertUnprocessable()
	halogentest.AssertSecurityEvent(t, events, func(e halogen.LoginFailed) bool { return e.Panel == "/admin" && e.Login == login && e.IP != "" })
}
