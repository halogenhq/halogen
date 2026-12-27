package panel

import (
	"fmt"
	"testing"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"

	"demo/tests"
)

// What the list says of a device and who sees none are the HTTP cases
// authentication/devices and accounts/devices-while-impersonating.
func TestAProfileListsFiftyDevicesAndCountsTheRest(t *testing.T) {
	client := tests.New(t, laraveltest.Env(map[string]string{"SESSION_DRIVER": "database"}))
	ctx := client.Context()
	author := client.Client.NewBrowser()
	author.PostJSON("/admin/login", map[string]string{"email": "author@example.com", "password": "password"}).AssertRedirect("/admin")
	row, err := db.Table("sessions").Select("user_id").First[struct{ UserID int64 }](ctx)
	if err != nil {
		t.Fatal(err)
	}
	for i := range 52 {
		if err := db.Table("sessions").Insert(ctx, db.Values{
			"id": fmt.Sprintf("device-%02d", i), "user_id": row.UserID, "payload": "",
			"last_activity": date.Now(ctx).Add(-time.Duration(i+1) * time.Minute),
		}); err != nil {
			t.Fatal(err)
		}
	}

	author.Get("/admin/forge/profile").AssertOK().
		AssertPropCount("devices.items", 50).
		AssertProp("devices.items.0.isCurrent", true).
		AssertProp("devices.more", 3)
}
