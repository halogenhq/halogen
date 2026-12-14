package listeners

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/event"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"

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
