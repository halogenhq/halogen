package plugins_test

import (
	"os"
	"strings"
	"testing"

	laravel "go.laravel.com"

	"shop/bootstrap"
	"shop/database/factories"
	"shop/tests"
)

// TestTheNoticeIsTheAdmins hides the notice from the staff, who may not
// change the catalog.
func TestTheNoticeIsTheAdmins(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	if hooks, ok := client.ActingAs(&staff).Get("/admin").AssertOK().Prop[map[string]any]("panel")["renderHooks"]; ok {
		t.Fatalf("the staff see the render hooks %v", hooks)
	}
}

// TestAThresholdBelowOneStopsTheStart refuses a threshold that no product
// could run below.
func TestAThresholdBelowOneStopsTheStart(t *testing.T) {
	t.Setenv("APP_ENV", "testing")
	t.Setenv("STOCK_ALERTS_THRESHOLD", "0")
	if os.Getenv("DATABASE_URL") == "" {
		t.Setenv("DATABASE_URL", "sqlite::memory:")
	}
	_, err := laravel.New(bootstrap.Options())
	const refusal = "STOCK_ALERTS_THRESHOLD is 0, but a product runs low below a number of units, such as 10"
	if err == nil || !strings.Contains(err.Error(), refusal) {
		t.Fatalf("the start failed with %v, want %s", err, refusal)
	}
	t.Log(err)
}
